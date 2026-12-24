import { useState } from "react";
import { api, when, type Diagnosis, type Finding, type Fix } from "../api";
import { Icon } from "../icons";
import { useLoad, useStore } from "../state";
import { Bar, Button, Expand, LevelIcon, Loading, PageTitle, Panel, Tip } from "../ui";

export function Doctor() {
  const { over, prefs, run } = useStore();
  const { data, error, reload } = useLoad(api.diagnose);

  if (!over?.current) return <PageTitle title="Crash and lag" text="No runner yet. Add yours in the menu at the top" />;
  if (error) return <PageTitle title="Crash and lag" text={error} />;
  if (!data) return <Loading text="Reading your logs" />;

  const apply = (fix: Fix) =>
    void run("Fixing", async () => {
      if (fix.kind === "settings") {
        const done = await api.apply(`Fix: ${fix.label}`, fix.changes);
        return done ? "Fixed" : "Everything was already set";
      }
      if (fix.kind === "env") {
        await api.setEnv(fix.names.map((n) => [n, null]));
        return "Removed. Restart the launcher";
      }
      await api.fixPagefile();
      return "Restart Windows to finish";
    });

  return (
    <>
      <PageTitle title="Crash and lag" text={data.hasLogs ? undefined : "No logs from this runner, so only your PC was checked"}>
        <Button onClick={reload}>Check again</Button>
      </PageTitle>
      <div className="grid gap-3">
        {data.findings.map((f, i) => (
          <Card key={f.id} f={f} apply={apply} raw={prefs.advanced} main={i === 0} />
        ))}
        {data.hasLogs && <Meter b={data.bottleneck} apply={apply} />}
        {data.crashes.length > 0 && <Crashes list={data.crashes} />}
        {(prefs.advanced || data.env.some((e) => e.risk)) && data.env.length > 0 && (
          <Panel title="Windows variables">
            <ul className="divide-y divide-line">
              {data.env.map((e) => (
                <li key={e.name} className="flex items-center gap-4 py-3">
                  <div className="min-w-0 flex-1">
                    <span className="mono">
                      {e.name}={e.value}
                    </span>
                    <p className="text-[13px] text-muted">{e.risk ?? "No known problems"}</p>
                  </div>
                  <Button small main={!!e.risk} onClick={() => apply({ kind: "env", label: "Remove", names: [e.name] })}>
                    Remove
                  </Button>
                </li>
              ))}
            </ul>
          </Panel>
        )}
      </div>
    </>
  );
}

function Card({ f, apply, raw, main }: { f: Finding; apply: (x: Fix) => void; raw: boolean; main: boolean }) {
  const [open, setOpen] = useState(false);
  const { fix } = f;
  return (
    <Panel>
      <div className="flex items-start gap-4">
        <span className="mt-0.5">
          <LevelIcon level={f.level} />
        </span>
        <div className="min-w-0 flex-1">
          <h2 className="text-base">{f.title}</h2>
          <p className="max-w-[70ch] text-muted">{f.detail}</p>
          {f.evidence.length > 0 && (
            <button type="button" aria-expanded={open || raw} onClick={() => setOpen(!open)} className="mt-2 flex items-center gap-1 text-[13px] text-muted hover:text-text">
              Details <Icon name="down" size={10} className={`transition-transform ${open || raw ? "rotate-180" : ""}`} />
            </button>
          )}
          <Expand open={open || raw}>
            <div className="well mono mt-2 px-3 py-2 break-words text-muted">
              {f.evidence.map((e) => (
                <div key={e}>{e}</div>
              ))}
              {fix?.kind === "settings" && <div className="text-text">Changes: {fix.changes.map(([k, v]) => `${k} = ${v ?? "default"}`).join(", ")}</div>}
            </div>
          </Expand>
        </div>
        {fix && (
          <Button main={main} onClick={() => apply(fix)}>
            {fix.label}
          </Button>
        )}
      </div>
    </Panel>
  );
}

function Meter({ b, apply }: { b: Diagnosis["bottleneck"]; apply: (x: Fix) => void }) {
  const rows = [
    ["Processor", b.cpu, "Preparing what to draw"],
    ["Graphics card", b.gpu, "Waiting for the card to finish"],
    ["Building shaders", b.shaders, "Shaders seen for the first time"],
    ["Graphics memory", b.memory, "Making room for textures"],
  ] as const;
  const { fix } = b;
  return (
    <Panel title="What slows you down" aside={fix && <Button onClick={() => apply(fix)}>{fix.label}</Button>}>
      <div className="grid gap-8 md:grid-cols-[1fr_1.3fr]">
        <div>
          <p className="font-display text-xl font-semibold">{b.headline}</p>
          <p className="mt-1 text-muted">{b.advice}</p>
          {b.fps > 0 && (
            <p className="mt-3 text-[13px] text-muted">
              {Math.round(b.fps)} FPS on average{b.cap > 0 && `, limit ${b.cap}`}
            </p>
          )}
        </div>
        <div className="grid content-start gap-3">
          {rows.map(([name, v, tip]) => (
            <div key={name}>
              <div className="mb-1 flex items-center justify-between text-[13px]">
                <span className="flex items-center gap-1">
                  {name} <Tip text={tip} />
                </span>
                <span className="tabular-nums">{Math.round(v * 100)}%</span>
              </div>
              <Bar value={v} label={name} lead={v > 0 && v === Math.max(b.cpu, b.gpu, b.shaders, b.memory)} />
            </div>
          ))}
        </div>
      </div>
    </Panel>
  );
}

function Crashes({ list }: { list: Diagnosis["crashes"] }) {
  const [open, setOpen] = useState<number | null>(null);
  return (
    <Panel title={`Crash history (${list.length})`}>
      <ul className="divide-y divide-line">
        {list.slice(0, 20).map((c, i) => (
          <li key={`${c.time}-${i}`} className="py-1">
            <button type="button" aria-expanded={open === i} onClick={() => setOpen(open === i ? null : i)} className="flex min-h-10 w-full items-center gap-4 text-left">
              <span className="w-36 text-muted">{when(c.time)}</span>
              <span className="mono flex-1 truncate">{c.code ? `${c.code} in ${c.module || "unknown"}` : "Report without a code"}</span>
              <Icon name="down" size={10} className={`mr-2 text-muted transition-transform ${open === i ? "rotate-180" : ""}`} />
            </button>
            <Expand open={open === i}>
              <div className="well mono mb-2 grid grid-cols-[130px_1fr] gap-x-4 px-3 py-2 text-muted">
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
    </Panel>
  );
}
