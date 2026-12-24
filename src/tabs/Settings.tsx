import { useEffect, useState } from "react";
import { api, choiceName, same, when, type Json, type Setting } from "../api";
import { Icon } from "../icons";
import { useLoad, useStore } from "../state";
import { Impact, Loading, PageTitle, Range, Toggle } from "../ui";

type Save = (v: Json) => Promise<boolean>;

const SEEN = {
  loaded: ["check", "text-good", "Used by the game"],
  waiting: ["clock", "text-warn", "Next time you play"],
  ignored: ["error", "text-bad", "The game ignored this"],
} as const;

const cost = (s: Setting) => {
  const word = ["none", "low", "medium", "high"];
  return `FPS cost: ${word[s.fps]}\nGraphics memory: ${word[s.vram]}\nEffect on looks: ${word[s.looks]}`;
};

/** Every control here writes to the real file at once. */
export function Settings() {
  const { over, prefs, settings, run } = useStore();
  const { data, error } = useLoad(api.settings);
  const [group, setGroup] = useState("");
  const [find, setFind] = useState("");

  const r = over?.current;
  if (over && !r) return <PageTitle title="Settings" text="No runner yet. Add yours in the menu at the top" />;
  if (error) return <PageTitle title="Settings" text={error} />;
  if (!data || !r) return <Loading text="Reading your settings" />;

  const now = (s: Setting) => data.values[s.id] ?? null;
  // A setting with one safe value is only worth showing while it has another one.
  const known = settings.filter((s) => s.id in data.values && (s.choices.length > 1 || !same(now(s), s.choices[0]?.value ?? null)));
  if (!known.length) return <PageTitle title="Settings" text={`${r.name} has no settings this app can change`} />;

  const groups = [...new Set(known.map((s) => s.group))];
  const open = groups.includes(group) ? group : groups[0];
  const words = find.trim().toLowerCase();
  const shown = known.filter((s) => (words ? `${s.label} ${s.help} ${s.id}`.toLowerCase().includes(words) : s.group === open));

  const fileOf = (s: Setting) => (s.place === "launch" ? r.config : s.place === "env" ? "your Windows variables" : r.settings) ?? "";
  const files = [...new Set(shown.map(fileOf))];
  const save = (s: Setting) => (v: Json) =>
    run("Saving", async () => {
      await api.apply(`${s.label}: ${choiceName(s, v)}`, [[s.id, v]]);
      return `${s.label}: ${choiceName(s, v)}`;
    });

  const seen = Object.values(data.proof?.seen ?? {});
  const count = (k: keyof typeof SEEN) => seen.filter((x) => x === k).length;
  const proof = data.proof
    ? `The game confirmed ${count("loaded")} settings on ${when(data.proof.time)}${count("waiting") ? `, ${count("waiting")} waiting for the next start` : ""}`
    : "Play once to see which settings the game loads";

  return (
    <>
      <PageTitle title="Settings" text={proof}>
        <label className="field flex w-56 items-center gap-2">
          <Icon name="search" size={14} className="text-muted" />
          <input type="search" aria-label="Find a setting" placeholder="Search" className="min-w-0 flex-1 bg-transparent outline-none" value={find} onChange={(e) => setFind(e.target.value)} />
        </label>
      </PageTitle>

      <div className="grid grid-cols-[176px_minmax(0,1fr)] items-start gap-6">
        <div role="group" aria-label="Kinds of settings" className="sticky top-0 grid gap-0.5">
          {groups.map((g) => {
            const on = !words && g === open;
            return (
              <button
                key={g}
                type="button"
                aria-pressed={on}
                onClick={() => (setGroup(g), setFind(""))}
                className={`-ml-3 min-h-8 rounded-lg px-3 text-left transition-colors ${on ? "bg-raised font-medium text-text" : "text-muted hover:bg-card hover:text-text"}`}
              >
                {g}
              </button>
            );
          })}
        </div>

        <section className="panel px-5 pt-4 pb-2">
          <h2 className="mb-1 text-base">{words ? `Results for "${find.trim()}"` : open}</h2>
          {!shown.length && <p className="pb-3 text-muted">Nothing found</p>}
          {shown.some((s) => s.place === "untested") && !words && (
            <p className="mb-2 max-w-[62ch] text-muted">Not all of these are tested. Change one at a time</p>
          )}
          <div className="divide-y divide-line">
            {shown.map((s) => {
              const mark = data.proof?.seen[s.id];
              const [icon, color, text] = SEEN[mark ?? "loaded"];
              return (
                <div key={s.id} className="flex items-center gap-6 py-3">
                  <div className="min-w-0 flex-1">
                    <div className="flex items-center gap-2 font-medium">
                      {s.label}
                      {mark && (
                        <span title={text} className={`flex items-center gap-1 text-xs font-normal ${color}`}>
                          <Icon name={icon} size={12} label={text} /> {mark !== "loaded" && text}
                        </span>
                      )}
                      {prefs.advanced && <span className="mono font-normal text-faint">{s.id}</span>}
                    </div>
                    <p className="text-[13px] text-muted" title={cost(s)}>
                      {s.help}
                    </p>
                    {prefs.advanced && s.fps + s.vram + s.looks > 0 && (
                      <div className="mt-1">
                        <Impact fps={s.fps} vram={s.vram} looks={s.looks} />
                      </div>
                    )}
                  </div>
                  <Control s={s} value={now(s)} save={save(s)} exact={prefs.advanced && s.id === "streamBudget"} />
                </div>
              );
            })}
          </div>
        </section>
      </div>
      <p className="mt-4 text-xs break-all text-faint select-text">{files.join(" and ")}</p>
    </>
  );
}

