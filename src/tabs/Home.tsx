import type { ReactNode } from "react";
import { api, mbToGb } from "../api";
import { Icon } from "../icons";
import { useStore } from "../state";
import { Dial, Loading, PageTitle, Panel } from "../ui";

export function Home() {
  const { over, go, run } = useStore();
  if (!over) return <Loading />;
  const { hardware: h, current, running, telemetry: t, budgetMb } = over;
  const gb = (mb: number) => mb / 1024;
  const used = t?.medianBudgetMb ? t.peakUsedMb / t.medianBudgetMb : 0;
  const c = h.drives.find((d) => d.letter === "C:");
  const gameDrive = h.drives.find((d) => (over.gameExe ?? current?.exe ?? "").toUpperCase().startsWith(d.letter));
  const cardGb = Math.ceil(gb(h.gpu?.vramMb ?? budgetMb)) || 1;
  const lowRam = h.ramFreeMb / h.ramMb < 0.1;
  const playing = running.some((p) => !p.name.toLowerCase().includes("launcher"));

  const fixCamera = () =>
    void run("Fixing the camera", async () => {
      await api.setBinding("VehicleAutoCenter", "off");
      return "Driving camera fixed";
    });

  const actions = [
    ["repair", "Fix my crash", "Finds the reason in your logs", () => go("doctor")],
    ["speed", "Optimize for my PC", "Picks settings for your hardware", () => go("optimize")],
    ["clean", "Free up C: drive", "Clears and moves big files", () => go("storage")],
    ["camera", "Fix driving camera", "Stops it snapping back", fixCamera],
  ] as const;

  const facts = [
    ["Graphics", h.gpu ? `${h.gpu.name}, ${mbToGb(h.gpu.vramMb)} GB (${mbToGb(budgetMb)} GB usable)` : "Not found"],
    ["Processor", `${h.cpu}, ${h.cores} cores, ${h.threads} threads${h.hybrid ? ", mixed core types" : ""}`],
    ["Memory", `${mbToGb(h.ramMb)} GB. Page file: ${h.pagefileText}`],
    ["Screen", `${h.width} x ${h.height} at ${h.refresh} Hz (${h.aspect})`],
    ["Game", over.gameExe ?? "game_scarlett_master.exe was not found"],
    ["Runner", current?.exe],
    ["Launcher file", current?.config],
    ["Settings file", current?.settings],
    ["Shaders", current?.cache],
    ["Saves", current?.title],
    ["Logs", current?.logs],
  ].filter((f): f is [string, string] => !!f[1]);

  return (
    <>
      <PageTitle title="Your PC" text={current ? `${h.gpu?.name ?? "No graphics card found"}` : "No runner yet. Add yours in the menu at the top"} />
      <section className="panel" aria-label="How your PC is doing">
        <div className="grid grid-cols-[1.3fr_1fr_1fr] divide-x divide-line py-5">
          <Gauge name="Graphics memory" warn={used > 0.95} words={!t ? "Play once to measure" : used > 1 ? "Too full while you play" : used > 0.95 ? "Nearly full" : "Fits well"}>
            <Dial size={232} value={gb(t?.peakUsedMb ?? 0)} max={cardGb} red={[gb(budgetMb), cardGb]} big={`${mbToGb(t?.peakUsedMb ?? budgetMb)} GB`} small={t ? `of ${mbToGb(t.medianBudgetMb)} usable` : "usable"} />
          </Gauge>
          <Gauge name="System memory" warn={lowRam || !h.pagefileManaged} words={h.pagefileManaged ? "Page file is automatic" : `Page file: ${h.pagefileText}`}>
            <Dial value={gb(h.ramFreeMb)} max={Math.ceil(gb(h.ramMb))} red={[0, gb(h.ramMb) / 10]} big={`${mbToGb(h.ramFreeMb)} GB`} small={`free of ${mbToGb(h.ramMb)}`} />
          </Gauge>
          <Gauge name="Storage" warn={!!c && c.freeGb < 20} words={!gameDrive ? "No game found yet" : gameDrive.letter === "C:" ? "The game is on C:" : `${Math.round(gameDrive.freeGb)} GB free on ${gameDrive.letter}`}>
            {c && <Dial value={c.freeGb} max={c.totalGb} red={[0, 20]} big={`${Math.round(c.freeGb)} GB`} small="free on C:" />}
          </Gauge>
        </div>
        <p className="flex min-h-12 items-center gap-3 border-t border-line px-5">
          <i className={`size-2 rounded-full ${running.length ? "bg-warn" : current ? "bg-good" : "bg-faint"}`} />
          {playing ? "The game is running" : running.length ? `${running.map((p) => p.name).join(", ")} is open` : current ? `${current.name} is closed` : "No runner found"}
          <span className="text-muted">{running.length ? "Close it to change settings" : current ? "Safe to change settings" : "Add yours in the menu at the top"}</span>
        </p>
      </section>

      <div className="mt-4 grid items-start gap-4 lg:grid-cols-[2fr_3fr]">
        <section className="panel p-2" aria-label="Quick fixes">
          {actions.map(([icon, title, text, act]) => (
            <button key={title} type="button" onClick={act} className="flex min-h-15 w-full items-center gap-4 rounded-lg px-3 py-2 text-left transition-colors hover:bg-raised">
              <Icon name={icon} size={18} className="text-muted" />
              <span className="min-w-0 flex-1">
                <span className="block font-medium">{title}</span>
                <span className="block text-[13px] text-muted">{text}</span>
              </span>
              <Icon name="right" size={10} className="text-faint" />
            </button>
          ))}
        </section>
        <Panel title="What the scan found">
          <dl className="grid grid-cols-[96px_minmax(0,1fr)] gap-x-4 gap-y-2">
            {facts.map(([k, v]) => (
              <div key={k} className="contents">
                <dt className="text-muted">{k}</dt>
                <dd className="truncate select-text" title={v}>
                  {v}
                </dd>
              </div>
            ))}
          </dl>
        </Panel>
      </div>
    </>
  );
}

function Gauge({ name, words, warn, children }: { name: string; words: string; warn: boolean; children: ReactNode }) {
  return (
    <div className="flex flex-col px-4 text-center">
      <h2 className="mb-4 text-muted">{name}</h2>
      <div className="mt-auto">{children}</div>
      <p className={`mt-3 truncate text-[13px] ${warn ? "text-warn" : "text-muted"}`} title={words}>
        {words}
      </p>
    </div>
  );
}
