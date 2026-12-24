import { getCurrentWindow } from "@tauri-apps/api/window";
import { AnimatePresence, motion } from "framer-motion";
import { useState, type ReactNode } from "react";
import { api } from "./api";
import { Backups } from "./Backups";
import { Icon, type IconName } from "./icons";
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
import { Bar, Button, ease, Modal, Toggle } from "./ui";

const TABS: [Tab, string, IconName, () => ReactNode][] = [
  ["home", "Home", "home", Home],
  ["settings", "Settings", "settings", Settings],
  ["optimize", "Optimize", "speed", Optimize],
  ["doctor", "Crash & lag", "doctor", Doctor],
  ["storage", "Storage", "drive", Storage],
  ["controls", "Controls", "controls", Controls],
  ["playtime", "Playtime", "clock", Playtime],
];

export default function App() {
  const s = useStore();
  const [drawer, setDrawer] = useState(false);
  const Page = TABS.find((t) => t[0] === s.tab)?.[3] ?? Home;
  return (
    <div className="flex h-full flex-col">
      <TopBar openBackups={() => setDrawer(true)} />
      {s.scanned === false && <Scan />}
      {s.scanned && (
        <div className="flex min-h-0 flex-1">
          <nav aria-label="Main" className="flex w-56 shrink-0 flex-col gap-0.5 border-r border-line bg-side px-3 py-4">
            {TABS.map(([id, name, icon]) => (
              <button
                key={id}
                type="button"
                aria-current={s.tab === id ? "page" : undefined}
                onClick={() => s.go(id)}
                className={`relative flex min-h-9 items-center gap-3 rounded-lg px-3 text-left transition-colors ${s.tab === id ? "font-medium text-text" : "text-muted hover:bg-card hover:text-text"}`}
              >
                {s.tab === id && (
                  <motion.span layoutId="nav" transition={ease} className="absolute inset-0 rounded-lg bg-raised">
                    <i className="absolute inset-y-2.5 left-0 w-0.5 rounded-full bg-accent" />
                  </motion.span>
                )}
                <Icon name={icon} className="relative" />
                <span className="relative">{name}</span>
              </button>
            ))}
            <div className="mt-auto flex min-h-9 items-center justify-between gap-2 pr-1 pl-3 text-muted">
              Advanced
              <Toggle label="Show advanced options" on={s.prefs.advanced} onChange={(advanced) => s.setPrefs({ ...s.prefs, advanced })} />
            </div>
          </nav>
          <main className="min-w-0 flex-1 overflow-x-hidden overflow-y-auto p-6 pr-3 [scrollbar-gutter:stable]">
            <motion.div key={s.tab} className="max-w-[1200px]" initial={{ opacity: 0, y: 8 }} animate={{ opacity: 1, y: 0 }} transition={ease}>
              <Page />
            </motion.div>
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
  const control = "grid h-full w-[46px] place-items-center text-muted hover:text-text";
  return (
    <header data-tauri-drag-region className="relative z-20 flex h-12 shrink-0 items-center gap-3 border-b border-line bg-side pl-5">
      <Mark />
      <span className="pointer-events-none font-display text-base">Leonida Companion</span>
      <div className="mx-auto">{scanned && <RunnerSwitcher />}</div>
      {scanned && (
        <Button small onClick={openBackups}>
          <Icon name="history" size={14} /> Backups
        </Button>
      )}
      <div className="flex h-full">
        <button type="button" aria-label="Minimize" className={`${control} hover:bg-raised`} onClick={() => void win.minimize()}>
          <Icon name="minimize" size={10} />
        </button>
        <button type="button" aria-label="Maximize" className={`${control} hover:bg-raised`} onClick={() => void win.toggleMaximize()}>
          <Icon name="maximize" size={10} />
        </button>
        <button type="button" aria-label="Close" className={`${control} hover:bg-[#c42b1c]`} onClick={() => void win.close()}>
          <Icon name="close" size={10} />
        </button>
      </div>
    </header>
  );
}

/** A setting sun whose rays are the ticks of a dial. The pink one is the needle. */
function Mark() {
  return (
    <svg viewBox="0 0 24 24" className="pointer-events-none size-6" aria-hidden>
      <path d="M6 18a6 6 0 0 1 12 0z" className="fill-text" />
      <path d="M1.5 18h2M4.6 10.6 6 12M12 7.5v2M20.5 18h2" className="stroke-text" strokeWidth="2" strokeLinecap="round" />
      <path d="m16.6 12.4 3.6-3.6" className="stroke-accent" strokeWidth="2.4" strokeLinecap="round" />
    </svg>
  );
}

/** Shown when an open launcher would overwrite the change. */
function CloseFirst() {
  const { blocked, unblock, run, over } = useStore();
  const playing = over?.running.some((p) => !p.name.toLowerCase().includes("launcher"));
  return (
    <Modal open={!!blocked} onClose={unblock} title="Close the launcher first">
      <p className="text-muted">{blocked?.text}</p>
      {playing && <p className="mt-3 rounded-lg border border-warn/40 px-3 py-2 text-warn">The game is open. Save your progress first</p>}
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
          Close it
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
        <motion.div role="status" initial={{ y: 12, opacity: 0, x: "-50%" }} animate={{ y: 0, opacity: 1, x: "-50%", transition: { ...ease, delay: 0.3 } }} exit={{ opacity: 0, x: "-50%" }} transition={ease} className="float fixed bottom-6 left-1/2 z-40 w-80 p-4">
          <div className="mb-3 flex justify-between font-medium">
            {busy}
            {progress !== null && <span className="text-muted tabular-nums">{Math.round(progress * 100)}%</span>}
          </div>
          {progress === null ? (
            <div className="meter overflow-hidden">
              <motion.div className="h-full w-1/3 bg-text" animate={{ x: ["-100%", "300%"] }} transition={{ repeat: Infinity, duration: 1.3, ease: "easeInOut" }} />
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
          <motion.div key={t.id} layout initial={{ y: 12, opacity: 0 }} animate={{ y: 0, opacity: 1 }} exit={{ opacity: 0 }} transition={ease} className={`float px-4 py-3 ${t.bad ? "!border-bad/60" : ""}`}>
            {t.text}
          </motion.div>
        ))}
      </AnimatePresence>
    </div>
  );
}
