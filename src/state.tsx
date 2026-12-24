import { listen } from "@tauri-apps/api/event";
import { createContext, useCallback, useContext, useEffect, useMemo, useState, type ReactNode } from "react";
import { api, type Overview, type Prefs, type Setting } from "./api";

export type Tab = "home" | "settings" | "optimize" | "doctor" | "storage" | "controls" | "playtime";
type Toast = { id: number; text: string; bad?: boolean };
type Blocked = { text: string; retry: () => void };

type Store = {
  /** False until a scan has filled the app, null while that is still being read. */
  scanned: boolean | null;
  setScanned: (v: boolean) => void;
  tab: Tab;
  go: (t: Tab) => void;
  over: Overview | null;
  refresh: (deep?: boolean) => Promise<void>;
  prefs: Prefs;
  setPrefs: (p: Prefs) => void;
  settings: Setting[];
  say: (text: string, bad?: boolean) => void;
  toasts: Toast[];
  /** Runs one action at a time, shows its result, and offers to close the launcher when that is in the way. */
  run: (name: string, job: () => Promise<string | void>) => Promise<boolean>;
  busy: string | null;
  progress: number | null;
  blocked: Blocked | null;
  unblock: () => void;
  /** Goes up after every change, so open pages reload. */
  version: number;
};

const Ctx = createContext<Store | null>(null);
export const useStore = () => {
  const s = useContext(Ctx);
  if (!s) throw new Error("Store is missing");
  return s;
};

let nextToast = 1;

export function Provider({ children }: { children: ReactNode }) {
  const [tab, go] = useState<Tab>("home");
  const [scanned, setScanned] = useState<boolean | null>(null);
  const [over, setOver] = useState<Overview | null>(null);
  const [prefs, savePrefs] = useState<Prefs>({ locks: [], advanced: false });
  const [settings, setSettings] = useState<Setting[]>([]);
  const [toasts, setToasts] = useState<Toast[]>([]);
  const [busy, setBusy] = useState<string | null>(null);
  const [progress, setProgress] = useState<number | null>(null);
  const [blocked, setBlocked] = useState<Blocked | null>(null);
  const [version, setVersion] = useState(0);

  const say = useCallback((text: string, bad?: boolean) => {
    const id = nextToast++;
    setToasts((t) => [...t.slice(-2), { id, text, bad }]);
    setTimeout(() => setToasts((t) => t.filter((x) => x.id !== id)), bad ? 9000 : 5000);
  }, []);

  const refresh = useCallback(
    async (deep = false) => {
      try {
        setOver(await api.overview(deep));
      } catch (e) {
        say(String(e), true);
      }
    },
    [say],
  );

  const run = useCallback(
    async (name: string, job: () => Promise<string | void>): Promise<boolean> => {
      setBusy(name);
      setProgress(null);
      try {
        const done = await job();
        if (done) say(done);
        setVersion((v) => v + 1);
        void refresh();
        return true;
      } catch (e) {
        const text = String(e);
        if (text.startsWith("RUNNING:")) setBlocked({ text: text.slice(8), retry: () => void run(name, job) });
        else say(text, true);
        return false;
      } finally {
        setBusy(null);
        setProgress(null);
      }
    },
    [refresh, say],
  );

  useEffect(() => {
    void api.catalog().then(setSettings);
    void api.prefs().then((p) => {
      savePrefs(p);
      setScanned(!!p.found);
    });
    const stop = listen<{ done: number; total: number }>("progress", (e) => setProgress(e.payload.done / Math.max(e.payload.total, 1)));
    return () => void stop.then((f) => f());
  }, []);

  useEffect(() => {
    if (!scanned) return;
    void refresh();
    // Only checks while the window is in use, so it stays out of the game's way.
    const timer = setInterval(() => document.hasFocus() && void refresh(), 8000);
    return () => clearInterval(timer);
  }, [refresh, scanned]);

  const setPrefs = useCallback(
    (p: Prefs) => {
      savePrefs(p);
      api.setPrefs(p).catch((e) => say(String(e), true));
    },
    [say],
  );

  const store = useMemo<Store>(
    () => ({ scanned, setScanned, tab, go, over, refresh, prefs, setPrefs, settings, say, toasts, run, busy, progress, blocked, unblock: () => setBlocked(null), version }),
    [scanned, tab, over, refresh, prefs, setPrefs, settings, say, toasts, run, busy, progress, blocked, version],
  );
  return <Ctx value={store}>{children}</Ctx>;
}

/** Loads something when the page opens and again after every change. */
export function useLoad<T>(load: () => Promise<T>, extra = ""): { data: T | undefined; error: string | null; reload: () => void } {
  const { version, over } = useStore();
  const [data, setData] = useState<T | undefined>();
  const [error, setError] = useState<string | null>(null);
  const [n, setN] = useState(0);
  const runner = over?.current?.key;
  useEffect(() => {
    let live = true;
    load().then(
      (d) => live && (setData(d), setError(null)),
      (e) => live && setError(String(e)),
    );
    return () => {
      live = false;
    };
    // `load` is a new function on every render, so the listed values decide when to reload.
  }, [version, runner, n, extra]);
  return { data, error, reload: () => setN((x) => x + 1) };
}
