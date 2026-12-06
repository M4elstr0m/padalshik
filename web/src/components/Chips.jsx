import { SEVERITY } from "../lib/severity.js";

export function SeverityChip({ severity, className = "" }) {
  const { label, chip } = SEVERITY[severity] ?? SEVERITY.unscored;
  return (
    <span className={`inline-flex h-5 items-center rounded px-1.5 text-[11px] font-medium ${chip} ${className}`}>
      {label}
    </span>
  );
}

export const KevChip = () => (
  <span className="inline-flex h-5 items-center rounded bg-kev/15 px-1.5 text-[11px] font-semibold text-kev">
    KEV
  </span>
);

export const Section = ({ title, children }) => (
  <section className="space-y-1.5">
    <h3 className="px-2 text-[11px] font-medium uppercase tracking-wider text-faint">{title}</h3>
    {children}
  </section>
);
