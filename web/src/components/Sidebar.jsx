import { SEVERITIES } from "../lib/severity.js";
import { Section } from "./Chips.jsx";
import { Shield } from "./Icons.jsx";
import { ScanPanel } from "./ScanPanel.jsx";
import { ThemeToggle } from "./ThemeToggle.jsx";
import { Toggle } from "./Toggle.jsx";

export function Sidebar({ status, onStart, report, filters, setFilters, counts, hidden, light, onToggleTheme }) {
  const set = (patch) => setFilters((current) => ({ ...current, ...patch }));
  const toggleSeverity = (id) => {
    const on = filters.severities.includes(id);
    set({ severities: on ? filters.severities.filter((s) => s !== id) : [...filters.severities, id] });
  };

  return (
    <aside className="flex w-64 shrink-0 flex-col gap-5 overflow-y-auto border-r border-line bg-panel p-3">
      <div className="flex items-center gap-2 px-2 pt-1 text-[14px] font-semibold text-ink">
        <Shield className="text-accent" width={16} height={16} />
        <span className="flex-1">padalshik</span>
        <ThemeToggle light={light} onToggle={onToggleTheme} />
      </div>
      <Section title="Scan">
        <div className="px-2">
          <ScanPanel status={status} onStart={onStart} />
        </div>
      </Section>
      {report && (
        <>
          <Section title="Severity">
            {SEVERITIES.map(({ id, label, dot }) => {
              const active = filters.severities.includes(id);
              return (
                <button
                  key={id}
                  type="button"
                  aria-pressed={active}
                  onClick={() => toggleSeverity(id)}
                  className={`flex w-full items-center gap-2 rounded-md px-2 py-1.5 text-left hover:bg-hover ${active ? "bg-accent/15 text-ink" : "text-ink-2"}`}
                >
                  <span className={`size-2 rounded-full ${dot}`} />
                  <span className="flex-1">{label}</span>
                  <span className="tabular-nums text-muted">{counts[id]}</span>
                </button>
              );
            })}
          </Section>
          <Section title="Only">
            <Toggle label="Known exploited" checked={filters.kev} onChange={(kev) => set({ kev })} />
            <Toggle label="Has a fix" checked={filters.fixable} onChange={(fixable) => set({ fixable })} />
            <Toggle label="Public exploit" checked={filters.exploit} onChange={(exploit) => set({ exploit })} />
          </Section>
          <Section title="Also show">
            <Toggle label="Uncertain" hint={hidden.uncertain} checked={filters.uncertain} onChange={(uncertain) => set({ uncertain })} />
            <Toggle label="Patched" hint={hidden.patched} checked={filters.patched} onChange={(patched) => set({ patched })} />
            <Toggle label="Distro minor" hint={hidden.minor} checked={filters.minor} onChange={(minor) => set({ minor })} />
            <Toggle label="Ruled out" hint={hidden.ruledOut} checked={filters.ruledOut} onChange={(ruledOut) => set({ ruledOut })} />
          </Section>
          <p className="mt-auto break-words px-2 text-xs text-faint">
            {report.host}
            <br />
            {report.checked_packages} packages checked
          </p>
        </>
      )}
    </aside>
  );
}
