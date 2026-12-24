import { open } from "@tauri-apps/plugin-dialog";
import { useEffect } from "react";
import { api, duration, when } from "../api";
import { useLoad, useStore } from "../state";
import { Button, Glass, Loading, PageTitle, Tip } from "../ui";

export function Playtime() {
  const { over, run } = useStore();
  const { data, error, reload } = useLoad(api.playtime);
  const live = data?.summary.live;
  useEffect(() => {
    if (!live) return;
    const t = setInterval(() => document.hasFocus() && reload(), 20000);
    return () => clearInterval(t);
  }, [live, reload]);

  if (!over?.current) return <PageTitle title="Playtime" text="No runner was found yet. Add yours with the menu at the top." />;
  if (error) return <PageTitle title="Playtime" text={error} />;
  if (!data) return <Loading text="Counting your hours" />;
  const { summary: s, adrenalin: amd } = data;
  const parts = [
    ["In the world", s.activeSeconds - s.menuSeconds, "bg-magenta"],
    ["Menus and map", s.menuSeconds, "bg-lilac"],
    ["Loading", s.loadingSeconds, "bg-white/25"],
  ] as const;

  return (
    <>
      <PageTitle title="Playtime" text={data.fromLogs ? "Read from your logs and kept forever, even after the launcher deletes them." : "This runner keeps no logs, so hours are counted while this app is open."}>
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
          Import older history
        </Button>
      </PageTitle>
      <div className="grid gap-3 md:grid-cols-[1.4fr_1fr]">
        <Glass>
          <div className="flex flex-wrap gap-x-12 gap-y-4">
            <Big name="Playing the game" value={duration(s.activeSeconds)} tip="Your time without starting up and loading shaders." />
            <Big name="Total" value={duration(s.totalSeconds)} tip="Everything from start to exit, with loading." />
          </div>
          <div className="mt-6 flex h-3 gap-0.5 overflow-hidden rounded-full bg-white/6" aria-hidden>
            {parts.map(([name, v, color]) => (
              <span key={name} className={`${color} transition-[flex-grow] duration-700`} style={{ flexGrow: Math.max(v, 0) }} />
            ))}
          </div>
          <ul className="mt-3 flex flex-wrap gap-x-6 gap-y-1 text-[13px] text-muted">
            {parts.map(([name, v, color]) => (
              <li key={name} className="flex items-center gap-2">
                <i className={`size-2 rounded-full ${color}`} /> {name} <span className="text-text">{duration(Math.max(v, 0))}</span>
              </li>
            ))}
          </ul>
          {s.unknownLoading > 0 && (
            <p className="mt-3 text-[13px] text-muted">
              {s.unknownLoading} {s.unknownLoading === 1 ? "session has" : "sessions have"} no loading time on record, so all of it counts as playing.
            </p>
          )}
        </Glass>
        <Glass className="grid content-between gap-4">
          <Big name="Last 7 days" value={duration(s.weekSeconds)} tip="Total time of sessions that started in the last seven days." />
          <p className="text-muted">
            {s.live ? <b className="font-semibold text-peach">Playing now. This session is counted live.</b> : `${s.sessions.length} ${s.sessions.length === 1 ? "session" : "sessions"} on record.`}
          </p>
        </Glass>
      </div>

      {amd.available && (
        <Glass title="AMD Software: Adrenalin" className="mt-3" aside={<Button onClick={() => void run("Updating Adrenalin", async () => (await api.syncAdrenalin(), "Adrenalin now shows your game and hours."))}>{amd.listed ? "Update hours" : "Add the game"}</Button>}>
          <p className="max-w-[70ch] text-muted">
            {amd.listed ? `Adrenalin lists ${over.current.name} with ${duration(amd.minutes * 60)}.` : `Shows ${over.current.name} in Adrenalin as Grand Theft Auto VI, with its icon and your hours.`} Adrenalin closes for a moment and starts again. Its game list is backed up first.
          </p>
        </Glass>
      )}

      <Glass title="Sessions" className="mt-3">
        {!s.sessions.length && <p className="text-muted">Nothing here yet. Play once and come back.</p>}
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
              <tr key={p.startUtc} className="border-t border-white/6">
                <td className="py-2">{when(p.startUtc)}</td>
                <td>{duration(p.durationSeconds)}</td>
                <td className="text-muted">{p.loadingSeconds === null ? "unknown" : duration(p.loadingSeconds)}</td>
                <td>{duration(p.durationSeconds - (p.loadingSeconds ?? 0))}</td>
                <td className={p.status === "Crashed" ? "text-coral" : p.status === "Playing now" ? "text-peach" : "text-muted"}>{p.status}</td>
              </tr>
            ))}
          </tbody>
        </table>
      </Glass>
    </>
  );
}

function Big({ name, value, tip }: { name: string; value: string; tip: string }) {
  return (
    <div>
      <div className="flex items-center gap-1 text-muted">
        {name} <Tip text={tip} />
      </div>
      <div className="font-display text-4xl font-semibold tabular-nums">{value}</div>
    </div>
  );
}
