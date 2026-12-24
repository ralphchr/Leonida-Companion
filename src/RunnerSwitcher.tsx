import { open } from "@tauri-apps/plugin-dialog";
import { AnimatePresence, motion } from "framer-motion";
import { Check, ChevronDown, FolderSearch, Plus, Trash2 } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { api } from "./api";
import { useStore } from "./state";
import { Button, Modal, spring } from "./ui";

export function RunnerSwitcher() {
  const { over, run, setScanned } = useStore();
  const [menu, setMenu] = useState(false);
  const [adding, setAdding] = useState(false);
  const box = useRef<HTMLDivElement>(null);
  useEffect(() => {
    const away = (e: Event) => {
      if (e instanceof KeyboardEvent ? e.key === "Escape" : !box.current?.contains(e.target as Node)) setMenu(false);
    };
    addEventListener("mousedown", away);
    addEventListener("keydown", away);
    return () => {
      removeEventListener("mousedown", away);
      removeEventListener("keydown", away);
    };
  }, []);
  const now = over?.current;
  const isOpen = !!over?.running.length;
  const item = "flex min-h-10 w-full min-w-0 items-center gap-2.5 rounded-xl px-3 py-1 text-left hover:bg-white/8";
  return (
    <div ref={box} className="relative">
      <button type="button" aria-expanded={menu} aria-haspopup="menu" onClick={() => setMenu(!menu)} className="btn btn-soft !min-h-9 !px-4">
        <i className={`size-2 rounded-full ${isOpen ? "bg-peach shadow-[0_0_8px_#FFC27A]" : now ? "bg-lilac" : "bg-white/30"}`} />
        {now?.name ?? (over ? "No runner found" : "Looking for runners")}
        {isOpen && <span className="text-xs font-normal text-muted">open</span>}
        <ChevronDown size={15} className={`transition-transform ${menu ? "rotate-180" : ""}`} />
      </button>
      <AnimatePresence>
        {menu && (
          <motion.div role="menu" initial={{ opacity: 0, y: -8, x: "-50%" }} animate={{ opacity: 1, y: 0, x: "-50%" }} exit={{ opacity: 0, y: -8, x: "-50%" }} transition={spring} className="glass solid absolute top-11 left-1/2 z-30 w-84 p-2">
            {over?.runners.map((r) => (
              <div key={r.key} className="flex items-center">
                <button
                  type="button"
                  role="menuitem"
                  className={item}
                  onClick={() => {
                    setMenu(false);
                    void run(`Switching to ${r.name}`, () => api.selectRunner(r.key));
                  }}
                >
                  <span className="min-w-0 flex-1">
                    <b className="font-semibold">{r.name}</b>
                    <span className="block truncate text-xs text-muted">{r.exe ?? r.data}</span>
                  </span>
                  {r.key === now?.key && <Check size={16} className="text-lilac" />}
                </button>
                {r.key.startsWith("custom:") && (
                  <button type="button" aria-label={`Remove ${r.name}`} className="grid size-9 shrink-0 place-items-center rounded-full text-muted hover:text-coral" onClick={() => void run("Removing", () => api.removeRunner(r.name))}>
                    <Trash2 size={15} />
                  </button>
                )}
              </div>
            ))}
            {!!over?.runners.length && <hr className="my-1.5 border-white/8" />}
            <button type="button" role="menuitem" className={item} onClick={() => (setMenu(false), setAdding(true))}>
              <Plus size={16} /> Add my own runner
            </button>
            <button type="button" role="menuitem" className={item} onClick={() => (setMenu(false), setScanned(false))}>
              <FolderSearch size={16} /> Scan this PC again
            </button>
          </motion.div>
        )}
      </AnimatePresence>
      <AddRunner shown={adding} onClose={() => setAdding(false)} />
    </div>
  );
}

type Part = "exe" | "config" | "logs";

function AddRunner({ shown, onClose }: { shown: boolean; onClose: () => void }) {
  const { run } = useStore();
  const [f, setF] = useState({ name: "", exe: "", config: "", logs: "" });
  const pick = async (key: Part) => {
    const kinds = key === "exe" ? { name: "Program", extensions: ["exe"] } : { name: "Settings", extensions: ["json", "ini"] };
    const p = await open(key === "logs" ? { directory: true } : { filters: [kinds] });
    if (typeof p !== "string") return;
    const stem = (p.split("\\").pop() ?? "").replace(/\.exe$/i, "");
    setF((x) => ({ ...x, [key]: p, name: x.name || (key === "exe" ? stem : "") }));
  };
  const row = (key: Part, label: string, optional?: boolean) => (
    <div className="flex items-center gap-3">
      <span className="min-w-0 flex-1">
        {label} {optional && <span className="text-xs text-muted">(optional)</span>}
        <span className="block truncate text-xs text-muted">{f[key] || "Not chosen"}</span>
      </span>
      <Button small onClick={() => void pick(key)}>
        Choose
      </Button>
    </div>
  );
  return (
    <Modal open={shown} onClose={onClose} title="Add my own runner">
      <div className="grid gap-3.5">
        {row("exe", "The runner's .exe file")}
        <label className="grid gap-1">
          Name
          <input className="field" value={f.name} maxLength={40} onChange={(e) => setF({ ...f, name: e.target.value })} />
        </label>
        {row("config", "Settings file", true)}
        {row("logs", "Log folder", true)}
        <p className="text-[13px] text-muted">You get playtime, crash reports, cache cleaning and PC checks. Settings are only changed for runners the app knows.</p>
        <div className="flex justify-end">
          <Button
            main
            disabled={!f.exe || !f.name.trim()}
            onClick={() => {
              onClose();
              void run("Adding runner", async () => {
                await api.addRunner({ name: f.name.trim(), exe: f.exe, config: f.config || null, logs: f.logs || null });
                return `${f.name.trim()} was added.`;
              });
            }}
          >
            Add runner
          </Button>
        </div>
      </div>
    </Modal>
  );
}
