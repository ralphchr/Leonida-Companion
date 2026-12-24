//! Changes one value in a JSON or INI file and leaves every other byte alone.
use crate::Res;
use serde_json::Value;

struct Member {
    key: String,
    start: usize,
    val: (usize, usize),
}

struct Scan<'a> {
    b: &'a [u8],
    i: usize,
}

impl Scan<'_> {
    fn peek(&self) -> u8 {
        self.b.get(self.i).copied().unwrap_or(0)
    }
    fn ws(&mut self) {
        while self.peek().is_ascii_whitespace() {
            self.i += 1;
        }
    }
    fn string(&mut self) {
        self.i += 1;
        while self.i < self.b.len() {
            match self.b[self.i] {
                b'\\' => self.i += 2,
                b'"' => return self.i += 1,
                _ => self.i += 1,
            }
        }
    }
    fn value(&mut self) -> (usize, usize) {
        let start = self.i;
        let mut depth = 0;
        while self.i < self.b.len() {
            match self.peek() {
                b'"' => self.string(),
                b'{' | b'[' => {
                    depth += 1;
                    self.i += 1;
                }
                b'}' | b']' if depth > 0 => {
                    depth -= 1;
                    self.i += 1;
                }
                c if depth == 0 && (matches!(c, b',' | b'}' | b']') || c.is_ascii_whitespace()) => break,
                _ => self.i += 1,
            }
            if depth == 0 && matches!(self.b[self.i - 1], b'"' | b'}' | b']') {
                break;
            }
        }
        (start, self.i)
    }
}

/// Members of the object or array that starts at `at`. The text was already checked by serde_json.
fn members(text: &str, at: usize) -> Vec<Member> {
    let mut s = Scan { b: text.as_bytes(), i: at };
    let object = s.peek() == b'{';
    s.i += 1;
    let mut out = vec![];
    loop {
        s.ws();
        if matches!(s.peek(), b'}' | b']' | 0) {
            return out;
        }
        let start = s.i;
        let mut key = out.len().to_string();
        if object {
            s.string();
            key = serde_json::from_str(&text[start..s.i]).unwrap_or_default();
            s.ws();
            s.i += 1;
            s.ws();
        }
        out.push(Member { key, start, val: s.value() });
        s.ws();
        if s.peek() == b',' {
            s.i += 1;
        }
    }
}

fn locate(text: &str, path: &[&str]) -> Option<(usize, usize)> {
    let mut s = Scan { b: text.as_bytes(), i: 0 };
    s.ws();
    let mut span = s.value();
    for seg in path {
        if !text[span.0..].starts_with(['{', '[']) {
            return None;
        }
        // A repeated key is legal JSON and the last one wins, as it does in serde_json.
        span = members(text, span.0).into_iter().rev().find(|m| m.key == *seg)?.val;
    }
    Some(span)
}

fn child<'a>(v: &'a mut Value, seg: &str) -> Option<&'a mut Value> {
    match v {
        Value::Object(m) => m.get_mut(seg),
        Value::Array(a) => a.get_mut(seg.parse::<usize>().ok()?),
        _ => None,
    }
}

fn parse(text: &str) -> Res<Value> {
    serde_json::from_str(text).map_err(|e| format!("The file is not valid JSON ({e}). Nothing was changed."))
}

/// Sets the value at `path`. A missing last key is added; a last segment of `-` appends to an array.
pub fn json_set(text: &str, path: &[&str], new: &Value) -> Res<String> {
    let (bom, body) = text.strip_prefix('\u{feff}').map_or(("", text), |b| ("\u{feff}", b));
    let mut model = parse(body)?;
    let (last, parents) = path.split_last().ok_or("Empty path.")?;
    let at = locate(body, parents).ok_or_else(|| format!("{} is missing from the file.", parents.join(".")))?;
    let list = members(body, at.0);
    let out = if let Some(m) = list.iter().rev().find(|m| m.key == *last) {
        format!("{}{new}{}", &body[..m.val.0], &body[m.val.1..])
    } else {
        let key = if *last == "-" { String::new() } else { format!("{}: ", Value::from(*last)) };
        let (pos, gap) = match list.last() {
            Some(m) => {
                let from = body[..m.start].trim_end().len();
                (m.val.1, format!(",{}", &body[from..m.start]))
            }
            None => (at.0 + 1, String::new()),
        };
        // Nested values follow the indentation of their new neighbours.
        let indent = gap.trim_start_matches(',').replace('\r', "");
        let shown = match (new, indent.starts_with('\n')) {
            (Value::Object(_) | Value::Array(_), true) => {
                serde_json::to_string_pretty(new).unwrap_or_default().replace("  ", "    ").replace('\n', &indent)
            }
            _ => new.to_string(),
        };
        format!("{}{gap}{key}{shown}{}", &body[..pos], &body[pos..])
    };
    let mut parent = &mut model;
    for seg in parents {
        parent = child(parent, seg).ok_or("The file changed shape while it was being edited.")?;
    }
    match parent {
        Value::Object(m) => drop(m.insert((*last).into(), new.clone())),
        Value::Array(a) if *last == "-" => a.push(new.clone()),
        Value::Array(a) => *a.get_mut(last.parse::<usize>().unwrap_or(usize::MAX)).ok_or("No such list item.")? = new.clone(),
        _ => return Err(format!("{} cannot hold settings.", parents.join("."))),
    }
    if parse(&out)? != model {
        return Err("The edit did not read back correctly, so nothing was changed.".into());
    }
    Ok(format!("{bom}{out}"))
}

