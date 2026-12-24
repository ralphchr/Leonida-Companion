import { RotateCcw } from "lucide-react";
import { api, when } from "./api";
import { useLoad, useStore } from "./state";
import { Button, Loading, Modal } from "./ui";

export function Backups({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { run } = useStore();
  const { data } = useLoad(api.backups, String(open));
  return (
    <Modal side open={open} onClose={onClose} title="Backups">
      <p className="mb-4 text-muted">Every change is saved here first. Undo any of them with one click.</p>
      <div className="-mr-2 grid flex-1 content-start gap-2.5 overflow-y-auto pr-2">
        {!data && <Loading text="Loading backups" />}
        {data?.length === 0 && <p className="well px-4 py-6 text-center text-muted">Nothing has been changed yet.</p>}
        {data?.map((b) => (
          <div key={b.id} className="well min-w-0 p-3.5">
            <div className="flex items-start justify-between gap-3">
              <div className="min-w-0">
                <b className="font-semibold">{b.label}</b>
                <div className="text-xs text-muted">
                  {when(b.createdUtc)}
                  {b.restored && ", undone"}
                </div>
              </div>
              {b.entries.some((e) => e.kind !== "note") && (
                <Button
                  small
                  label={`Undo ${b.label}`}
                  onClick={() => {
                    onClose();
                    void run("Undoing", async () => {
                      await api.restore(b.id);
                      return `Undone: ${b.label}`;
                    });
                  }}
                >
                  <RotateCcw size={14} /> Undo
                </Button>
              )}
            </div>
            <ul className="mt-2 text-xs text-muted">
              {b.entries.map((e, i) => (
                <li key={i} className="truncate" title={e.text ?? e.name ?? e.path}>
                  {e.text ?? e.name ?? e.path}
                </li>
              ))}
            </ul>
          </div>
        ))}
      </div>
      <p className="mt-4 text-xs text-muted">
        Each backup also has a <span className="mono">rollback.ps1</span> script that works without this app, in <span className="mono">%LOCALAPPDATA%\LeonidaCompanion\backups</span>.
      </p>
    </Modal>
  );
}
