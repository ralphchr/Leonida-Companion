import { api, when } from "./api";
import { Icon } from "./icons";
import { useLoad, useStore } from "./state";
import { Button, Loading, Modal } from "./ui";

export function Backups({ open, onClose }: { open: boolean; onClose: () => void }) {
  const { run } = useStore();
  const { data } = useLoad(api.backups, String(open));
  return (
    <Modal side open={open} onClose={onClose} title="Backups">
      <p className="mb-4 text-muted">Every change can be undone</p>
      <div className="-mr-2 grid flex-1 content-start gap-2 overflow-y-auto pr-2">
        {!data && <Loading text="Loading backups" />}
        {data?.length === 0 && <p className="well px-4 py-6 text-center text-muted">No changes yet</p>}
        {data?.map((b) => (
          <div key={b.id} className="well min-w-0 p-3">
            <div className="flex items-start justify-between gap-3">
              <div className="min-w-0">
                <span className="font-semibold">{b.label}</span>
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
                  <Icon name="undo" size={14} /> Undo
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
        <span className="mono">%LOCALAPPDATA%\LeonidaCompanion\backups</span>
      </p>
    </Modal>
  );
}
