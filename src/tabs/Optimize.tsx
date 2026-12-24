import { ArrowRight, Lock, LockOpen, TriangleAlert } from "lucide-react";
import { useEffect, useState } from "react";
import { api, choiceName, type Change, type Goal } from "../api";
import { useLoad, useStore } from "../state";
import { Button, Checkbox, Glass, Loading, PageTitle, Segmented, Tip } from "../ui";

const GOALS: [Goal, string][] = [
  ["stable", "Stable 30 (60 with 2x)"],
  ["balanced", "Balanced"],
  ["quality", "Max quality"],
];

/** The locks most people want, by the settings they protect. */
const LOCKS: [string, string[]][] = [
  ["Lock resolution", ["resolution", "ultrawide"]],
  ["Lock crowds and traffic", ["crowd_density", "traffic_density"]],
  ["Keep my frame generation", ["frame_generation", "frame_generator"]],
];

export function Optimize() {
  const { over, prefs, setPrefs, settings, run } = useStore();
  const [goal, setGoal] = useState<Goal>("stable");
  const { data, error } = useLoad(() => api.plan(goal), goal + prefs.locks.join());
  const [skip, setSkip] = useState<Set<string>>(new Set());

  // Start from the suggested ticks whenever a new plan arrives.
  useEffect(() => {
    setSkip(new Set(data?.plan.changes.filter((c) => !c.selected).map((c) => c.id)));
  }, [data]);

  if (!over?.current) return <PageTitle title="Optimize" text="No runner was found yet. Add yours with the menu at the top." />;
  if (error) return <PageTitle title="Optimize" text={error} />;
  if (!data) return <Loading text="Working out the best settings" />;

  const info = (id: string) => settings.find((s) => s.id === id);
  const setLock = (ids: string[], on: boolean) => setPrefs({ ...prefs, locks: [...prefs.locks.filter((l) => !ids.includes(l)), ...(on ? ids : [])] });
  const { changes, warnings, headline } = data.plan;
  const picked = changes.filter((c) => !skip.has(c.id) && !c.locked);
  const known = settings.filter((s) => s.id in data.values);

  if (!known.length)
    return (
      <PageTitle
        title="Optimize"
        text={`${over.current.name} keeps no settings that can be changed safely from outside. Crash checks, storage and playtime still work.`}
      />
    );

  const save = (label: string, list: Change[]) =>
    void run("Saving settings", async () => {
      const done = await api.apply(label, list);
      return done ? `Saved ${list.length} ${list.length === 1 ? "setting" : "settings"}. You can undo this in Backups.` : "Everything was already set.";
    });

  return (
    <>
      <PageTitle title="Optimize for your PC" text={headline}>
        <Segmented label="Goal" value={goal} options={GOALS} onChange={setGoal} />
      </PageTitle>

      <div className="mb-3 flex flex-wrap gap-2">
        {LOCKS.filter(([, ids]) => ids.some((i) => i in data.values)).map(([label, ids]) => {
          const on = ids.every((i) => prefs.locks.includes(i));
          return (
            <button
              key={label}
              type="button"
              aria-pressed={on}
              onClick={() => setLock(ids, !on)}
              className={`btn btn-soft !min-h-9 !px-4 text-[13px] ${on ? "!border-lilac/60 !bg-violet/25" : "text-muted"}`}
            >
              {on ? <Lock size={14} /> : <LockOpen size={14} />} {label}
            </button>
          );
        })}
      </div>

      {warnings.length > 0 && (
        <Glass className="mb-3 grid gap-2.5 !py-4">
          {warnings.map((w) => (
            <p key={w} className="flex gap-3">
              <TriangleAlert size={17} className="mt-0.5 shrink-0 text-peach" /> {w}
            </p>
          ))}
        </Glass>
      )}

      <Glass
        title={changes.length ? "Before and after" : "Nothing to change"}
        aside={
          changes.length > 0 && (
            <Button main disabled={!picked.length} onClick={() => save(`Optimize: ${GOALS.find((g) => g[0] === goal)?.[1]}`, picked.map((c) => [c.id, c.after]))}>
              Apply {picked.length} {picked.length === 1 ? "change" : "changes"}
            </Button>
          )
        }
      >
        {!changes.length && <p className="text-muted">Your settings already match this goal.</p>}
        <ul className="divide-y divide-white/6">
          {changes.map((c) => {
            const s = info(c.id);
            const on = !skip.has(c.id) && !c.locked;
            return (
              <li key={c.id} className={`flex items-center gap-4 py-3 transition-opacity ${on ? "" : "opacity-60"}`}>
                <Checkbox
                  label={`Change ${s?.label ?? c.id}`}
                  on={on}
                  disabled={c.locked}
                  onChange={(v) => {
                    const next = new Set(skip);
                    if (v) next.delete(c.id);
                    else next.add(c.id);
                    setSkip(next);
                  }}
                />
                <div className="min-w-0 flex-1">
                  <div className="flex items-center gap-1.5 font-semibold">
                    {s?.label ?? c.id}
                    {s && <Tip text={s.help} />}
                    {prefs.advanced && <span className="mono text-muted">{c.id}</span>}
                  </div>
                  <p className="text-[13px] text-muted">{c.why}</p>
                </div>
                <div className="flex shrink-0 items-center gap-2.5 text-right">
                  <span className="text-muted">{choiceName(s, c.before)}</span>
                  <ArrowRight size={15} className="text-muted" />
                  <b className="font-semibold text-peach">{choiceName(s, c.after)}</b>
                </div>
                {prefs.advanced && (
                  <button
                    type="button"
                    aria-label={`${c.locked ? "Unlock" : "Lock"} ${s?.label ?? c.id}`}
                    aria-pressed={c.locked}
                    onClick={() => setLock([c.id], !c.locked)}
                    className="grid size-8 place-items-center rounded-full text-muted hover:bg-white/10 hover:text-text"
                  >
                    {c.locked ? <Lock size={15} /> : <LockOpen size={15} />}
                  </button>
                )}
              </li>
            );
          })}
        </ul>
      </Glass>

      {over.current.family === "env" && over.current.exe && <LaunchLine />}
    </>
  );
}

/** Ray tracing on VIctory runners is a start option, not a setting, so it can only be shown. */
function LaunchLine() {
  const { over, say } = useStore();
  const [rt, setRt] = useState(false);
  if (!over?.current?.exe?.toLowerCase().includes("victory")) return null;
  const line = `& "${over.current.exe}" run "${over.gameExe ?? "game_scarlett_master.exe"}" --console series-s --execute ${rt ? "--rt" : "--no-rt"}`;
  return (
    <Glass className="mt-3" title="Start command">
      <p className="mb-3 text-muted">This runner takes ray tracing as a start option. Paste this into PowerShell to start the game.</p>
      <p className="well mono px-3.5 py-3 break-all">{line}</p>
      <div className="mt-3 flex gap-2">
        <Button small onClick={() => setRt(!rt)}>
          Ray tracing {rt ? "on" : "off"}
        </Button>
        <Button small onClick={() => void navigator.clipboard.writeText(line).then(() => say("Copied."))}>
          Copy
        </Button>
      </div>
    </Glass>
  );
}