/// One line of an INI file: `(section, key, value, byte range of the value)`.
type IniLine = (String, String, String, (usize, usize));

/// Settings of an INI file in file order. `""` is the part before any `[section]`.
pub fn ini_lines(text: &str) -> Vec<IniLine> {
    let (mut out, mut section, mut pos) = (vec![], String::new(), 0);
    for line in text.split_inclusive('\n') {
        let t = line.trim_start_matches('\u{feff}').trim();
        if let Some(s) = t.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            section = s.trim().to_string();
        } else if !t.starts_with(['#', ';']) {
            if let Some(eq) = line.find('=') {
                let raw = &line[eq + 1..];
                let cut = [" # ", " ; "].iter().filter_map(|c| raw.find(c)).min().unwrap_or(raw.len());
                let val = raw[..cut].trim();
                // An empty value sits right after the `=`, never on the next line.
                let lead = if val.is_empty() { 0 } else { raw.len() - raw.trim_start().len() };
                let start = pos + eq + 1 + lead;
                let key = line[..eq].trim_start_matches('\u{feff}').trim().to_string();
                out.push((section.clone(), key, val.to_string(), (start, start + val.len())));
            }
        }
        pos += line.len();
    }
    out
}

pub fn ini_get(text: &str, section: &str, key: &str) -> Option<String> {
    ini_lines(text).into_iter().rev().find(|l| same(l, section, key)).map(|l| l.2)
}

fn same(l: &IniLine, section: &str, key: &str) -> bool {
    l.0.eq_ignore_ascii_case(section) && l.1.eq_ignore_ascii_case(key)
}

