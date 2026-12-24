import { useEffect, useState, type ReactNode } from "react";
import { api } from "../api";
import { useLoad, useStore } from "../state";
import { Button, Loading, PageTitle, Panel, Range, Segmented, Tip, Toggle } from "../ui";

const CAMERA: [string, string, string][] = [
  ["off", "Free camera", "Stays where you point it"],
  ["auto", "Wait, then follow", "Moves back after 1.5 seconds"],
  ["on", "Always follow", "Moves back at once"],
];

/** Plain names for the keys most people change. Everything else is listed under Advanced. */
const KEYS: Record<string, string> = {
  MoveUp: "Forward / gas",
  MoveDown: "Back / brake",
  MoveLeft: "Left",
  MoveRight: "Right",
  A: "Run / confirm",
  X: "Jump",
  B: "Reload / cancel",
  Y: "Enter vehicle",
  RT: "Shoot",
  LT: "Aim",
  LB: "Weapon wheel",
  RB: "Cover",
  LS: "Crouch",
  Handbrake: "Handbrake",
  Horn: "Horn",
  Headlights: "Headlights",
  QuickThrow: "Quick throw",
  SwitchShoulder: "Switch shoulder",
  Dive: "Dive",
  Menu: "Pause menu",
  View: "Change view",
};
const SKIP = new Set(["Enabled", "Sensitivity", "NativeAim", "AimSensitivity", "InvertY", "MenuMouse", "Prompts", "AutoPadLayout", "KeyboardDriving", "VehicleAutoCenter", "NativeActions", "AircraftTenkeyless", "AircraftBumperYaw", "WheelWeaponSwitch", "SprintMode", "WalkScale"]);

const NAMED: Record<string, string> = {
  Space: "Space", Enter: "Enter", NumpadEnter: "Enter", Tab: "Tab", Backspace: "Backspace", CapsLock: "CapsLock",
  ShiftLeft: "Shift", ShiftRight: "Shift", ControlLeft: "Ctrl", ControlRight: "Ctrl", AltLeft: "Alt", AltRight: "Alt",
  ArrowUp: "Up", ArrowDown: "Down", ArrowLeft: "Left", ArrowRight: "Right",
};

/** The runner's name for a pressed key, or null when it has none. */
function keyName(code: string): string | null {
  const m = /^(?:Key([A-Z])|Digit(\d)|Numpad(\d)|(F(?:[1-9]|1[0-2])))$/.exec(code);
  if (m) return m[1] ?? m[2] ?? (m[3] ? `Num${m[3]}` : (m[4] ?? null));
  return NAMED[code] ?? null;
}

export function Controls() {
  const { over, run, prefs } = useStore();
  const { data, error } = useLoad(api.bindings);
  if (error) return <PageTitle title="Controls" text={error} />;
  if (data === undefined) return <Loading text="Reading your controls" />;
  if (!data)
    return over?.current?.bindings ? (
      <PageTitle title="Controls" text="Start the game once to create the controls file" />
    ) : (
      <PageTitle title="Controls" text="This runner has no controls file" />
    );

  const get = (k: string) => data.keys.findLast((x) => x[0].toLowerCase() === k.toLowerCase())?.[1];
  const set = (k: string, v: string, said = "Saved") =>
    void run("Saving controls", async () => {
      await api.setBinding(k, v);
      return said;
    });
  const camera = get("VehicleAutoCenter") ?? "auto";
  const list = data.keys.filter(([k]) => !SKIP.has(k) && (prefs.advanced || k in KEYS));

  return (
    <>
      <PageTitle title="Controls" text="Works while you play" />
      <Panel title="Driving camera" className="mb-4">
        <div role="radiogroup" aria-label="Driving camera" className="grid grid-cols-3 gap-3">
          {CAMERA.map(([v, name, text]) => (
            <button
              key={v}
              type="button"
              role="radio"
              aria-checked={camera === v}
              onClick={() => set("VehicleAutoCenter", v, `Driving camera: ${name.toLowerCase()}`)}
              className={`flex flex-col rounded-lg border p-4 text-left transition-colors ${camera === v ? "border-accent bg-raised" : "border-line hover:bg-raised"}`}
            >
              <span className="font-medium">{name}</span>
              <span className="text-[13px] text-muted">{text}</span>
            </button>
          ))}
        </div>
        <p className="mt-3 text-[13px] text-muted">
          Press <kbd className="well mono !rounded-md px-1.5 py-0.5">F8</kbd> in the game to switch
        </p>
      </Panel>

      <div className="grid gap-4 lg:grid-cols-2">
        <Panel title="Mouse">
          <Slider name="Camera speed" tip="How fast the camera turns" value={get("Sensitivity")} min={0.02} max={0.5} step={0.005} save={(v) => set("Sensitivity", v)} />
          <Slider name="Aiming speed" tip="Also [ and ] in the game" value={get("AimSensitivity")} min={0.0002} max={0.006} step={0.0001} save={(v) => set("AimSensitivity", v)} />
          <Row name="Invert up and down" tip="Mouse up looks down">
            <Toggle label="Invert up and down" on={get("InvertY") === "1"} onChange={(v) => set("InvertY", v ? "1" : "0")} />
          </Row>
        </Panel>
        <Panel title="Keyboard">
          <Row name="PC driving keys" tip="W and S for gas and brake">
            <Toggle label="PC driving keys" on={get("KeyboardDriving") !== "0"} onChange={(v) => set("KeyboardDriving", v ? "1" : "0")} />
          </Row>
          <Row name="Sprint key" tip="Match the sprint option in the game">
            <Segmented label="Sprint key" value={get("SprintMode") ?? "tap"} options={[["tap", "Auto tap"], ["hold", "Hold"]]} onChange={(v) => set("SprintMode", v)} />
          </Row>
          <Row name="Button icons" tip="The buttons shown in the game. Needs a restart">
            <select aria-label="Button icons" className="field w-40" value={get("Prompts") ?? "auto"} onChange={(e) => set("Prompts", e.target.value, "Saved. Restart the game")}>
              <option value="auto">Automatic</option>
              <option value="keys">Keyboard</option>
              <option value="xbox">Xbox</option>
              <option value="playstation">PlayStation</option>
            </select>
          </Row>
        </Panel>
      </div>

      <Panel title="Keys" className="mt-4">
        <p className="mb-2 text-muted">Click a key, then press the new one</p>
        <div className="grid gap-x-8 lg:grid-cols-2">
          {list.map(([k, v]) => (
            <KeyRow key={k} id={k} name={KEYS[k] ?? k} value={v} raw={prefs.advanced} save={(n) => set(k, n)} />
          ))}
        </div>
      </Panel>
      <p className="mt-3 truncate text-xs text-faint">{data.file}</p>
    </>
  );
}

