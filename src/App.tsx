import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "framer-motion";
import { Clock, Gamepad2, HardDrive, History, House, Minus, SlidersHorizontal, Sparkles, Square, Stethoscope, X } from "lucide-react";
import { useState, type ReactNode } from "react";
import { api } from "./api";
import { Backups } from "./Backups";
import { RunnerSwitcher } from "./RunnerSwitcher";
import { Scan } from "./Scan";
import { useStore, type Tab } from "./state";
import { Controls } from "./tabs/Controls";
import { Doctor } from "./tabs/Doctor";
import { Home } from "./tabs/Home";
import { Optimize } from "./tabs/Optimize";
import { Playtime } from "./tabs/Playtime";
import { Settings } from "./tabs/Settings";
import { Storage } from "./tabs/Storage";
import { Bar, Button, Modal, spring, Toggle } from "./ui";

const TABS: [Tab, string, typeof House, () => ReactNode][] = [
  ["home", "Home", House, Home],
  ["settings", "Settings", SlidersHorizontal, Settings],
  ["optimize", "Optimize", Sparkles, Optimize],
  ["doctor", "Crash & lag", Stethoscope, Doctor],
  ["storage", "Storage", HardDrive, Storage],
  ["controls", "Controls", Gamepad2, Controls],
  ["playtime", "Playtime", Clock, Playtime],
];

export default function App() {
  const s = useStore();
  const [drawer, setDrawer] = useState(false);
  const Page = TABS.find((t) => t[0] === s.tab)?.[3] ?? Home;
  return (
    <div className="flex h-full flex-col gap-3 p-3">
      <div className="dusk" aria-hidden />
      <TopBar openBackups={() => setDrawer(true)} />
      {s.scanned === false && <Scan />}
      {s.scanned && (
      <div className="flex min-h-0 flex-1 gap-3">
        <nav aria-label="Main" className="glass flex w-52 shrink-0 flex-col gap-1 p-3">
          {TABS.map(([id, name, Icon]) => (
            <button
              key={id}
              type="button"
              aria-current={s.tab === id ? "page" : undefined}
              onClick={() => s.go(id)}
              className={`relative flex min-h-11 items-center gap-3 rounded-xl px-3.5 text-left font-semibold transition-colors ${s.tab === id ? "text-text" : "text-muted hover:bg-white/5 hover:text-text"}`}
            >
              {s.tab === id && <motion.span layoutId="nav" transition={spring} className="btn-main sunset absolute inset-0 rounded-xl" />}
              <Icon size={18} className="relative" />
              <span className="relative">{name}</span>
            </button>
          ))}
          <div className="mt-auto flex items-center justify-between gap-2 px-2 py-1 text-[13px] text-muted">
            Advanced
            <Toggle label="Show advanced options" on={s.prefs.advanced} onChange={(advanced) => s.setPrefs({ ...s.prefs, advanced })} />
          </div>
        </nav>
        <main className="min-w-0 flex-1 overflow-x-hidden overflow-y-auto pr-1 [scrollbar-gutter:stable] pb-6">
          <AnimatePresence mode="wait" initial={false}>
            <motion.div key={s.tab} initial={{ opacity: 0, y: 10 }} animate={{ opacity: 1, y: 0 }} exit={{ opacity: 0 }} transition={{ duration: 0.2, ease: [0.22, 1, 0.36, 1] }}>
              <Page />
            </motion.div>
          </AnimatePresence>
        </main>
      </div>
      )}
      <Backups open={drawer} onClose={() => setDrawer(false)} />
      <CloseFirst />
      <Working />
      <Toasts />
    </div>
  );
}

