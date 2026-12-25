import { motion, useReducedMotion } from "framer-motion";
import { useEffect, useId, useRef, useState, type ComponentProps, type CSSProperties, type ReactNode } from "react";
import { Icon } from "./icons";

export const ease = { duration: 0.2, ease: [0.22, 1, 0.36, 1] } as const;

export function Panel({ children, className = "", title, aside }: { children: ReactNode; className?: string; title?: string; aside?: ReactNode }) {
  return (
    <section className={`panel p-5 ${className}`}>
      {title && (
        <header className={`mb-3 flex items-center justify-between gap-4 ${aside ? "min-h-9" : ""}`}>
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
    <div role="radiogroup" aria-label={label} className="panel inline-flex !rounded-xl p-1">
      {options.map(([v, text]) => (
        <button
          key={v}
          type="button"
          role="radio"
          aria-checked={v === value}
          onClick={() => onChange(v)}
          className={`relative min-h-8 rounded-lg px-4 font-semibold transition-colors ${v === value ? "text-white" : "text-muted hover:text-text"}`}
        >
          {v === value && <motion.span layoutId={id} transition={ease} className="absolute inset-0 rounded-lg bg-accent" />}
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
      className={`flex h-7 w-12 shrink-0 items-center rounded-full border px-[3px] transition-colors disabled:opacity-45 ${on ? "border-accent bg-accent" : "border-faint/60 bg-raised"}`}
    >
      <span className={`size-5 rounded-full transition-[translate,background-color] ${on ? "translate-x-5 bg-white" : "bg-muted"}`} />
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
      className={`grid size-6 shrink-0 place-items-center rounded-lg border transition-colors disabled:opacity-40 ${on ? "border-accent bg-accent text-white" : "border-faint/60 hover:bg-raised"}`}
    >
      {on && <Icon name="check" size={12} />}
    </button>
  );
}

export function Range({ value, min, max, className = "", ...rest }: Omit<ComponentProps<"input">, "value" | "min" | "max"> & { value: number; min: number; max: number }) {
  const full = (value - min) / (max - min || 1);
  // The knob is 16px wide and stays inside the track, so the fill has to follow its middle.
  return <input type="range" className={`range w-full ${className}`} style={{ "--at": `calc(8px + ${full} * (100% - 16px))` } as CSSProperties} value={value} min={min} max={max} {...rest} />;
}

/** A ring that fills up to `value`, from 0 to 1. The words carry the meaning, the colour only supports it. */
export function Ring({ value, big, small, tone = "stroke-accent", size = 136 }: { value: number; big: string; small: string; tone?: string; size?: number }) {
  const still = useReducedMotion();
  const v = Math.min(Math.max(value, 0), 1);
  return (
    <div className="relative mx-auto" style={{ width: size, height: size }} role="img" aria-label={`${big} ${small}`}>
      <svg viewBox="0 0 120 120" className="size-full -rotate-90">
        <circle cx="60" cy="60" r="54" fill="none" strokeWidth="8" className="stroke-raised" />
        {v > 0 && <motion.circle cx="60" cy="60" r="54" fill="none" strokeWidth="8" strokeLinecap="round" className={tone} initial={{ pathLength: still ? v : 0 }} animate={{ pathLength: v }} transition={{ duration: still ? 0 : 0.7, ease: ease.ease }} />}
      </svg>
      <div className="absolute inset-0 grid place-content-center text-center">
        <span className="font-display text-xl leading-6 font-semibold tabular-nums">{big}</span>
        <span className="text-xs text-muted">{small}</span>
      </div>
    </div>
  );
}

/** `lead` marks the one row that matters most. */
export function Bar({ value, label, lead }: { value: number; label: string; lead?: boolean }) {
  const v = Math.min(Math.max(value, 0), 1);
  return (
    <div className="h-2 overflow-hidden rounded-full bg-raised" role="progressbar" aria-label={label} aria-valuenow={Math.round(v * 100)} aria-valuemin={0} aria-valuemax={100}>
      <motion.div className={`h-full origin-left rounded-full ${lead ? "bg-accent" : "bg-faint"}`} initial={{ scaleX: 0 }} animate={{ scaleX: v }} transition={{ duration: 0.4, ease: ease.ease }} />
    </div>
  );
}

/** How much a setting costs and gives, as three dots with words for screen readers. */
export function Impact({ fps, vram, looks }: { fps: number; vram: number; looks: number }) {
  const words = ["none", "a little", "some", "a lot"];
  return (
    <span className="flex flex-wrap gap-x-3 text-xs text-muted">
      {(
        [
          ["FPS cost", fps],
          ["VRAM", vram],
          ["Visuals", looks],
        ] as const
      )
        .filter(([, n]) => n > 0)
        .map(([name, n]) => (
          <span key={name} role="img" className="flex items-center gap-1.5" aria-label={`${name}: ${words[n]}`} title={`${name}: ${words[n]}`}>
            {name}
            <span className="flex gap-0.5">
              {[1, 2, 3].map((i) => (
                <i key={i} className={`size-1.5 rounded-full ${i <= n ? "bg-muted" : "bg-text/15"}`} />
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
      className={`float p-0 text-text backdrop:bg-page/75 ${side ? "my-3 mr-3 ml-auto h-[calc(100%-24px)] max-h-none w-[420px]" : "m-auto w-[460px]"}`}
    >
      {open && (
        <motion.div initial={{ opacity: 0, [side ? "x" : "y"]: 12 }} animate={{ opacity: 1, x: 0, y: 0 }} transition={ease} className="flex h-full flex-col p-5">
          <header className="mb-3 flex items-center justify-between">
            <h2 className="text-lg">{title}</h2>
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
      <motion.span className="size-6 rounded-full border-2 border-text/15 border-t-accent" animate={{ rotate: 360 }} transition={{ repeat: Infinity, duration: 0.9, ease: "linear" }} />
      {text}
    </div>
  );
}

export function PageTitle({ title, text, children }: { title: string; text?: string; children?: ReactNode }) {
  return (
    <div className="mb-5 flex flex-wrap items-end justify-between gap-4 pt-1">
      <div>
        <h1 className="text-2xl">{title}</h1>
        {text && <p className="mt-1 max-w-[62ch] text-muted">{text}</p>}
      </div>
      {children}
    </div>
  );
}