function Row({ name, tip, children }: { name: string; tip: string; children: ReactNode }) {
  return (
    <div className="flex min-h-12 items-center justify-between gap-3">
      <span className="flex items-center gap-1">
        {name} <Tip text={tip} />
      </span>
      {children}
    </div>
  );
}

function Slider({ name, tip, value, min, max, step, save }: { name: string; tip: string; value: string | undefined; min: number; max: number; step: number; save: (v: string) => void }) {
  const [v, setV] = useState(Number(value ?? min));
  useEffect(() => setV(Number(value ?? min)), [value, min]);
  // Saves when you let go, so dragging does not create a backup for every step.
  const done = () => Number(value) !== v && save(String(v));
  return (
    <div className="mb-3">
      <div className="flex items-center justify-between">
        <span className="flex items-center gap-1">
          {name} <Tip text={tip} />
        </span>
        <span className="text-muted tabular-nums">{v}</span>
      </div>
      <Range steps={10} aria-label={name} min={min} max={max} step={step} value={v} onChange={(e) => setV(Number(e.target.value))} onPointerUp={done} onKeyUp={done} />
    </div>
  );
}

function KeyRow({ id, name, value, raw, save }: { id: string; name: string; value: string; raw: boolean; save: (v: string) => void }) {
  const { say } = useStore();
  const [on, setOn] = useState(false);
  useEffect(() => {
    if (!on) return;
    const take = (n: string | null) => {
      setOn(false);
      if (n) save(n);
      else say("That key does not work here", true);
    };
    const key = (e: KeyboardEvent) => {
      e.preventDefault();
      if (e.code === "Escape") setOn(false);
      else take(keyName(e.code));
    };
    // Browsers count left, middle, right. The runner counts left, right, middle.
    const mouse = (e: MouseEvent) => {
      e.preventDefault();
      e.stopPropagation();
      take(`Mouse${[1, 3, 2, 4, 5][e.button] ?? 1}`);
    };
    const menu = (e: Event) => e.preventDefault();
    addEventListener("keydown", key, true);
    addEventListener("mousedown", mouse, true);
    addEventListener("contextmenu", menu, true);
    return () => {
      removeEventListener("keydown", key, true);
      removeEventListener("mousedown", mouse, true);
      // The context menu event comes after the button press that ended this.
      setTimeout(() => removeEventListener("contextmenu", menu, true), 300);
    };
  }, [on, save, say]);
  return (
    <div className="flex min-h-11 items-center justify-between gap-3 border-b border-line">
      <span>
        {name} {raw && name !== id && <span className="mono text-muted">{id}</span>}
      </span>
      <Button small label={`Change key for ${name}, now ${value}`} onClick={() => setOn(true)}>
        {on ? <span className="text-accent">Press a key</span> : value || "Not set"}
      </Button>
    </div>
  );
}
