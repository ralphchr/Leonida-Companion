import { open } from "@tauri-apps/plugin-dialog";
import { useEffect, useState } from "react";
import { api, gb, type Folder } from "../api";
import { Icon } from "../icons";
import { useLoad, useStore } from "../state";
import { Bar, Button, Checkbox, Loading, Modal, PageTitle, Panel, Toggle } from "../ui";

const drive = (path: string) => path.slice(0, 2).toUpperCase();

export function Storage() {
  const { over, run, prefs } = useStore();
  const folders = useLoad(api.folders);
  const caches = useLoad(api.caches);
  const [picked, setPicked] = useState<Set<string>>(new Set());
  const [unlocked, setUnlocked] = useState(false);
  const [move, setMove] = useState<{ folder: Folder; parent: string } | null>(null);

  useEffect(() => {
    setPicked(new Set(caches.data?.filter((c) => !c.protected && c.bytes > 0).map((c) => c.id)));
    setUnlocked(false);
  }, [caches.data]);

  const chosen = caches.data?.filter((c) => picked.has(c.id)) ?? [];
  const total = chosen.reduce((n, c) => n + c.bytes, 0);

  const choose = async (folder: Folder) => {
    const parent = await open({ directory: true, title: "Pick a folder on another drive" });
    if (typeof parent === "string") setMove({ folder, parent });
  };

  return (
    <>
      <PageTitle title="Storage" />
      <Panel title="Drives" className="mb-3">
        <div className="grid grid-cols-2 gap-x-8 gap-y-4">
          {over?.hardware.drives.map((d) => (
            <div key={d.letter}>
              <div className="mb-2 flex justify-between">
                <span className="font-semibold">{d.letter}</span>
                <span className="text-muted">
                  {Math.round(d.freeGb)} GB free of {Math.round(d.totalGb)} GB
                </span>
              </div>
              <Bar value={1 - d.freeGb / d.totalGb} label={`${d.letter} used`} />
            </div>
          ))}
        </div>
      </Panel>

      <Panel title="Runner folders" className="mb-3">
        {folders.error && <p className="text-bad">{folders.error}</p>}
        {!folders.data && !folders.error && <Loading text="Measuring folders" />}
        {folders.data?.length === 0 && <p className="text-muted">No folders to move</p>}
        <ul className="divide-y divide-line">
          {folders.data?.map((f) => (
            <li key={f.id} className="flex items-center gap-4 py-3">
              <div className="min-w-0 flex-1">
                <span className="font-semibold">{f.label}</span>
                <p className="truncate text-[13px] text-muted" title={f.path}>
                  {f.path}
                </p>
              </div>
              <span className="text-right text-muted">
                {gb(f.size.bytes)}
                <span className="block text-xs">{f.size.files.toLocaleString()} files</span>
              </span>
              {f.movable ? (
                <Button onClick={() => void choose(f)}>
                  <Icon name="move" /> Move
                </Button>
              ) : (
                <span className="w-28 text-right text-xs text-muted">Cannot be moved</span>
              )}
            </li>
          ))}
        </ul>
        {folders.data?.some((f) => !f.path.toUpperCase().startsWith("C:")) && <p className="mt-2 text-[13px] text-muted">Moving only helps for folders on C:</p>}
      </Panel>

      <Panel
        title="Shader caches"
        aside={
          <Button
            main
            disabled={!chosen.length}
            onClick={() =>
              void run("Cleaning", async () => {
                const r = await api.clean([...picked], unlocked);
                return `Freed ${gb(r.freed)}.${r.skipped ? ` ${r.skipped.toLocaleString()} ${r.skipped === 1 ? "file" : "files"} in use` : ""}`;
              })
            }
          >
            Clean {gb(total)}
          </Button>
        }
      >
        <p className="mb-2 text-muted">Safe to clear. The next start takes a bit longer</p>
        {!caches.data && <Loading text="Measuring caches" />}
        <ul className="divide-y divide-line">
          {caches.data?.map((c) => {
            const locked = c.protected && !unlocked;
            return (
              <li key={c.id} className="flex items-center gap-4 py-3">
                <Checkbox
                  label={`Clean ${c.label}`}
                  on={picked.has(c.id)}
                  disabled={locked}
                  onChange={(v) => {
                    const next = new Set(picked);
                    if (v) next.add(c.id);
                    else next.delete(c.id);
                    setPicked(next);
                  }}
                />
                <div className="min-w-0 flex-1">
                  {c.label}
                  {c.protected && (
                    <span className="ml-2 inline-flex items-center gap-1 text-xs text-muted">
                      <Icon name="lock" size={12} /> Protected
                    </span>
                  )}
                  <p className="truncate text-xs text-muted" title={c.path}>
                    {c.protected ? "Takes long to rebuild" : c.path}
                  </p>
                </div>
                <span className="text-muted tabular-nums">{gb(c.bytes)}</span>
              </li>
            );
          })}
        </ul>
        {prefs.advanced && caches.data?.some((c) => c.protected) && (
          <div className="mt-3 flex items-center gap-3 text-[13px] text-muted">
            <Toggle
              label="Unlock the GTA VI cache"
              on={unlocked}
              onChange={(v) => {
                setUnlocked(v);
                if (!v) setPicked(new Set([...picked].filter((id) => !caches.data?.find((c) => c.id === id)?.protected)));
              }}
            />
            Unlock the GTA VI cache
          </div>
        )}
      </Panel>

      <Modal open={!!move} onClose={() => setMove(null)} title={`Move ${move?.folder.label.toLowerCase()}?`}>
        {move && (
          <>
            <p className="text-muted">
              {gb(move.folder.size.bytes)} will move to <span className="text-text">{move.parent}</span>.
              {drive(move.folder.path) === drive(move.parent) && " Same drive, so it frees no space."}
            </p>
            <ol className="mt-3 grid list-decimal gap-1 pl-5 text-muted">
              {move.folder.id === "data" && <li>Saves are backed up</li>}
              <li>Files are copied and checked</li>
              <li>The runner uses the new folder</li>
              <li>The old copy is removed</li>
            </ol>
            <div className="mt-5 flex justify-end gap-2">
              <Button onClick={() => setMove(null)}>Cancel</Button>
              <Button
                main
                onClick={() => {
                  const { folder, parent } = move;
                  setMove(null);
                  void run("Moving files", async () => {
                    const r = await api.relocate(folder.id, parent);
                    const freed = drive(folder.path) !== drive(r.to) ? ` That space is free on ${drive(folder.path)} now.` : "";
                    return r.leftover ?? `Moved ${gb(r.size.bytes)}.${freed}`;
                  });
                }}
              >
                Move it
              </Button>
            </div>
          </>
        )}
      </Modal>
    </>
  );
}
