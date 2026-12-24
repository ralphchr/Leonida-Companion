import { useEffect, useState } from "react";
import { api, choiceName, type Change, type Goal } from "../api";
import { Icon } from "../icons";
import { useLoad, useStore } from "../state";
import { Button, Checkbox, Loading, PageTitle, Panel, Segmented } from "../ui";

const GOALS: [Goal, string][] = [
  ["stable", "Smooth"],
  ["balanced", "Balanced"],
  ["quality", "Best looks"],
];

/** The locks most people want, by the settings they protect. */
const LOCKS: [string, string[]][] = [
  ["Keep resolution", ["resolution", "ultrawide"]],
  ["Keep crowds", ["crowd_density", "traffic_density"]],
  ["Keep frame generation", ["frame_generation", "frame_generator"]],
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

  if (!over?.current) return <PageTitle title="Optimize" text="No runner yet. Add yours in the menu at the top" />;
  if (error) return <PageTitle title="Optimize" text={error} />;
  if (!data) return <Loading text="Finding the best settings" />;

  const info = (id: string) => settings.find((s) => s.id === id);
  const setLock = (ids: string[], on: boolean) => setPrefs({ ...prefs, locks: [...prefs.locks.filter((l) => !ids.includes(l)), ...(on ? ids : [])] });
  const { changes, warnings, headline } = data.plan;
  const picked = changes.filter((c) => !skip.has(c.id) && !c.locked);
  const known = settings.filter((s) => s.id in data.values);

  if (!known.length)
    return (
      <PageTitle
        title="Optimize"
        text={`${over.current.name} has no settings this app can change`}
      />
    );

  const save = (label: string, list: Change[]) =>
    void run("Saving settings", async () => {
      const done = await api.apply(label, list);
      return done ? `Saved ${list.length} ${list.length === 1 ? "setting" : "settings"}` : "Everything was already set";
    });

  return (
    <>
      <PageTitle title="Optimize" text={headline}>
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
              className={`btn btn-soft !px-3 text-[13px] ${on ? "" : "text-muted"}`}
            >
              <Icon name={on ? "lock" : "unlock"} size={14} className={on ? "text-accent-soft" : ""} /> {label}
            </button>
          );
        })}
      </div>

      {warnings.length > 0 && (
        <Panel className="mb-3">
          <ul className="grid gap-2">
            {warnings.map((w) => (
              <li key={w} className="flex items-center gap-3">
                <Icon name="warn" className="text-warn" /> {w}
              </li>
            ))}
          </ul>
        </Panel>
      )}

      <Panel
        title={changes.length ? "Changes" : "Nothing to change"}
        aside={
          changes.length > 0 && (
            <Button main disabled={!picked.length} onClick={() => save(`Optimize: ${GOALS.find((g) => g[0] === goal)?.[1]}`, picked.map((c) => [c.id, c.after]))}>
              Apply {picked.length} {picked.length === 1 ? "change" : "changes"}
            </Button>
          )
        }
      >
        {!changes.length && <p className="text-muted">Your settings already fit this goal</p>}
        <ul className="divide-y divide-line">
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
                  <div className="flex items-center gap-1 font-semibold">
                    {s?.label ?? c.id}
                    {prefs.advanced && <span className="mono text-muted">{c.id}</span>}
                  </div>
                  <p className="text-[13px] text-muted">{c.why}</p>
                </div>
                <div className="flex shrink-0 items-center gap-3 text-right">
                  <span className="text-muted">{choiceName(s, c.before)}</span>
                  <Icon name="arrow" size={12} className="text-faint" />
                  <span className="font-semibold">{choiceName(s, c.after)}</span>
                </div>
                {prefs.advanced && (
                  <button
                    type="button"
                    aria-label={`${c.locked ? "Unlock" : "Lock"} ${s?.label ?? c.id}`}
                    aria-pressed={c.locked}
                    onClick={() => setLock([c.id], !c.locked)}
                    className="grid size-8 place-items-center rounded-lg text-muted hover:bg-raised hover:text-text"
                  >
                    <Icon name={c.locked ? "lock" : "unlock"} size={14} className={c.locked ? "text-accent-soft" : ""} />
                  </button>
                )}
              </li>
            );
          })}
        </ul>
      </Panel>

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
    <Panel className="mt-3" title="Start command">
      <p className="mb-3 text-muted">Paste this into PowerShell to start the game</p>
      <p className="well mono px-3 py-2 break-all">{line}</p>
      <div className="mt-3 flex gap-2">
        <Button small onClick={() => setRt(!rt)}>
          Ray tracing {rt ? "on" : "off"}
        </Button>
        <Button small onClick={() => void navigator.clipboard.writeText(line).then(() => say("Copied"))}>
          Copy
        </Button>
      </div>
    </Panel>
  );
}
