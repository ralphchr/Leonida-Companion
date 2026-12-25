import { listen } from "@tauri-apps/api/event";
import { motion } from "framer-motion";
import { useEffect, useState } from "react";
import { api, duration, gb, mbToGb } from "./api";
import { Icon, type IconName } from "./icons";
import { useStore, type Tab } from "./state";
import { Button, ease, Ring } from "./ui";

type Row = { state: "waiting" | "busy" | "done" | "missing"; text: string };
const plural = (n: number, one: string) => `${n} ${n === 1 ? one : `${one}s`}`;
const folder = (file: string) => file.slice(0, file.lastIndexOf("\\"));

/** Each step returns what it found, or throws a sentence that says why it found nothing. */
const STEPS: [string, IconName, () => Promise<string>][] = [
  [
    "Your PC",
    "pc",
    async () => {
      const { hardware: h } = await api.overview(false);
      return `${h.gpu?.name ?? "No graphics card found"}, ${mbToGb(h.ramMb)} GB memory`;
    },
  ],
  [
    "Game and runner",
    "folder",
    async () => {
      await api.search();
      const { current: r } = await api.overview(false);
      if (!r) throw "No runner on this PC";
      return r.exe ? `${r.name} in ${folder(r.exe)}` : r.name;
    },
  ],
  [
    "Current settings",
    "settings",
    async () => {
      const n = Object.keys((await api.settings()).values).length;
      if (!n) throw "None for this runner";
      return `${n} settings you can change`;
    },
  ],
  [
    "Shaders",
    "shaders",
    async () => {
      const all = await api.caches();
      const sum = (own: boolean) => gb(all.filter((c) => c.protected === own).reduce((n, c) => n + c.bytes, 0));
      return `${sum(true)} for GTA VI, ${sum(false)} for everything else`;
    },
  ],
  [
    "Saves and controls",
    "controls",
    async () => {
      const [folders, keys] = await Promise.all([api.folders(), api.bindings()]);
      const saves = folders.find((f) => f.id === "data");
      const found = [saves && `${gb(saves.size.bytes)} of saves`, keys && `${keys.keys.length} controls`].filter(Boolean);
      if (!found.length) throw "None yet";
      return found.join(", ");
    },
  ],
  [
    "Crashes and lag",
    "doctor",
    async () => {
      const d = await api.diagnose();
      const open = d.findings.filter((f) => f.level === "bad" || f.level === "warn").length;
      return `${plural(d.crashes.length, "crash report")}, ${open ? `${plural(open, "thing")} to look at` : "nothing to fix"}`;
    },
  ],
  [
    "Playtime",
    "clock",
    async () => {
      const { summary: s } = await api.playtime();
      if (!s.sessions.length) throw "No sessions yet";
      return `${duration(s.totalSeconds)} in ${plural(s.sessions.length, "session")}`;
    },
  ],
];

/** The empty first screen. One press finds everything and fills the app. */
export function Scan() {
  const { over, go, setScanned } = useStore();
  const [rows, setRows] = useState<Row[] | null>(null);
  const [finished, setFinished] = useState(false);
  const [folders, setFolders] = useState(0);

  const start = async () => {
    setFinished(false);
    setFolders(0);
    setRows(STEPS.map(() => ({ state: "waiting", text: "" })));
    const set = (i: number, r: Row) => setRows((all) => all?.map((x, n) => (n === i ? r : x)) ?? null);
    for (const [i, [, , job]] of STEPS.entries()) {
      set(i, { state: "busy", text: "" });
      try {
        set(i, { state: "done", text: await job() });
      } catch (e) {
        set(i, { state: "missing", text: String(e) });
        if (i === 1) break;
      }
    }
    setFinished(true);
  };

  useEffect(() => {
    const stop = listen<{ folders: number; dir: string }>("searching", ({ payload: p }) => {
      setFolders(p.folders);
      setRows((all) => all?.map((r, n) => (n === 1 && r.state === "busy" ? { ...r, text: p.dir } : r)) ?? null);
    });
    // Coming back from the runner menu already means "scan again".
    if (over) void start();
    return () => void stop.then((f) => f());
  }, []);

  const open = (tab: Tab) => {
    go(tab);
    setScanned(true);
  };

  if (!rows)
    return (
      <main className="grid flex-1 place-content-center justify-items-center text-center">
        <button type="button" onClick={() => void start()} className="btn btn-main !grid size-44 place-content-center justify-items-center !gap-3 !rounded-full text-lg outline-8 outline-offset-8 outline-raised">
          <Icon name="search" size={36} />
          Scan my PC
        </button>
        <h1 className="mt-14 text-[28px] leading-9">Find your GTA VI setup</h1>
        <p className="mt-1 text-base text-muted">Press scan and relax. It takes about a minute</p>
      </main>
    );

  const lost = rows[1]?.state === "missing";
  const through = rows.filter((r) => r.state === "done" || r.state === "missing").length;
  return (
    <main className="grid min-h-0 flex-1 place-content-center gap-8 overflow-y-auto md:grid-cols-[220px_minmax(0,520px)]">
      <div className="grid content-center justify-items-center gap-5 text-center">
        <Ring size={168} value={lost ? 1 : through / STEPS.length} tone={lost ? "stroke-bad" : undefined} big={folders.toLocaleString()} small={folders === 1 ? "folder checked" : "folders checked"} />
        <div role="status">
          <h1 className="text-xl">{!finished ? "Sit back and relax" : lost ? "No runner found" : "All set"}</h1>
          <p className="text-[13px] text-muted">{!finished ? "Looking through your drives" : lost ? "Open the app to add yours" : "Everything is loaded"}</p>
        </div>
      </div>
      <motion.section initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={ease} className="panel p-5">
        <ul className="grid gap-1">
          {STEPS.map(([name, icon], i) => {
            const r = rows[i] ?? { state: "waiting", text: "" };
            return (
              <li key={name} className={`flex min-h-12 items-center gap-4 transition-opacity ${r.state === "waiting" ? "opacity-50" : ""}`}>
                <Icon name={icon} size={20} className={r.state === "busy" ? "text-accent-soft" : "text-muted"} />
                <span className="min-w-0 flex-1">
                  <span className="block font-semibold">{name}</span>
                  <span className="block truncate text-[13px] text-muted" title={r.text}>
                    {r.text || (r.state === "busy" ? "Looking" : finished ? "Skipped" : "Waiting")}
                  </span>
                </span>
                {r.state === "done" && <Icon name="check" size={16} label="Found" className="text-good" />}
                {r.state === "missing" && <Icon name="dash" size={16} label="Not found" className="text-faint" />}
              </li>
            );
          })}
        </ul>
        <div className={`mt-4 flex justify-end gap-2 ${finished ? "" : "invisible"}`}>
          <Button onClick={() => open("home")}>{lost ? "Open the app anyway" : "Go to Home"}</Button>
          <Button main onClick={() => (lost ? void start() : open("settings"))}>
            {lost ? "Scan again" : "Change my settings"}
          </Button>
        </div>
      </motion.section>
    </main>
  );
}