function TopBar({ openBackups }: { openBackups: () => void }) {
  const win = getCurrentWindow();
  const { scanned } = useStore();
  const control = "grid size-9 place-items-center rounded-full text-muted hover:bg-white/10 hover:text-text";
  return (
    <header data-tauri-drag-region className="glass relative z-20 flex h-14 shrink-0 items-center gap-3 pr-2 pl-4">
      <svg viewBox="0 0 64 64" className="pointer-events-none size-7" aria-hidden>
        <defs>
          <linearGradient id="mark" x1="0" y1="0" x2="0.7" y2="1">
            <stop stopColor="#7C5CFF" />
            <stop offset="0.55" stopColor="#EC4899" />
            <stop offset="1" stopColor="#FF8E63" />
          </linearGradient>
        </defs>
        <path d="M14 50a25 25 0 1 1 36 0" fill="none" stroke="url(#mark)" strokeWidth="7" strokeLinecap="round" />
        <path d="M19 38a13 13 0 0 1 26 0z" fill="url(#mark)" />
        <path d="M20 45h24M25 52h14" stroke="#FFC27A" strokeWidth="3.4" strokeLinecap="round" />
      </svg>
      <strong className="pointer-events-none font-display text-[15px]">Leonida Companion</strong>
      <div className="mx-auto">
        {scanned && <RunnerSwitcher />}
      </div>
      {scanned && (
        <Button small onClick={openBackups}>
          <History size={15} /> Backups
        </Button>
      )}
      <div className="flex">
        <button type="button" aria-label="Minimize" className={control} onClick={() => void win.minimize()}>
          <Minus size={16} />
        </button>
        <button type="button" aria-label="Maximize" className={control} onClick={() => void win.toggleMaximize()}>
          <Square size={13} />
        </button>
        <button type="button" aria-label="Close" className={control} onClick={() => void win.close()}>
          <X size={17} />
        </button>
      </div>
    </header>
  );
}

/** Shown when an open launcher would overwrite the change. */
function CloseFirst() {
  const { blocked, unblock, run, over } = useStore();
  const playing = over?.running.some((p) => !p.name.toLowerCase().includes("launcher"));
  return (
    <Modal open={!!blocked} onClose={unblock} title="Close the launcher first">
      <p className="text-muted">{blocked?.text}</p>
      {playing && <p className="mt-3 rounded-xl bg-coral/15 px-3.5 py-2.5 text-peach">The game itself is open. Save your progress in the game before you continue.</p>}
      <div className="mt-5 flex justify-end gap-2">
        <Button onClick={unblock}>Not now</Button>
        <Button
          main
          onClick={() => {
            const retry = blocked?.retry;
            unblock();
            void run("Closing the launcher", api.closeRunner).then((ok) => ok && retry?.());
          }}
        >
          Close it and continue
        </Button>
      </div>
    </Modal>
  );
}

function Working() {
  const { busy, progress } = useStore();
  return (
    <AnimatePresence>
      {busy && (
        <motion.div role="status" initial={{ y: 40, opacity: 0, x: "-50%" }} animate={{ y: 0, opacity: 1, x: "-50%", transition: { ...spring, delay: 0.3 } }} exit={{ y: 40, opacity: 0, x: "-50%" }} transition={spring} className="glass solid fixed bottom-6 left-1/2 z-40 w-80 p-4">
          <div className="mb-2 flex justify-between font-semibold">
            {busy}
            {progress !== null && <span className="text-muted tabular-nums">{Math.round(progress * 100)}%</span>}
          </div>
          {progress === null ? (
            <div className="h-2 overflow-hidden rounded-full bg-white/8">
              <motion.div className="sunset h-full w-1/3 rounded-full" animate={{ x: ["-100%", "300%"] }} transition={{ repeat: Infinity, duration: 1.3, ease: "easeInOut" }} />
            </div>
          ) : (
            <Bar value={progress} label={busy} />
          )}
        </motion.div>
      )}
    </AnimatePresence>
  );
}

function Toasts() {
  const { toasts } = useStore();
  return (
    <div className="pointer-events-none fixed right-6 bottom-6 z-50 flex w-84 flex-col gap-2" aria-live="polite">
      <AnimatePresence>
        {toasts.map((t) => (
          <motion.div key={t.id} layout initial={{ x: 60, opacity: 0 }} animate={{ x: 0, opacity: 1 }} exit={{ opacity: 0 }} transition={spring} className={`glass solid px-4 py-3 ${t.bad ? "!border-coral/50" : ""}`}>
            {t.text}
          </motion.div>
        ))}
      </AnimatePresence>
    </div>
  );
}
