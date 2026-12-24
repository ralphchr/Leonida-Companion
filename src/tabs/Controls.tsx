import { useEffect, useState, type ReactNode } from "react";
import { api } from "../api";
import { useLoad, useStore } from "../state";
import { Button, Glass, Loading, PageTitle, Segmented, Tip, Toggle } from "../ui";

const CAMERA: [string, string, string][] = [
  ["off", "Free camera", "Stays where you point it. Best with a mouse."],
  ["auto", "Wait, then follow", "Moves back behind the car after 1.5 seconds."],
  ["on", "Always follow", "Snaps back behind the car at once."],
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
      <PageTitle title="Controls" text="No controls file was found. Start the game once and the runner will create it." />
    ) : (
      <PageTitle title="Controls" text="This runner has no controls file we can edit." />
    );

  const get = (k: string) => data.keys.findLast((x) => x[0].toLowerCase() === k.toLowerCase())?.[1];
  const set = (k: string, v: string, said = "Saved.") =>
    void run("Saving controls", async () => {
      await api.setBinding(k, v);
      return said;
    });
  const camera = get("VehicleAutoCenter") ?? "auto";
  const list = data.keys.filter(([k]) => !SKIP.has(k) && (prefs.advanced || k in KEYS));

  return (
    <>
      <PageTitle title="Controls" text="Changes work right away, even while you play." />
      <Glass title="Driving camera" className="mb-3">
        <div role="radiogroup" aria-label="Driving camera" className="grid grid-cols-3 gap-3">
          {CAMERA.map(([v, name, text]) => (
            <button
              key={v}
              type="button"
              role="radio"
              aria-checked={camera === v}
              onClick={() => set("VehicleAutoCenter", v, `Driving camera: ${name.toLowerCase()}.`)}
              className={`well flex flex-col p-4 text-left transition-colors hover:bg-white/6 ${camera === v ? "!border-magenta/70 !bg-magenta/12" : ""}`}
            >
              <b className="block font-semibold">{name}</b>
              <span className="text-[13px] text-muted">{text}</span>
            </button>
          ))}
        </div>
        <p className="mt-3 text-[13px] text-muted">
          You can also press <kbd className="well mono !rounded-md px-1.5 py-0.5">F8</kbd> in the game to switch between these while driving.
        </p>
      </Glass>

      <div className="grid gap-3 lg:grid-cols-2">
        <Glass title="Mouse">
          <Slider name="Camera speed" tip="How fast the camera turns when you move the mouse." value={get("Sensitivity")} min={0.02} max={0.5} step={0.005} save={(v) => set("Sensitivity", v)} />
          <Slider name="Aiming speed" tip="How fast you turn while aiming. You can also press [ and ] in the game." value={get("AimSensitivity")} min={0.0002} max={0.006} step={0.0001} save={(v) => set("AimSensitivity", v)} />
          <Row name="Invert up and down" tip="Moving the mouse up makes the camera look down.">
            <Toggle label="Invert up and down" on={get("InvertY") === "1"} onChange={(v) => set("InvertY", v ? "1" : "0")} />
          </Row>
        </Glass>
        <Glass title="Keyboard">
          <Row name="PC driving keys" tip="Uses W and S for gas and brake, like other PC games.">
            <Toggle label="PC driving keys" on={get("KeyboardDriving") !== "0"} onChange={(v) => set("KeyboardDriving", v ? "1" : "0")} />
          </Row>
          <Row name="Sprint key" tip="Tap means the runner taps for you while you hold the key. Match it to the sprint option in the game.">
            <Segmented label="Sprint key" value={get("SprintMode") ?? "tap"} options={[["tap", "Auto tap"], ["hold", "Hold"]]} onChange={(v) => set("SprintMode", v)} />
          </Row>
          <Row name="Button icons" tip="Which buttons the game shows on screen. Automatic follows what you are using. Needs a game restart.">
            <select aria-label="Button icons" className="field" value={get("Prompts") ?? "auto"} onChange={(e) => set("Prompts", e.target.value, "Saved. Restart the game to see the new icons.")}>
              <option value="auto">Automatic</option>
              <option value="keys">Keyboard</option>
              <option value="xbox">Xbox</option>
              <option value="playstation">PlayStation</option>
            </select>
          </Row>
        </Glass>
      </div>

      <Glass title="Keys" className="mt-3">
        <p className="mb-2 text-muted">Click a key, then press the new one. Esc cancels.</p>
        <div className="grid gap-x-8 lg:grid-cols-2">
          {list.map(([k, v]) => (
            <KeyRow key={k} id={k} name={KEYS[k] ?? k} value={v} raw={prefs.advanced} save={(n) => set(k, n)} />
          ))}
        </div>
      </Glass>
      <p className="mt-3 truncate text-xs text-muted">{data.file}</p>
    </>
  );
}

function Row({ name, tip, children }: { name: string; tip: string; children: ReactNode }) {
  return (
    <div className="flex min-h-13 items-center justify-between gap-3">
      <span className="flex items-center gap-1.5">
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
        <span className="flex items-center gap-1.5">
          {name} <Tip text={tip} />
        </span>
        <span className="text-muted tabular-nums">{v}</span>
      </div>
      <input type="range" aria-label={name} className="mt-1.5 w-full accent-magenta" min={min} max={max} step={step} value={v} onChange={(e) => setV(Number(e.target.value))} onPointerUp={done} onKeyUp={done} />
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
      else say("The runner has no name for that key. Try another one.", true);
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
    <div className="flex min-h-11 items-center justify-between gap-3 border-b border-white/6">
      <span>
        {name} {raw && name !== id && <span className="mono text-muted">{id}</span>}
      </span>
      <Button small label={`Change key for ${name}, now ${value}`} onClick={() => setOn(true)}>
        {on ? <span className="text-peach">Press a key</span> : value || "Not set"}
      </Button>
    </div>
  );
}
