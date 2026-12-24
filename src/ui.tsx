import { AnimatePresence, motion, useReducedMotion } from "framer-motion";
import { Check, CircleAlert, CircleCheck, Info, TriangleAlert, X } from "lucide-react";
import { useEffect, useId, useRef, useState, type ReactNode } from "react";

export const spring = { type: "spring", stiffness: 420, damping: 36 } as const;

export function Glass({ children, className = "", title, aside }: { children: ReactNode; className?: string; title?: string; aside?: ReactNode }) {
  return (
    <section className={`glass p-5 ${className}`}>
      {title && (
        <header className="mb-4 flex min-h-8 items-center justify-between gap-3">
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
      className={`btn ${main ? "btn-main sunset" : "btn-soft"} ${small ? "!min-h-8 !px-3.5 text-[13px]" : ""}`}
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
        className="grid size-5 shrink-0 place-items-center rounded-full text-muted hover:text-text"
        onMouseEnter={(e) => show(e.currentTarget)}
        onFocus={(e) => show(e.currentTarget)}
        onMouseLeave={() => setAt(null)}
        onBlur={() => setAt(null)}
      >
        <Info size={14} />
      </button>
      {at && (
        <span
          id={id}
          role="tooltip"
          className="glass solid pointer-events-none fixed z-50 w-[270px] !rounded-xl px-3.5 py-2.5 text-[13px] font-normal"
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
    <div role="radiogroup" aria-label={label} className="well inline-flex !rounded-full p-1">
      {options.map(([v, text]) => (
        <button
          key={v}
          type="button"
          role="radio"
          aria-checked={v === value}
          onClick={() => onChange(v)}
          className={`relative min-h-9 rounded-full px-4 font-semibold transition-colors ${v === value ? "text-text" : "text-muted hover:text-text"}`}
        >
          {v === value && <motion.span layoutId={id} transition={spring} className="btn-main sunset absolute inset-0 rounded-full" />}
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
      className={`flex h-7 w-12 shrink-0 items-center rounded-full border p-[3px] transition-colors duration-200 disabled:opacity-45 ${
        on ? "sunset justify-end border-white/20 shadow-[0_0_16px_-4px_rgb(236_72_153/0.8)]" : "justify-start border-white/12 bg-white/8"
      }`}
    >
      <motion.span layout transition={spring} className="size-5 rounded-full bg-text shadow" />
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
      className={`grid size-6 shrink-0 place-items-center rounded-lg border transition-colors disabled:opacity-40 ${on ? "sunset border-white/25" : "border-white/20 bg-white/5"}`}
    >
      {on && <Check size={15} strokeWidth={3} />}
    </button>
  );
}

/** A ring gauge. `value` is 0 to 1. The words carry the meaning, the colour only supports it. */
export function Ring({ value, big, small, warn }: { value: number; big: string; small: string; warn?: boolean }) {
  const id = useId();
  const still = useReducedMotion();
  const v = Math.min(Math.max(value, 0.02), 1);
  return (
    <div className="relative mx-auto size-34" role="img" aria-label={`${big} ${small}`}>
      <svg viewBox="0 0 120 120" className={`size-full -rotate-90 ${warn ? "drop-shadow-[0_0_10px_rgb(255_142_99/0.45)]" : ""}`}>
        <defs>
          <linearGradient id={id} x1="0" y1="0" x2="1" y2="1">
            <stop stopColor={warn ? "#EC4899" : "#7C5CFF"} />
            <stop offset="1" stopColor={warn ? "#FFC27A" : "#EC4899"} />
          </linearGradient>
        </defs>
        <circle cx="60" cy="60" r="50" fill="none" stroke="rgb(255 255 255 / 0.08)" strokeWidth="10" />
        <motion.circle
          cx="60"
          cy="60"
          r="50"
          fill="none"
          stroke={`url(#${id})`}
          strokeWidth="10"
          strokeLinecap="round"
          initial={{ pathLength: still ? v : 0 }}
          animate={{ pathLength: v }}
          transition={{ duration: still ? 0 : 1, ease: [0.22, 1, 0.36, 1] }}
        />
      </svg>
      <div className="absolute inset-0 grid place-content-center text-center">
        <span className="font-display text-xl leading-tight font-semibold tabular-nums">{big}</span>
        <span className="text-xs text-muted">{small}</span>
      </div>
    </div>
  );
}

export function Bar({ value, label }: { value: number; label: string }) {
  const v = Math.min(Math.max(value, 0), 1);
  return (
    <div className="h-2 overflow-hidden rounded-full bg-white/8" role="progressbar" aria-label={label} aria-valuenow={Math.round(v * 100)} aria-valuemin={0} aria-valuemax={100}>
      <motion.div className="sunset h-full origin-left rounded-full" initial={{ scaleX: 0 }} animate={{ scaleX: v }} transition={{ duration: 0.7, ease: [0.22, 1, 0.36, 1] }} />
    </div>
  );
}

/** How much a setting costs and gives, as three small dots with words for screen readers. */
export function Impact({ fps, vram, looks }: { fps: number; vram: number; looks: number }) {
  const words = ["none", "a little", "some", "a lot"];
  return (
    <span className="flex gap-3 text-xs text-muted">
      {(
        [
          ["FPS cost", fps],
          ["VRAM", vram],
          ["Visuals", looks],
        ] as const
      ).map(([name, n]) => (
        <span key={name} className="flex items-center gap-1.5" aria-label={`${name}: ${words[n]}`} title={`${name}: ${words[n]}`}>
          {name}
          <span className="flex gap-0.5">
            {[1, 2, 3].map((i) => (
              <i key={i} className={`size-1.5 rounded-full ${i <= n ? "bg-peach" : "bg-white/15"}`} />
            ))}
          </span>
        </span>
      ))}
    </span>
  );
}

export function Expand({ open, children }: { open: boolean; children: ReactNode }) {
  return (
    <AnimatePresence initial={false}>
      {open && (
        <motion.div initial={{ height: 0, opacity: 0 }} animate={{ height: "auto", opacity: 1 }} exit={{ height: 0, opacity: 0 }} transition={{ duration: 0.28, ease: [0.22, 1, 0.36, 1] }} className="overflow-hidden">
          {children}
        </motion.div>
      )}
    </AnimatePresence>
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
      className={`glass solid p-0 text-text backdrop:bg-ink/70 ${side ? "my-3 mr-3 ml-auto h-[calc(100%-24px)] max-h-none w-[420px]" : "m-auto w-[460px]"}`}
    >
      {open && (
        <motion.div initial={{ opacity: 0, [side ? "x" : "y"]: side ? 40 : 12 }} animate={{ opacity: 1, x: 0, y: 0 }} transition={spring} className="flex h-full flex-col p-5">
          <header className="mb-3 flex items-center justify-between">
            <h2 className="text-lg">{title}</h2>
            <button type="button" aria-label="Close" onClick={onClose} className="grid size-8 place-items-center rounded-full text-muted hover:bg-white/10 hover:text-text">
              <X size={17} />
            </button>
          </header>
          {children}
        </motion.div>
      )}
    </dialog>
  );
}

const LEVELS = {
  bad: [CircleAlert, "text-coral", "Needs fixing"],
  warn: [TriangleAlert, "text-peach", "Worth a look"],
  info: [Info, "text-lilac", "Good to know"],
  good: [CircleCheck, "text-lilac", "All good"],
} as const;

export function LevelIcon({ level }: { level: keyof typeof LEVELS }) {
  const [Icon, color, words] = LEVELS[level];
  return <Icon size={20} className={`shrink-0 ${color}`} aria-label={words} />;
}

export function Loading({ text = "Looking at your PC" }: { text?: string }) {
  return (
    <div role="status" className="grid place-items-center gap-3 py-16 text-muted">
      <motion.span className="size-7 rounded-full border-3 border-white/10 border-t-magenta" animate={{ rotate: 360 }} transition={{ repeat: Infinity, duration: 0.9, ease: "linear" }} />
      {text}
    </div>
  );
}

export function PageTitle({ title, text, children }: { title: string; text: string; children?: ReactNode }) {
  return (
    <div className="mb-5 flex flex-wrap items-end justify-between gap-4">
      <div>
        <h1 className="text-2xl">{title}</h1>
        <p className="max-w-[62ch] text-muted">{text}</p>
      </div>
      {children}
    </div>
  );
}
