import { listen } from "@tauri-apps/api/event";
import { motion } from "framer-motion";
import { Check, Clock, Cpu, FolderSearch, Gamepad2, Minus, SlidersHorizontal, Sparkles, Stethoscope } from "lucide-react";
import { useEffect, useState } from "react";
import { api, duration, gb, mbToGb } from "./api";
import { useStore, type Tab } from "./state";
import { Button, spring } from "./ui";

type Row = { state: "waiting" | "busy" | "done" | "missing"; text: string };
const plural = (n: number, one: string) => `${n} ${n === 1 ? one : `${one}s`}`;
const folder = (file: string) => file.slice(0, file.lastIndexOf("\\"));

/** Each step returns what it found, or throws a sentence that says why it found nothing. */
const STEPS: [string, typeof Cpu, () => Promise<string>][] = [
  [
    "Your PC",
    Cpu,
    async () => {
      const { hardware: h } = await api.overview(false);
      return `${h.gpu?.name ?? "No graphics card found"}, ${mbToGb(h.ramMb)} GB memory`;
    },
  ],
  [
    "Game and runner",
    FolderSearch,
    async () => {
      await api.search();
      const { current: r } = await api.overview(false);
      if (!r) throw "No runner on this PC";
      return r.exe ? `${r.name} in ${folder(r.exe)}` : r.name;
    },
  ],
  [
    "Current settings",
    SlidersHorizontal,
    async () => {
      const n = Object.keys((await api.settings()).values).length;
      if (!n) throw "This runner has none that can be changed from outside";
      return `${n} settings you can change`;
    },
  ],
  [
    "Shaders",
    Sparkles,
    async () => {
      const all = await api.caches();
      const sum = (own: boolean) => gb(all.filter((c) => c.protected === own).reduce((n, c) => n + c.bytes, 0));
      return `${sum(true)} for GTA VI, ${sum(false)} for everything else`;
    },
  ],
  [
    "Saves and controls",
    Gamepad2,
    async () => {
      const [folders, keys] = await Promise.all([api.folders(), api.bindings()]);
      const saves = folders.find((f) => f.id === "data");
      const found = [saves && `${gb(saves.size.bytes)} of saves`, keys && `${keys.keys.length} controls`].filter(Boolean);
      if (!found.length) throw "None yet. Start the game once to create them";
      return found.join(", ");
    },
  ],
  [
    "Crashes and lag",
    Stethoscope,
    async () => {
      const d = await api.diagnose();
      const open = d.findings.filter((f) => f.level === "bad" || f.level === "warn").length;
      return `${plural(d.crashes.length, "crash report")}, ${open ? `${plural(open, "thing")} to look at` : "nothing to fix"}`;
    },
  ],
  [
    "Playtime",
    Clock,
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
      <main className="grid flex-1 place-content-center justify-items-center gap-3 text-center">
        <motion.button
          type="button"
          onClick={() => void start()}
          initial={{ scale: 0.92, opacity: 0 }}
          animate={{ scale: 1, opacity: 1 }}
          whileHover={{ scale: 1.04 }}
          whileTap={{ scale: 0.96 }}
          transition={spring}
          className="btn-main sunset mb-5 grid size-44 place-content-center justify-items-center gap-2 rounded-full"
        >
          <FolderSearch size={38} />
          <span className="font-display text-xl font-semibold">Scan my PC</span>
        </motion.button>
        <h1 className="text-2xl">One scan finds everything</h1>
        <p className="max-w-[52ch] text-muted">
          Your game, runner, settings, shaders, saves, crashes and playtime. It usually takes less than a minute, and your game files are only read.
        </p>
      </main>
    );

  const lost = rows[1]?.state === "missing";
  return (
    <main className="grid flex-1 place-content-center gap-8 md:grid-cols-[220px_minmax(0,520px)]">
      <div className="flex flex-col items-center justify-center gap-4 text-center">
        <div className="relative grid size-40 place-content-center">
          <span className="absolute inset-0 rounded-full border-8 border-white/8" />
          {finished ? (
            <motion.span initial={{ opacity: 0 }} animate={{ opacity: 1 }} className={`absolute inset-0 rounded-full border-8 ${lost ? "border-coral" : "border-magenta"}`} />
          ) : (
            <motion.span className="absolute inset-0 rounded-full border-8 border-transparent border-t-magenta border-r-violet" animate={{ rotate: 360 }} transition={{ repeat: Infinity, duration: 1.4, ease: "linear" }} />
          )}
          <span className="font-display text-xl font-semibold tabular-nums">{folders ? folders.toLocaleString() : finished ? "Done" : "Starting"}</span>
          {folders > 0 && <span className="text-xs text-muted">{folders === 1 ? "folder" : "folders"} checked</span>}
        </div>
        <div role="status">
          <h1 className="text-xl">{!finished ? "Sit back and relax" : lost ? "No runner found" : "All set"}</h1>
          <p className="text-[13px] text-muted">{!finished ? "Looking through your drives" : lost ? "Open the app to add yours by hand." : "Everything is loaded."}</p>
        </div>
      </div>
      <section className="glass p-5">
        <ul className="grid gap-1">
          {STEPS.map(([name, Icon], i) => {
            const r = rows[i] ?? { state: "waiting", text: "" };
            return (
              <li key={name} className={`flex min-h-12 items-center gap-3.5 transition-opacity duration-300 ${r.state === "waiting" ? "opacity-40" : ""}`}>
                <Icon size={18} className={r.state === "busy" ? "text-peach" : "text-lilac"} />
                <span className="min-w-0 flex-1">
                  <b className="block font-semibold">{name}</b>
                  <span className="block truncate text-[13px] text-muted" title={r.text}>
                    {r.text || (r.state === "busy" ? "Looking" : finished ? "Skipped" : "Waiting")}
                  </span>
                </span>
                {r.state === "done" && (
                  <motion.span initial={{ scale: 0 }} animate={{ scale: 1 }} transition={spring} className="sunset grid size-6 place-items-center rounded-full">
                    <Check size={14} strokeWidth={3} aria-label="Found" />
                  </motion.span>
                )}
                {r.state === "missing" && <Minus size={18} className="text-muted" aria-label="Not found" />}
              </li>
            );
          })}
        </ul>
        <div className={`mt-4 flex justify-end gap-2 ${finished ? "" : "invisible"}`}>
          {lost ? (
            <>
              <Button onClick={() => open("home")}>Open the app anyway</Button>
              <Button main onClick={() => void start()}>
                Scan again
              </Button>
            </>
          ) : (
            <>
              <Button onClick={() => open("home")}>See how my PC is doing</Button>
              <Button main onClick={() => open("settings")}>
                Change my settings
              </Button>
            </>
          )}
        </div>
      </section>
    </main>
  );
}