/// Sets `key`, or removes its line when `val` is `None` so the runner's own default applies again.
pub fn ini_set(text: &str, section: &str, key: &str, val: Option<&str>) -> Res<String> {
    let bad = |s: &str| s.chars().any(char::is_control);
    if key.trim().is_empty() || key.contains(['=', '[', '#', ';']) || bad(key) || val.is_some_and(bad) {
        return Err(format!("\"{key}\" cannot be written to an INI file."));
    }
    let nl = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let lines = ini_lines(text);
    let mut out = text.to_string();
    let hits: Vec<_> = lines.iter().filter(|l| same(l, section, key)).collect();
    // Back to front, so earlier byte ranges stay valid.
    for l in hits.iter().rev() {
        match val {
            Some(v) if l.2.is_empty() => out.insert_str(l.3 .0, &format!(" {v}")),
            Some(v) => out.replace_range(l.3 .0..l.3 .1, v),
            None => {
                let from = out[..l.3 .0].rfind('\n').map_or(0, |p| p + 1);
                let to = out[l.3 .0..].find('\n').map_or(out.len(), |p| l.3 .0 + p + 1);
                out.replace_range(from..to, "");
            }
        }
    }
    if let (true, Some(v)) = (hits.is_empty(), val) {
        // After the last setting of the section, else right under its header, else at the end.
        let after = lines.iter().rev().find(|l| l.0.eq_ignore_ascii_case(section)).map(|l| l.3 .1).or_else(|| {
            let mut pos = 0;
            text.split_inclusive('\n').find_map(|line| {
                let hit = line.trim().eq_ignore_ascii_case(&format!("[{section}]")).then_some(pos);
                pos += line.len();
                hit
            })
        });
        match after {
            Some(p) => {
                let end = out[p..].find('\n').map_or(out.len(), |n| p + n + 1);
                let lead = if out[..end].ends_with('\n') { "" } else { nl };
                out.insert_str(end, &format!("{lead}{key} = {v}{nl}"));
            }
            None if section.is_empty() => {
                let at = if out.starts_with('\u{feff}') { 3 } else { 0 };
                out.insert_str(at, &format!("{key} = {v}{nl}"));
            }
            None => {
                let lead = if out.is_empty() || out.ends_with('\n') { "" } else { nl };
                out.push_str(&format!("{lead}[{section}]{nl}{key} = {v}{nl}"));
            }
        }
    }
    let rest = |t: &str| -> Vec<_> {
        ini_lines(t).into_iter().filter(|l| !same(l, section, key)).map(|l| (l.0, l.1, l.2)).collect()
    };
    if rest(&out) != rest(text) || ini_get(&out, section, key).as_deref() != val.map(str::trim) {
        return Err("The edit did not read back correctly, so nothing was changed.".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const CFG: &str = "{\r\n  \"paths\": {\r\n    \"dataDir\": \"D:\\\\Games\\\\data\",\r\n    \"odd\": \"a, } \\\" b\"\r\n  },\r\n  \"launch\": {\r\n    \"streamBudget\": 1600,\r\n    \"cardBudget\": 4500,\r\n    \"z\": [1, {\"a\": 2}]\r\n  }\r\n}\r\n";

    #[test]
    fn json_changes_only_the_value() {
        let out = json_set(CFG, &["launch", "cardBudget"], &Value::Null).unwrap();
        assert_eq!(out, CFG.replace("4500", "null"));
        let out = json_set(CFG, &["paths", "dataDir"], &json!("E:\\x")).unwrap();
        assert_eq!(out, CFG.replace("D:\\\\Games\\\\data", "E:\\\\x"));
        assert_eq!(json_set(CFG, &["launch", "z", "1", "a"], &json!(3)).unwrap(), CFG.replace("\"a\": 2", "\"a\": 3"));
    }

    #[test]
    fn json_adds_a_missing_key_in_the_same_style() {
        let out = json_set(CFG, &["launch", "keptMipsMb"], &json!(0)).unwrap();
        assert_eq!(out, CFG.replace("{\"a\": 2}]", "{\"a\": 2}],\r\n    \"keptMipsMb\": 0"));
        assert_eq!(json_set("{}", &["a"], &json!(1)).unwrap(), "{\"a\": 1}");
        let out = json_set("{\n    \"g\": [\n        {\n            \"t\": 1\n        }\n    ]\n}", &["g", "-"], &json!({"t": 2})).unwrap();
        assert_eq!(out, "{\n    \"g\": [\n        {\n            \"t\": 1\n        },\n        {\n            \"t\": 2\n        }\n    ]\n}");
    }

    #[test]
    fn json_refuses_broken_or_unexpected_files() {
        assert!(json_set("{\"a\": 1,}", &["a"], &json!(2)).is_err());
        assert!(json_set("{\"a\": 1}", &["launch", "b"], &json!(2)).is_err());
        assert!(json_set("\u{feff}{\"a\":1}", &["a"], &json!(2)).unwrap().starts_with('\u{feff}'));
    }

    const INI: &str = "# my notes\r\n[picture]\r\nframe_rate = 60   ; capped\r\ndraw_scale=70%\r\n; keep = this\r\n\r\n[untested]\r\nframe_rate = 1\r\n";

    #[test]
    fn ini_changes_only_the_value() {
        assert_eq!(ini_set(INI, "picture", "frame_rate", Some("30")).unwrap(), INI.replace("= 60 ", "= 30 "));
        assert_eq!(ini_set(INI, "picture", "draw_scale", None).unwrap(), INI.replace("draw_scale=70%\r\n", ""));
        let added = ini_set(INI, "picture", "reflex", Some("on")).unwrap();
        assert_eq!(added, INI.replace("70%\r\n", "70%\r\nreflex = on\r\n"));
        assert_eq!(ini_set(INI, "picture", "nope", None).unwrap(), INI);
    }

    #[test]
    fn ini_handles_empty_and_sectionless_files() {
        assert_eq!(ini_set("", "picture", "a", Some("1")).unwrap(), "[picture]\na = 1\n");
        assert_eq!(ini_set("[picture]", "picture", "a", Some("1")).unwrap(), "[picture]\na = 1\n");
        assert_eq!(ini_set("A = Shift, Enter\nB = R", "", "B", Some("Q")).unwrap(), "A = Shift, Enter\nB = Q");
        assert_eq!(ini_set("B =\nC = 1\n", "", "B", Some("Q")).unwrap(), "B = Q\nC = 1\n");
        assert!(ini_set(INI, "picture", "a", Some("1\nb = 2")).is_err());
    }
}
