import { listen } from "@tauri-apps/api/event";
import { motion } from "framer-motion";
import { useEffect, useState } from "react";
import { api, duration, gb, mbToGb } from "./api";
import dusk from "./assets/dusk.svg";
import { Icon, type IconName } from "./icons";
import { useStore, type Tab } from "./state";
import { Button, Dial, ease } from "./ui";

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

  const lost = rows?.[1]?.state === "missing";
  const through = rows?.filter((r) => r.state === "done" || r.state === "missing").length ?? 0;
  return (
    <main className="relative min-h-0 flex-1 overflow-y-auto">
      <img src={dusk} alt="" className="fixed inset-x-0 top-12 bottom-0 h-[calc(100%-48px)] w-full object-cover object-bottom" />
      {!rows ? (
        <div className="relative max-w-[600px] px-12 pt-[12vh]">
          <h1 className="font-display text-[44px] leading-[48px]">Find your GTA VI setup</h1>
          <p className="mt-3 text-base leading-6 text-muted">Press scan and relax. It takes about a minute</p>
          <button type="button" onClick={() => void start()} className="btn btn-main mt-8 !min-h-12 !px-6 text-base">
            <Icon name="search" /> Scan my PC
          </button>
        </div>
      ) : (
        <motion.div initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={ease} className="relative grid min-h-full place-content-center p-6">
          <section className="float grid w-[800px] max-w-full grid-cols-[248px_minmax(0,1fr)] divide-x divide-line">
            <div className="grid content-center justify-items-center gap-6 p-6 text-center">
              <Dial value={lost ? 0 : through} max={STEPS.length} size={192} big={folders ? folders.toLocaleString() : "0"} small={folders === 1 ? "folder checked" : "folders checked"} />
              <div role="status">
                <h1 className="font-display text-xl">{!finished ? "Sit back and relax" : lost ? "No runner found" : "All set"}</h1>
                <p className="text-[13px] text-muted">{!finished ? "Looking through your drives" : lost ? "Open the app to add yours" : "Everything is loaded"}</p>
              </div>
            </div>
            <div className="p-5">
              <ul className="grid">
                {STEPS.map(([name, icon], i) => {
                  const r = rows[i] ?? { state: "waiting", text: "" };
                  return (
                    <li key={name} className={`flex min-h-13 items-center gap-4 transition-opacity ${r.state === "waiting" ? "opacity-50" : ""}`}>
                      <Icon name={icon} size={18} className={r.state === "busy" ? "text-text" : "text-faint"} />
                      <span className="min-w-0 flex-1">
                        <span className="block font-medium">{name}</span>
                        <span className="block truncate text-[13px] text-muted" title={r.text}>
                          {r.text || (r.state === "busy" ? "Looking" : finished ? "Skipped" : "Waiting")}
                        </span>
                      </span>
                      {r.state === "done" && <Icon name="check" size={14} label="Found" className="text-good" />}
                      {r.state === "missing" && <Icon name="dash" size={14} label="Not found" className="text-faint" />}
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
            </div>
          </section>
        </motion.div>
      )}
    </main>
  );
}
