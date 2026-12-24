import { motion } from "framer-motion";
import { useEffect, useId, useRef, useState, type ComponentProps, type CSSProperties, type ReactNode } from "react";
import { Icon } from "./icons";

export const ease = { duration: 0.2, ease: [0.22, 1, 0.36, 1] } as const;

export function Panel({ children, className = "", title, aside }: { children: ReactNode; className?: string; title?: string; aside?: ReactNode }) {
  return (
    <section className={`panel p-5 ${className}`}>
      {title && (
        <header className="mb-3 flex min-h-9 items-center justify-between gap-4">
          <h2 className="text-base">{title}</h2>
          {aside}
        </header>
      )}
      {children}
    </section>
  );
}

export function Button({
  children,
  onClick,
  main,
  disabled,
  small,
  label,
}: {
  children: ReactNode;
  onClick: () => void;
  main?: boolean;
  disabled?: boolean;
  small?: boolean;
  label?: string;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      disabled={disabled}
      onClick={onClick}
      className={`btn ${main ? "btn-main" : "btn-soft"} ${small ? "!min-h-8 !px-3 text-[13px]" : ""}`}
    >
      {children}
    </button>
  );
}

/** A question mark that explains one thing in one sentence. Works with mouse and keyboard. */
export function Tip({ text }: { text: string }) {
  const [at, setAt] = useState<{ x: number; y: number; up: boolean } | null>(null);
  const id = useId();
  const show = (el: HTMLElement) => {
    const r = el.getBoundingClientRect();
    const up = r.bottom + 130 > window.innerHeight;
    setAt({ x: Math.min(Math.max(r.left + r.width / 2, 150), window.innerWidth - 150), y: up ? r.top - 8 : r.bottom + 8, up });
  };
  return (
    <>
      <button
        type="button"
        aria-label="What is this?"
        aria-describedby={at ? id : undefined}
        className="grid size-5 shrink-0 place-items-center rounded-full text-faint hover:text-text"
        onMouseEnter={(e) => show(e.currentTarget)}
        onFocus={(e) => show(e.currentTarget)}
        onMouseLeave={() => setAt(null)}
        onBlur={() => setAt(null)}
      >
        <Icon name="info" size={14} />
      </button>
      {at && (
        <span
          id={id}
          role="tooltip"
          className="float pointer-events-none fixed z-50 w-[272px] !rounded-lg px-3 py-2 text-[13px] font-normal"
          style={{ left: at.x, top: at.y, transform: `translate(-50%, ${at.up ? "-100%" : "0"})` }}
        >
          {text}
        </span>
      )}
    </>
  );
}

export function Segmented<T extends string>({ value, options, onChange, label }: { value: T; options: [T, string][]; onChange: (v: T) => void; label: string }) {
  const id = useId();
  return (
    <div role="radiogroup" aria-label={label} className="inline-flex rounded-xl border border-line bg-side p-1">
      {options.map(([v, text]) => (
        <button
          key={v}
          type="button"
          role="radio"
          aria-checked={v === value}
          onClick={() => onChange(v)}
          className={`relative min-h-8 rounded-lg px-4 transition-colors ${v === value ? "font-medium text-text" : "text-muted hover:text-text"}`}
        >
          {v === value && <motion.span layoutId={id} transition={ease} className="absolute inset-0 rounded-lg bg-raised" />}
          <span className="relative">{text}</span>
        </button>
      ))}
    </div>
  );
}

export function Toggle({ on, onChange, label, disabled }: { on: boolean; onChange: (v: boolean) => void; label: string; disabled?: boolean }) {
  return (
    <button
      type="button"
      role="switch"
      aria-checked={on}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!on)}
      className={`flex h-6 w-11 shrink-0 items-center rounded-xl border px-[3px] transition-colors disabled:opacity-45 ${on ? "border-accent bg-accent" : "border-faint/60 hover:bg-raised"}`}
    >
      <span className={`size-4 rounded-full transition-[translate,background-color] ${on ? "translate-x-5 bg-page" : "bg-muted"}`} />
    </button>
  );
}

