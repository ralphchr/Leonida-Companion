import type { ReactNode } from "react";
import { api, mbToGb } from "../api";
import { Icon } from "../icons";
import { useStore } from "../state";
import { Loading, PageTitle, Panel, Ring } from "../ui";

export function Home() {
  const { over, go, run } = useStore();
  if (!over) return <Loading />;
  const { hardware: h, current, running, telemetry: t, budgetMb } = over;
  const used = t?.medianBudgetMb ? t.peakUsedMb / t.medianBudgetMb : 0;
  const c = h.drives.find((d) => d.letter === "C:");
  const gameDrive = h.drives.find((d) => (over.gameExe ?? current?.exe ?? "").toUpperCase().startsWith(d.letter));
  const ram = h.ramFreeMb / h.ramMb;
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
      <PageTitle title="Your PC" text={current ? (h.gpu?.name ?? "No graphics card found") : "No runner yet. Add yours in the menu at the top"} />
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Gauge name="Graphics memory" words={!t ? "Play once to measure" : used > 1 ? "Too full while you play" : used > 0.95 ? "Nearly full" : "Fits well"}>
          <Ring value={used} tone={used > 0.95 ? "stroke-warn" : undefined} big={`${mbToGb(t?.peakUsedMb ?? budgetMb)} GB`} small={t ? `of ${mbToGb(t.medianBudgetMb)} usable` : "usable"} />
        </Gauge>
        <Gauge name="System memory" words={h.pagefileManaged ? "Page file is automatic" : `Page file: ${h.pagefileText}`}>
          <Ring value={ram} tone={ram < 0.1 || !h.pagefileManaged ? "stroke-warn" : undefined} big={`${mbToGb(h.ramFreeMb)} GB`} small={`free of ${mbToGb(h.ramMb)}`} />
        </Gauge>
        <Gauge name="Storage" words={!gameDrive ? "No game found yet" : gameDrive.letter === "C:" ? "The game is on C:" : `${Math.round(gameDrive.freeGb)} GB free on ${gameDrive.letter}`}>
          {c && <Ring value={c.freeGb / c.totalGb} tone={c.freeGb < 20 ? "stroke-warn" : undefined} big={`${Math.round(c.freeGb)} GB`} small="free on C:" />}
        </Gauge>
        <Gauge name="Runner" words={running.length ? "Close it to change settings" : current ? "Safe to change settings" : "Nothing found"}>
          <Ring value={current ? 1 : 0} tone={running.length ? "stroke-warn" : "stroke-good"} big={playing ? "Playing" : running.length ? "Open" : current ? "Ready" : "None"} small={current?.name ?? "add one above"} />
        </Gauge>
      </div>
      <div className="mt-3 grid grid-cols-2 gap-3">
        {actions.map(([icon, title, text, act]) => (
          <button key={title} type="button" onClick={act} className="panel flex items-center gap-4 p-5 text-left transition-colors hover:bg-raised">
            <Icon name={icon} size={24} className="text-accent-soft" />
            <span className="min-w-0 flex-1">
              <span className="block text-base font-semibold">{title}</span>
              <span className="block text-muted">{text}</span>
            </span>
            <Icon name="right" size={12} className="text-faint" />
          </button>
        ))}
      </div>
      <Panel title="What the scan found" className="mt-3">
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
    </>
  );
}

function Gauge({ name, words, children }: { name: string; words: string; children: ReactNode }) {
  return (
    <section className="panel p-5 text-center">
      <h2 className="mb-4 text-[15px]">{name}</h2>
      {children}
      <p className="mt-4 truncate text-[13px] text-muted" title={words}>
        {words}
      </p>
    </section>
  );
}
