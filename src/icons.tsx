/** Windows' own icon font, so nothing is bundled. Windows 10 has the same codes in the older font. */
const GLYPHS = {
  add: "\uE710",
  arrow: "\uE72A",
  camera: "\uE722",
  check: "\uE73E",
  clean: "\uEA99",
  clock: "\uE823",
  close: "\uE8BB",
  controls: "\uE7FC",
  dash: "\uE738",
  doctor: "\uE95E",
  down: "\uE70D",
  drive: "\uEDA2",
  error: "\uE783",
  folder: "\uE8B7",
  history: "\uE81C",
  home: "\uE80F",
  info: "\uE946",
  lock: "\uE72E",
  maximize: "\uE922",
  minimize: "\uE921",
  move: "\uE8DE",
  ok: "\uE930",
  pc: "\uE950",
  repair: "\uE90F",
  right: "\uE76C",
  search: "\uE721",
  settings: "\uE9E9",
  shaders: "\uE790",
  speed: "\uEC4A",
  trash: "\uE74D",
  undo: "\uE7A7",
  unlock: "\uE785",
  warn: "\uE7BA",
  x: "\uE711",
} as const;

export type IconName = keyof typeof GLYPHS;

export function Icon({ name, size = 16, label, className = "" }: { name: IconName; size?: number; label?: string; className?: string }) {
  return (
    <span className={`icon ${className}`} style={{ fontSize: size }} {...(label ? { role: "img", "aria-label": label } : { "aria-hidden": true })}>
      {GLYPHS[name]}
    </span>
  );
}