export function Checkbox({ on, onChange, label, disabled }: { on: boolean; onChange: (v: boolean) => void; label: string; disabled?: boolean }) {
  return (
    <button
      type="button"
      role="checkbox"
      aria-checked={on}
      aria-label={label}
      disabled={disabled}
      onClick={() => onChange(!on)}
      className={`grid size-5 shrink-0 place-items-center rounded-[5px] border transition-colors disabled:opacity-40 ${on ? "border-accent bg-accent text-page" : "border-faint/60 hover:bg-raised"}`}
    >
      {on && <Icon name="check" size={12} />}
    </button>
  );
}

/** A slider drawn as a lever on a scale. `steps` is the number of gaps between its ticks. */
export function Range({ steps, value, min, max, className = "", ...rest }: Omit<ComponentProps<"input">, "value" | "min" | "max"> & { steps: number; value: number; min: number; max: number }) {
  const full = (value - min) / (max - min || 1);
  return <input type="range" className={`range w-full ${className}`} style={{ "--steps": steps, "--at": `${full * 100}%` } as CSSProperties} value={value} min={min} max={max} {...rest} />;
}

const turn = (v: number, max: number) => -135 + 270 * Math.min(Math.max(v / max, 0), 1);
const at = (deg: number, r: number) => {
  const a = ((deg - 90) * Math.PI) / 180;
  return [100 + r * Math.cos(a), 100 + r * Math.sin(a)] as const;
};

/** A dashboard dial. The ticks in the `red` range are the danger zone. The words carry the meaning, the needle supports it. */
export function Dial({ value, max, red, big, small, size = 160 }: { value: number; max: number; red?: [number, number]; big: string; small: string; size?: number }) {
  const step = [1, 2, 4, 8, 16, 32, 50, 100, 200, 500, 1000, 2000, 5000].find((s) => max / s <= 8) ?? max / 8;
  const parts = max / step > 6 ? 4 : 5;
  const ticks = Array.from({ length: Math.floor((max / step) * parts + 0.001) + 1 }, (_, i) => ({ v: (i * step) / parts, main: i % parts === 0 }));
  return (
    <div className="relative mx-auto" style={{ width: size }} role="img" aria-label={`${big} ${small}`}>
      <svg viewBox="0 0 200 170" className="block w-full">
        {ticks.map(({ v, main }) => {
          const deg = turn(v, max);
          const [x1, y1] = at(deg, main ? 80 : 86);
          const [x2, y2] = at(deg, 96);
          const danger = red && v >= red[0] && v <= red[1];
          return <line key={v} x1={x1} y1={y1} x2={x2} y2={y2} strokeWidth={main ? 2.5 : 1.5} className={danger ? "stroke-bad" : main ? "stroke-muted" : "stroke-faint/60"} />;
        })}
        {ticks
          .filter((t) => t.main)
          .map(({ v }) => {
            const [x, y] = at(turn(v, max), 64);
            return (
              <text key={v} x={x} y={y} textAnchor="middle" dominantBaseline="central" className="fill-faint font-display" fontSize={2200 / size}>
                {v}
              </text>
            );
          })}
        <g className="needle" style={{ "--turn": `${turn(value, max)}deg` } as CSSProperties}>
          <path d="M97.5 112 99 16h2l1.5 96z" className="fill-accent" />
        </g>
        <circle cx="100" cy="100" r="8" className="fill-[#3a373e]" />
      </svg>
      <div className="-mt-3 text-center">
        <div className="font-display text-2xl leading-7">{big}</div>
        <div className="text-xs text-muted">{small}</div>
      </div>
    </div>
  );
}

/** A meter made of ticks. `lead` marks the one row that matters most. */
export function Bar({ value, label, lead }: { value: number; label: string; lead?: boolean }) {
  const v = Math.min(Math.max(value, 0), 1);
  return (
    <div className="meter" role="progressbar" aria-label={label} aria-valuenow={Math.round(v * 100)} aria-valuemin={0} aria-valuemax={100}>
      <motion.div className={`h-full origin-left ${lead ? "bg-accent" : "bg-muted"}`} initial={{ scaleX: 0 }} animate={{ scaleX: v }} transition={{ duration: 0.4, ease: ease.ease }} />
    </div>
  );
}

