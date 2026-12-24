import { invoke } from "@tauri-apps/api/core";

export type Json = string | number | boolean | null;
export type Change = [string, Json];

export type Runner = {
  key: string;
  spec: string;
  name: string;
  tier: number;
  family: "larp" | "env" | "process";
  exe: string | null;
  config: string | null;
  settings: string | null;
  bindings: string | null;
  cache: string | null;
  data: string | null;
  logs: string | null;
  title: string | null;
  game: string | null;
};
export type Drive = { letter: string; totalGb: number; freeGb: number };
export type Hardware = {
  cpu: string;
  cores: number;
  threads: number;
  hybrid: boolean;
  gpu: { name: string; vendor: string; vramMb: number; budgetMb: number; family: string } | null;
  ramMb: number;
  ramFreeMb: number;
  commitFreeMb: number;
  pagefileManaged: boolean;
  pagefileText: string;
  width: number;
  height: number;
  refresh: number;
  aspect: string;
  drives: Drive[];
};
export type Overview = {
  hardware: Hardware;
  budgetMb: number;
  runners: Runner[];
  current: Runner | null;
  running: { pid: number; name: string }[];
  telemetry: { peakUsedMb: number; medianUsedMb: number; medianBudgetMb: number } | null;
  gameExe: string | null;
};
export type Setting = {
  id: string;
  label: string;
  help: string;
  fps: number;
  vram: number;
  looks: number;
  place: "launch" | "picture" | "untested" | "env";
  group: string;
  choices: { value: Json; label: string }[];
};
/** `proof` is what the game wrote in its own log the last time it started. */
export type Current = { values: Record<string, Json>; proof: { time: number; seen: Record<string, "loaded" | "waiting" | "ignored"> } | null };
export type Suggestion = { id: string; before: Json; after: Json; why: string; selected: boolean; locked: boolean };
export type Plan = { values: Record<string, Json>; plan: { changes: Suggestion[]; warnings: string[]; headline: string } };
export type Goal = "stable" | "balanced" | "quality";
export type Fix =
  | { kind: "settings"; label: string; changes: Change[] }
  | { kind: "env"; label: string; names: string[] }
  | { kind: "pagefile"; label: string };
export type Finding = {
  id: string;
  level: "bad" | "warn" | "info" | "good";
  title: string;
  detail: string;
  evidence: string[];
  fix: Fix | null;
};
export type Diagnosis = {
  findings: Finding[];
  bottleneck: {
    kind: string;
    headline: string;
    advice: string;
    cpu: number;
    gpu: number;
    shaders: number;
    memory: number;
    fps: number;
    cap: number;
    frame_ms: number;
    draws: number;
    hitches: number;
    fix: Fix | null;
  };
  crashes: { time: number; code: string; module: string; offset: string; detail: string; context: [string, string][] }[];
  env: { name: string; value: string; risk: string | null }[];
  hasLogs: boolean;
};
export type Folder = { id: string; label: string; path: string; movable: boolean; size: { files: number; bytes: number } };
export type Cache = { id: string; group: string; label: string; path: string; files: number; bytes: number; protected: boolean };
export type Bindings = { file: string; keys: [string, string][] } | null;
export type Backup = { id: string; label: string; createdUtc: string; restored: boolean; entries: { kind: string; path?: string; name?: string; text?: string }[] };
export type Played = {
  startUtc: string;
  durationSeconds: number;
  loadingSeconds: number | null;
  menuSeconds: number | null;
  status: string;
};
export type Playtime = {
  summary: {
    totalSeconds: number;
    activeSeconds: number;
    loadingSeconds: number;
    menuSeconds: number;
    weekSeconds: number;
    unknownLoading: number;
    live: boolean;
    sessions: Played[];
  };
  adrenalin: { available: boolean; listed: boolean; minutes: number };
  fromLogs: boolean;
};
/** `found` is empty until the first scan. */
export type Prefs = { locks: string[]; advanced: boolean; found?: object | null };

export const api = {
  prefs: () => invoke<Prefs>("get_prefs"),
  setPrefs: (p: Prefs) => invoke<void>("set_prefs", { locks: p.locks, advanced: p.advanced }),
  catalog: () => invoke<Setting[]>("catalog"),
  search: () => invoke<{ folders: number; added: number }>("search"),
  settings: () => invoke<Current>("read_settings"),
  overview: (refresh: boolean) => invoke<Overview>("overview", { refresh }),
  selectRunner: (key: string) => invoke<void>("select_runner", { key }),
  addRunner: (custom: { name: string; exe: string; config: string | null; logs: string | null }) => invoke<void>("add_runner", { custom }),
  removeRunner: (name: string) => invoke<void>("remove_runner", { name }),
  closeRunner: () => invoke<void>("close_runner"),
  plan: (goal: Goal) => invoke<Plan>("plan", { goal }),
  apply: (label: string, changes: Change[]) => invoke<Backup | null>("apply", { label, changes }),
  diagnose: () => invoke<Diagnosis>("diagnose"),
  setEnv: (changes: [string, string | null][]) => invoke<void>("set_env", { changes }),
  fixPagefile: () => invoke<void>("fix_pagefile"),
  folders: () => invoke<Folder[]>("folders"),
  relocate: (id: string, parent: string) => invoke<{ size: { bytes: number }; to: string; leftover: string | null }>("relocate", { id, parent }),
  caches: () => invoke<Cache[]>("caches"),
  clean: (ids: string[], unlocked: boolean) => invoke<{ freed: number; removed: number; skipped: number }>("clean", { ids, unlocked }),
  bindings: () => invoke<Bindings>("bindings"),
  setBinding: (key: string, value: string) => invoke<void>("set_binding", { key, value }),
  backups: () => invoke<Backup[]>("backups"),
  restore: (id: string) => invoke<void>("restore", { id }),
  playtime: () => invoke<Playtime>("playtime_summary"),
  importHistory: (file: string) => invoke<number>("import_history", { file }),
  syncAdrenalin: () => invoke<void>("sync_adrenalin"),
};

export const same = (a: Json | undefined, b: Json) => JSON.stringify(a) === JSON.stringify(b);
export const choiceName = (s: Setting | undefined, v: Json) => s?.choices.find((c) => same(v, c.value))?.label ?? (v === null ? "Default" : String(v));
export const gb = (bytes: number) => (bytes >= 1e9 ? `${(bytes / 1e9).toFixed(1)} GB` : bytes > 0 && bytes < 1e6 ? "under 1 MB" : `${Math.round(bytes / 1e6)} MB`);
export const mbToGb = (mb: number) => (mb / 1024).toFixed(1);
export const duration = (s: number) => {
  const m = Math.round(s / 60);
  return m >= 60 ? `${Math.floor(m / 60)}h ${String(m % 60).padStart(2, "0")}m` : `${m}m`;
};
export const when = (t: string | number) =>
  new Date(typeof t === "number" ? t * 1000 : t).toLocaleString(undefined, { month: "short", day: "numeric", hour: "numeric", minute: "2-digit" });
