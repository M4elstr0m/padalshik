export function Toggle({ checked, onChange, label, hint }) {
  const knob = checked ? "translate-x-[15px]" : "translate-x-[2px]";
  return (
    <button
      type="button"
      role="switch"
      aria-checked={checked}
      onClick={() => onChange(!checked)}
      className="flex w-full items-center justify-between gap-3 rounded-md px-2 py-1.5 text-left text-ink-2 hover:bg-hover"
    >
      <span>
        {label}
        {hint > 0 && <span className="ml-1.5 tabular-nums text-faint">{hint}</span>}
      </span>
      <span className={`relative h-[18px] w-8 shrink-0 rounded-full ${checked ? "bg-accent" : "bg-line"}`}>
        <span className={`absolute top-[2px] size-[14px] rounded-full bg-white ${knob}`} />
      </span>
    </button>
  );
}