/** How much a setting costs and gives, as three ticks with words for screen readers. */
export function Impact({ fps, vram, looks }: { fps: number; vram: number; looks: number }) {
  const words = ["none", "a little", "some", "a lot"];
  return (
    <span className="flex gap-4 text-xs text-faint">
      {(
        [
          ["FPS cost", fps],
          ["Graphics memory", vram],
          ["Looks", looks],
        ] as const
      )
        .filter(([, n]) => n > 0)
        .map(([name, n]) => (
          <span key={name} role="img" className="flex items-center gap-2" aria-label={`${name}: ${words[n]}`} title={`${name}: ${words[n]}`}>
            {name}
            <span className="flex gap-0.5">
              {[1, 2, 3].map((i) => (
                <i key={i} className={`h-2 w-0.5 ${i <= n ? "bg-text" : "bg-text/20"}`} />
              ))}
            </span>
          </span>
        ))}
    </span>
  );
}

export function Expand({ open, children }: { open: boolean; children: ReactNode }) {
  return (
    open && (
      <motion.div initial={{ opacity: 0, y: -4 }} animate={{ opacity: 1, y: 0 }} transition={ease}>
        {children}
      </motion.div>
    )
  );
}

/** Built on the native dialog element, which already handles focus and the Escape key. */
export function Modal({ open, onClose, title, children, side }: { open: boolean; onClose: () => void; title: string; children: ReactNode; side?: boolean }) {
  const ref = useRef<HTMLDialogElement>(null);
  useEffect(() => {
    const d = ref.current;
    if (open && !d?.open) d?.showModal();
    if (!open && d?.open) d.close();
  }, [open]);
  return (
    <dialog
      ref={ref}
      aria-label={title}
      onClose={onClose}
      onClick={(e) => e.target === ref.current && onClose()}
      className={`float p-0 text-text backdrop:bg-side/75 ${side ? "my-3 mr-3 ml-auto h-[calc(100%-24px)] max-h-none w-[420px]" : "m-auto w-[460px]"}`}
    >
      {open && (
        <motion.div initial={{ opacity: 0, [side ? "x" : "y"]: 12 }} animate={{ opacity: 1, x: 0, y: 0 }} transition={ease} className="flex h-full flex-col p-5">
          <header className="mb-3 flex items-center justify-between">
            <h2 className="font-display text-xl">{title}</h2>
            <button type="button" aria-label="Close" onClick={onClose} className="grid size-8 place-items-center rounded-lg text-muted hover:bg-raised hover:text-text">
              <Icon name="x" />
            </button>
          </header>
          {children}
        </motion.div>
      )}
    </dialog>
  );
}

const LEVELS = {
  bad: ["error", "text-bad", "Needs fixing"],
  warn: ["warn", "text-warn", "Worth a look"],
  info: ["info", "text-muted", "Good to know"],
  good: ["ok", "text-good", "All good"],
} as const;

export function LevelIcon({ level }: { level: keyof typeof LEVELS }) {
  const [name, color, words] = LEVELS[level];
  return <Icon name={name} size={18} className={color} label={words} />;
}

export function Loading({ text = "Looking at your PC" }: { text?: string }) {
  return (
    <div role="status" className="grid place-items-center gap-3 py-16 text-muted">
      <motion.span className="size-6 rounded-full border-2 border-text/15 border-t-text" animate={{ rotate: 360 }} transition={{ repeat: Infinity, duration: 0.9, ease: "linear" }} />
      {text}
    </div>
  );
}

export function PageTitle({ title, text, children }: { title: string; text?: string; children?: ReactNode }) {
  return (
    <div className="mb-6 flex flex-wrap items-end justify-between gap-4">
      <div>
        <h1 className="font-display text-[28px] leading-8">{title}</h1>
        {text && <p className="mt-1 max-w-[62ch] text-muted">{text}</p>}
      </div>
      {children}
    </div>
  );
}
