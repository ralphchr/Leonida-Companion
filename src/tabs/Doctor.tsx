import { ChevronDown } from "lucide-react";
import { useState } from "react";
import { api, when, type Diagnosis, type Finding, type Fix } from "../api";
import { useLoad, useStore } from "../state";
import { Bar, Button, Expand, Glass, LevelIcon, Loading, PageTitle, Tip } from "../ui";

export function Doctor() {
  const { over, prefs, run } = useStore();
  const { data, error, reload } = useLoad(api.diagnose);

  if (!over?.current) return <PageTitle title="Crash and lag doctor" text="No runner was found yet. Add yours with the menu at the top." />;
  if (error) return <PageTitle title="Crash and lag doctor" text={error} />;
  if (!data) return <Loading text="Reading your logs" />;

  const apply = (fix: Fix) =>
    void run("Fixing", async () => {
      if (fix.kind === "settings") {
        const done = await api.apply(`Fix: ${fix.label}`, fix.changes);
        return done ? "Fixed. You can undo this in Backups." : "Everything was already set.";
      }
      if (fix.kind === "env") {
        await api.setEnv(fix.names.map((n) => [n, null]));
        return "Removed. Restart the launcher so it notices.";
      }
      await api.fixPagefile();
      return "Done. Restart Windows to finish.";
    });

  return (
    <>
      <PageTitle title="Crash and lag doctor" text={data.hasLogs ? "Based on the logs of your last sessions." : "This runner keeps no logs we can read, so only your PC was checked."}>
        <Button onClick={reload}>Check again</Button>
      </PageTitle>
      <div className="grid gap-3">
        {data.findings.map((f) => (
          <Card key={f.id} f={f} apply={apply} raw={prefs.advanced} />
        ))}
        {data.hasLogs && <Meter b={data.bottleneck} apply={apply} />}
        {data.crashes.length > 0 && <Crashes list={data.crashes} />}
        {(prefs.advanced || data.env.some((e) => e.risk)) && data.env.length > 0 && (
          <Glass title="Runner variables in Windows">
            <p className="mb-2 text-muted">These change how a runner works, no matter what its settings say.</p>
            <ul className="divide-y divide-white/6">
              {data.env.map((e) => (
                <li key={e.name} className="flex items-center gap-4 py-2.5">
                  <div className="min-w-0 flex-1">
                    <span className="mono">
                      {e.name}={e.value}
                    </span>
                    <p className="text-[13px] text-muted">{e.risk ?? "No known problems with this one."}</p>
                  </div>
                  <Button small main={!!e.risk} onClick={() => apply({ kind: "env", label: "Remove", names: [e.name] })}>
                    Remove
                  </Button>
                </li>
              ))}
            </ul>
          </Glass>
        )}
      </div>
    </>
  );
}

function Card({ f, apply, raw }: { f: Finding; apply: (x: Fix) => void; raw: boolean }) {
  const [open, setOpen] = useState(false);
  const { fix } = f;
  return (
    <Glass>
      <div className="flex items-start gap-4">
        <span className="mt-0.5">
          <LevelIcon level={f.level} />
        </span>
        <div className="min-w-0 flex-1">
          <h2 className="text-base">{f.title}</h2>
          <p className="max-w-[70ch] text-muted">{f.detail}</p>
          {f.evidence.length > 0 && (
            <button type="button" aria-expanded={open || raw} onClick={() => setOpen(!open)} className="mt-2 flex items-center gap-1 text-[13px] text-lilac hover:text-text">
              Details <ChevronDown size={14} className={`transition-transform ${open || raw ? "rotate-180" : ""}`} />
            </button>
          )}
          <Expand open={open || raw}>
            <div className="well mono mt-2 px-3.5 py-2.5 break-words text-muted">
              {f.evidence.map((e) => (
                <div key={e}>{e}</div>
              ))}
              {fix?.kind === "settings" && <div className="text-peach">Changes: {fix.changes.map(([k, v]) => `${k} = ${v ?? "default"}`).join(", ")}</div>}
            </div>
          </Expand>
        </div>
        {fix && (
          <Button main onClick={() => apply(fix)}>
            {fix.label}
          </Button>
        )}
      </div>
    </Glass>
  );
}

function Meter({ b, apply }: { b: Diagnosis["bottleneck"]; apply: (x: Fix) => void }) {
  const rows = [
    ["Processor", b.cpu, "Time spent preparing and waiting for drawing work."],
    ["Graphics card", b.gpu, "Time spent waiting for the graphics card to finish."],
    ["Building shaders", b.shaders, "Time spent on shaders seen for the first time."],
    ["Graphics memory", b.memory, "Time spent making room in graphics memory."],
  ] as const;
  const { fix } = b;
  return (
    <Glass title="What holds your FPS back" aside={fix && <Button onClick={() => apply(fix)}>{fix.label}</Button>}>
      <div className="grid gap-6 md:grid-cols-[1fr_1.3fr]">
        <div>
          <p className="font-display text-xl font-semibold">{b.headline}</p>
          <p className="mt-1 text-muted">{b.advice}</p>
          {b.fps > 0 && (
            <p className="mt-3 text-[13px] text-muted">
              {b.fps.toFixed(1)} FPS on average{b.cap > 0 && ` with a ${b.cap} FPS limit`}, before frame generation. {b.hitches} long frames in the last session.
            </p>
          )}
        </div>
        <div className="grid content-start gap-3">
          <p className="text-[13px] text-muted">Share of the delay in long frames</p>
          {rows.map(([name, v, tip]) => (
            <div key={name}>
              <div className="mb-1 flex items-center justify-between text-[13px]">
                <span className="flex items-center gap-1">
                  {name} <Tip text={tip} />
                </span>
                <span className="tabular-nums">{Math.round(v * 100)}%</span>
              </div>
              <Bar value={v} label={name} />
            </div>
          ))}
        </div>
      </div>
    </Glass>
  );
}

function Crashes({ list }: { list: Diagnosis["crashes"] }) {
  const [open, setOpen] = useState<number | null>(null);
  return (
    <Glass title={`Crash history (${list.length})`}>
      <ul className="divide-y divide-white/6">
        {list.slice(0, 20).map((c, i) => (
          <li key={`${c.time}-${i}`} className="py-1">
            <button type="button" aria-expanded={open === i} onClick={() => setOpen(open === i ? null : i)} className="flex min-h-10 w-full items-center gap-4 text-left">
              <span className="w-36 text-muted">{when(c.time)}</span>
              <span className="mono flex-1 truncate">{c.code ? `${c.code} in ${c.module || "unknown"}` : "Report without a code"}</span>
              <ChevronDown size={15} className={`text-muted transition-transform ${open === i ? "rotate-180" : ""}`} />
            </button>
            <Expand open={open === i}>
              <div className="well mono mb-2 grid grid-cols-[130px_1fr] gap-x-4 px-3.5 py-2.5 text-muted">
                {[["Error", c.detail] as [string, string], ...(c.offset ? [["Offset", c.offset] as [string, string]] : []), ...c.context].map(([k, v]) => (
                  <div key={k} className="contents">
                    <span>{k}</span>
                    <span className="break-words text-text">{v}</span>
                  </div>
                ))}
              </div>
            </Expand>
          </li>
        ))}
      </ul>
    </Glass>
  );
}