function Control({ s, value, save, exact }: { s: Setting; value: Json; save: Save; exact: boolean }) {
  const [off, on] = s.choices;
  if (exact) return <Exact name={s.label} value={value} save={save} />;
  if (s.choices.length === 2 && off?.label === "Off" && on) {
    // When "on" is the default, a file that spells it out is on as well.
    const is = same(value, on.value) || (on.value === null && !same(value, off.value));
    return <Toggle label={s.label} on={is} onChange={(v) => void save(v ? on.value : off.value)} />;
  }
  const at = s.choices.findIndex((c) => same(value, c.value));
  if (at >= 0 && s.choices.length > 4 && s.choices.every((c) => /^\d+%/.test(c.label))) return <Steps s={s} at={at} save={save} />;
  return (
    <select aria-label={s.label} className="field w-44 shrink-0" value={JSON.stringify(value)} onChange={(e) => void save(JSON.parse(e.target.value) as Json)}>
      {at < 0 && <option value={JSON.stringify(value)}>{value === null ? "Default" : String(value)} (now)</option>}
      {s.choices.map((c) => (
        <option key={c.label} value={JSON.stringify(c.value)}>
          {c.label}
        </option>
      ))}
    </select>
  );
}

/** A slider that stops only at values the runner accepts, and saves when you let go. */
function Steps({ s, at, save }: { s: Setting; at: number; save: Save }) {
  const [i, setI] = useState(at);
  useEffect(() => setI(at), [at]);
  const done = () => {
    if (i !== at) void save(s.choices[i]?.value ?? null).then((ok) => ok || setI(at));
  };
  return (
    <span className="grid w-44 shrink-0">
      <span className="text-right tabular-nums">{s.choices[i]?.label}</span>
      <Range steps={s.choices.length - 1} aria-label={s.label} aria-valuetext={s.choices[i]?.label} min={0} max={s.choices.length - 1} value={i} onChange={(e) => setI(Number(e.target.value))} onPointerUp={done} onKeyUp={done} />
    </span>
  );
}

/** An exact number of megabytes. Empty means automatic. */
function Exact({ name, value, save }: { name: string; value: Json; save: Save }) {
  const [text, setText] = useState(String(value ?? ""));
  useEffect(() => setText(String(value ?? "")), [value]);
  const done = () => {
    const v = text ? Number(text) : null;
    if (!same(value, v)) void save(v).then((ok) => ok || setText(String(value ?? "")));
  };
  return (
    <span className="flex shrink-0 items-center gap-2">
      <input type="number" aria-label={name} className="field w-36" placeholder="Automatic" value={text} onChange={(e) => setText(e.target.value)} onBlur={done} onKeyDown={(e) => e.key === "Enter" && done()} />
      MB
    </span>
  );
}
