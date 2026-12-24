import { Camera, Eraser, Sparkles, Wrench } from "lucide-react";
import type { ReactNode } from "react";
import { api, mbToGb } from "../api";
import { useStore } from "../state";
import { Glass, Loading, PageTitle, Ring } from "../ui";

export function Home() {
  const { over, go, run } = useStore();
  if (!over) return <Loading />;
  const { hardware: h, current, running, telemetry: t, budgetMb } = over;
  const used = t?.medianBudgetMb ? t.peakUsedMb / t.medianBudgetMb : 0;
  const c = h.drives.find((d) => d.letter === "C:");
  const gameDrive = h.drives.find((d) => (over.gameExe ?? current?.exe ?? "").toUpperCase().startsWith(d.letter));
  const ram = 1 - h.ramFreeMb / h.ramMb;
  const playing = running.some((p) => !p.name.toLowerCase().includes("launcher"));

  const fixCamera = () =>
    void run("Fixing the camera", async () => {
      await api.setBinding("VehicleAutoCenter", "off");
      return "Done. The camera now stays where you point it while driving.";
    });

  const actions = [
    [Wrench, "Fix my crash", "Reads your logs and tells you what went wrong.", () => go("doctor")],
    [Sparkles, "Optimize for my PC", "Picks the right settings for your exact hardware.", () => go("optimize")],
    [Eraser, "Free up C: drive", "Clears old shader files and moves big folders.", () => go("storage")],
    [Camera, "Fix driving camera", "Stops the camera from snapping back behind the car.", fixCamera],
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
      <PageTitle title="How your PC is doing" text={current ? `Checked for ${current.name}.` : "No runner was found yet. Add yours with the menu at the top."} />
      <div className="grid grid-cols-2 gap-3 lg:grid-cols-4">
        <Gauge name="Graphics memory" words={!t ? "Play once to measure it" : used > 1 ? "Overflows while you play" : used > 0.95 ? "Nearly full while you play" : "Fits well"}>
          <Ring value={used} warn={used > 0.95} big={`${mbToGb(t?.peakUsedMb ?? budgetMb)} GB`} small={t ? `peak of ${mbToGb(t.medianBudgetMb)}` : "usable"} />
        </Gauge>
        <Gauge name="System memory" words={h.pagefileManaged ? "Page file is automatic" : `Page file: ${h.pagefileText}`}>
          <Ring value={ram} warn={ram > 0.9 || !h.pagefileManaged} big={`${mbToGb(h.ramFreeMb)} GB`} small={`free of ${mbToGb(h.ramMb)}`} />
        </Gauge>
        <Gauge name="Storage" words={!gameDrive ? "No game found yet" : gameDrive.letter === "C:" ? "The game is on C:" : `Game drive ${gameDrive.letter} has ${Math.round(gameDrive.freeGb)} GB free`}>
          {c && <Ring value={1 - c.freeGb / c.totalGb} warn={c.freeGb < 20} big={`${Math.round(c.freeGb)} GB`} small="free on C:" />}
        </Gauge>
        <Gauge name="Runner" words={running.length ? running.map((p) => p.name).join(", ") : current ? "Safe to change settings" : "Nothing found"}>
          <Ring value={current ? 1 : 0} warn={running.length > 0} big={playing ? "Playing" : running.length ? "Open" : current ? "Ready" : "None"} small={current?.name ?? "add one above"} />
        </Gauge>
      </div>
      <div className="mt-3 grid grid-cols-2 gap-3">
        {actions.map(([Icon, title, text, act]) => (
          <button key={title} type="button" onClick={act} className="glass group flex items-center gap-4 p-5 text-left transition-colors hover:!bg-[#1d1833]/80">
            <span className="btn-main sunset grid size-12 shrink-0 place-items-center rounded-2xl transition-transform duration-300 ease-spring group-hover:scale-106">
              <Icon size={22} />
            </span>
            <span>
              <b className="block text-base font-semibold">{title}</b>
              <span className="text-muted">{text}</span>
            </span>
          </button>
        ))}
      </div>
      <Glass title="What the scan found" className="mt-3">
        <dl className="grid grid-cols-[100px_1fr] gap-x-4 gap-y-2">
          {facts.map(([k, v]) => (
            <div key={k} className="contents">
              <dt className="text-muted">{k}</dt>
              <dd className="truncate select-text" title={v}>
                {v}
              </dd>
            </div>
          ))}
        </dl>
      </Glass>
    </>
  );
}

function Gauge({ name, words, children }: { name: string; words: string; children: ReactNode }) {
  return (
    <Glass className="text-center">
      <h2 className="mb-3 text-[15px]">{name}</h2>
      {children}
      <p className="mt-3 truncate text-[13px] text-muted" title={words}>
        {words}
      </p>
    </Glass>
  );
}
