import { open } from "@tauri-apps/plugin-dialog";
import { useEffect } from "react";
import { api, duration, when } from "../api";
import { useLoad, useStore } from "../state";
import { Button, Loading, PageTitle, Panel, Tip } from "../ui";

export function Playtime() {
  const { over, run } = useStore();
  const { data, error, reload } = useLoad(api.playtime);
  const live = data?.summary.live;
  useEffect(() => {
    if (!live) return;
    const t = setInterval(() => document.hasFocus() && reload(), 20000);
    return () => clearInterval(t);
  }, [live, reload]);

  if (!over?.current) return <PageTitle title="Playtime" text="No runner yet. Add yours in the menu at the top" />;
  if (error) return <PageTitle title="Playtime" text={error} />;
  if (!data) return <Loading text="Counting your hours" />;
  const { summary: s, adrenalin: amd } = data;
  const parts = [
    ["In the world", s.activeSeconds - s.menuSeconds, "bg-accent"],
    ["Menus and map", s.menuSeconds, "bg-muted"],
    ["Loading", s.loadingSeconds, "bg-text/25"],
  ] as const;

  return (
    <>
      <PageTitle title="Playtime" text={data.fromLogs ? undefined : "Counted while this app is open"}>
        <Button
          onClick={() =>
            void open({ filters: [{ name: "Playtime history", extensions: ["json"] }] }).then((f) => {
              if (typeof f === "string")
                void run("Importing", async () => {
                  const n = await api.importHistory(f);
                  return n ? `Added ${n} older ${n === 1 ? "session" : "sessions"}.` : "Nothing new in that file.";
                });
            })
          }
        >
          Import history
        </Button>
      </PageTitle>
      <div className="grid gap-3 md:grid-cols-[1.4fr_1fr]">
        <Panel>
          <div className="flex flex-wrap gap-x-12 gap-y-4">
            <Big name="Playing the game" value={duration(s.activeSeconds)} tip="Without loading" />
            <Big name="Total" value={duration(s.totalSeconds)} tip="With loading" />
          </div>
          <div className="mt-6 flex h-3 gap-0.5 overflow-hidden rounded-full" aria-hidden>
            {parts.map(([name, v, color]) => (
              <span key={name} className={color} style={{ flexGrow: Math.max(v, 0) }} />
            ))}
          </div>
          <ul className="mt-3 flex flex-wrap gap-x-6 gap-y-1 text-[13px] text-muted">
            {parts.map(([name, v, color]) => (
              <li key={name} className="flex items-center gap-2">
                <i className={`size-2 rounded-full ${color}`} /> {name} <span className="text-text">{duration(Math.max(v, 0))}</span>
              </li>
            ))}
          </ul>
        </Panel>
        <Panel className="grid content-between gap-4">
          <Big name="Last 7 days" value={duration(s.weekSeconds)} tip="With loading" />
          <p className="text-muted">
            {s.live ? <span className="text-text">Playing now</span> : `${s.sessions.length} ${s.sessions.length === 1 ? "session" : "sessions"}`}
          </p>
        </Panel>
      </div>

      {amd.available && (
        <Panel title="AMD Software: Adrenalin" className="mt-3" aside={<Button onClick={() => void run("Updating Adrenalin", async () => (await api.syncAdrenalin(), "Adrenalin now shows your game and hours."))}>{amd.listed ? "Update hours" : "Add the game"}</Button>}>
          <p className="max-w-[70ch] text-muted">
            {amd.listed ? `Adrenalin shows ${duration(amd.minutes * 60)}.` : `Shows your hours in Adrenalin.`} Adrenalin restarts for a moment.
          </p>
        </Panel>
      )}

      <Panel title="Sessions" className="mt-3">
        {!s.sessions.length && <p className="text-muted">Play once and come back</p>}
        <table className="w-full text-left">
          <thead className="text-[13px] text-muted">
            <tr>
              {["Started", "Total", "Loading", "Playing", "Ended"].map((h) => (
                <th key={h} className="pb-2 font-normal">
                  {h}
                </th>
              ))}
            </tr>
          </thead>
          <tbody className="tabular-nums">
            {s.sessions.slice(0, 60).map((p) => (
              <tr key={p.startUtc} className="border-t border-line">
                <td className="py-2">{when(p.startUtc)}</td>
                <td>{duration(p.durationSeconds)}</td>
                <td className="text-muted">{p.loadingSeconds === null ? "-" : duration(p.loadingSeconds)}</td>
                <td>{duration(p.durationSeconds - (p.loadingSeconds ?? 0))}</td>
                <td className={p.status === "Crashed" ? "text-bad" : p.status === "Playing now" ? "text-text" : "text-muted"}>{p.status}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Panel>
    </>
  );
}

function Big({ name, value, tip }: { name: string; value: string; tip: string }) {
  return (
    <div>
      <div className="flex items-center gap-1 text-muted">
        {name} <Tip text={tip} />
      </div>
      <div className="mt-1 font-display text-4xl font-semibold tabular-nums">{value}</div>
    </div>
  );
}
