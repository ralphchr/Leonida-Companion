import { Check, CircleAlert, Clock, Search } from "lucide-react";
import { useEffect, useState } from "react";
import { api, choiceName, same, when, type Json, type Setting } from "../api";
import { useLoad, useStore } from "../state";
import { Glass, Impact, Loading, PageTitle, Tip, Toggle } from "../ui";

type Save = (v: Json) => Promise<boolean>;

const SEEN = {
  loaded: [Check, "text-lilac", "The game uses this"],
  waiting: [Clock, "text-peach", "Starts the next time you play"],
  ignored: [CircleAlert, "text-coral", "The game started with another value"],
} as const;

/** Every control here writes to the real file at once. */
export function Settings() {
  const { over, prefs, settings, run } = useStore();
  const { data, error } = useLoad(api.settings);
  const [group, setGroup] = useState("");
  const [find, setFind] = useState("");

  const r = over?.current;
  if (over && !r) return <PageTitle title="Settings" text="No runner was found yet. Add yours with the menu at the top." />;
  if (error) return <PageTitle title="Settings" text={error} />;
  if (!data || !r) return <Loading text="Reading your settings" />;

  const now = (s: Setting) => data.values[s.id] ?? null;
  // A setting with one safe value is only worth showing while it has another one.
  const known = settings.filter((s) => s.id in data.values && (s.choices.length > 1 || !same(now(s), s.choices[0]?.value ?? null)));
  if (!known.length) return <PageTitle title="Settings" text={`${r.name} keeps no settings that can be changed safely from outside. Crash checks, storage and playtime still work.`} />;

  const groups = [...new Set(known.map((s) => s.group))];
  const open = groups.includes(group) ? group : groups[0];
  const words = find.trim().toLowerCase();
  const shown = known.filter((s) => (words ? `${s.label} ${s.help} ${s.id}`.toLowerCase().includes(words) : s.group === open));

  const fileOf = (s: Setting) => (s.place === "launch" ? r.config : s.place === "env" ? "your Windows variables" : r.settings) ?? "";
  const files = [...new Set(shown.map(fileOf))];
  const save = (s: Setting) => (v: Json) =>
    run("Saving", async () => {
      await api.apply(`${s.label}: ${choiceName(s, v)}`, [[s.id, v]]);
      return `${s.label} is now ${choiceName(s, v)}. Saved in ${fileOf(s).split("\\").pop()}.`;
    });

  const seen = Object.values(data.proof?.seen ?? {});
  const count = (k: keyof typeof SEEN) => seen.filter((x) => x === k).length;
  const proof = data.proof
    ? `When you last started the game (${when(data.proof.time)}), its log confirmed ${count("loaded")} of your settings.${count("waiting") ? ` ${count("waiting")} changed since then and will load next time.` : ""}`
    : "Play once and the app will check here that the game really loaded them.";

  return (
    <>
      <PageTitle title="Your settings" text={`Every change is saved to the real file at once, and Backups can undo it. ${proof}`}>
        <label className="field flex w-60 items-center gap-2">
          <Search size={15} className="text-muted" />
          <input type="search" aria-label="Find a setting" placeholder="Find a setting" className="min-w-0 flex-1 bg-transparent outline-none" value={find} onChange={(e) => setFind(e.target.value)} />
        </label>
      </PageTitle>

      <div role="group" aria-label="Kinds of settings" className="mb-3 flex flex-wrap gap-2">
        {groups.map((g) => {
          const on = !words && g === open;
          return (
            <button
              key={g}
              type="button"
              aria-pressed={on}
              onClick={() => (setGroup(g), setFind(""))}
              className={`btn btn-soft !min-h-9 !px-4 text-[13px] ${on ? "!border-lilac/60 !bg-violet/25" : "text-muted"}`}
            >
              {g}
            </button>
          );
        })}
      </div>

      <Glass title={words ? `Results for "${find.trim()}"` : open}>
        {!shown.length && <p className="text-muted">Nothing matches. Try a shorter word.</p>}
        {shown.some((s) => s.place === "untested") && !words && (
          <p className="mb-2 text-[13px] text-muted">Some of these are the game's own quality levels. The runner passes them on but has not tested them all, so change one at a time.</p>
        )}
        <div className="grid gap-x-10 lg:grid-cols-2">
          {shown.map((s) => {
            const mark = data.proof?.seen[s.id];
            const [Icon, color, text] = SEEN[mark ?? "loaded"];
            return (
              <div key={s.id} className="flex min-h-16 items-center gap-4 border-b border-white/6 py-2.5">
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-1.5 font-semibold">
                    {s.label} <Tip text={s.help} />
                    {mark && (
                      <span title={text} className={color}>
                        <Icon size={14} aria-label={text} />
                      </span>
                    )}
                  </div>
                  {mark && mark !== "loaded" ? (
                    <span className={`text-xs ${color}`}>{text}</span>
                  ) : prefs.advanced ? (
                    <span className="mono block text-muted">{s.id}</span>
                  ) : (
                    s.fps + s.vram + s.looks > 0 && <Impact fps={s.fps} vram={s.vram} looks={s.looks} />
                  )}
                </div>
                <Control s={s} value={now(s)} save={save(s)} exact={prefs.advanced && s.id === "streamBudget"} />
              </div>
            );
          })}
        </div>
      </Glass>
      <p className="mt-3 text-xs break-all text-muted select-text">Saved in {files.join(" and ")}</p>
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
    <select aria-label={s.label} className="field w-44" value={JSON.stringify(value)} onChange={(e) => void save(JSON.parse(e.target.value) as Json)}>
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
    <span className="grid w-44 gap-1">
      <span className="text-right text-[13px] font-semibold tabular-nums">{s.choices[i]?.label}</span>
      <input type="range" aria-label={s.label} aria-valuetext={s.choices[i]?.label} className="w-full accent-magenta" min={0} max={s.choices.length - 1} value={i} onChange={(e) => setI(Number(e.target.value))} onPointerUp={done} onKeyUp={done} />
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
    <span className="flex items-center gap-2">
      <input type="number" aria-label={name} className="field w-32" placeholder="Automatic" value={text} onChange={(e) => setText(e.target.value)} onBlur={done} onKeyDown={(e) => e.key === "Enter" && done()} />
      MB
    </span>
  );
}
