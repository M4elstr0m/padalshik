import { percent, score } from "../lib/format.js";
import { EXPOSURE, SEVERITY } from "../lib/severity.js";
import { KevChip, SeverityChip } from "./Chips.jsx";

export const ROW = 34;

export const COLUMNS = [
  { id: "severity", label: "SEVERITY", width: "88px" },
  { id: "cve", label: "CVE", width: "148px", sort: true },
  { id: "cvss", label: "CVSS", width: "52px", sort: true },
  { id: "epss", label: "EPSS", width: "62px", sort: true },
  { id: "kev", label: "KEV", width: "48px", sort: true },
  { id: "type", label: "TYPE", width: "104px", sort: true },
  { id: "poc", label: "POC", width: "56px", sort: true },
  { id: "package", label: "PACKAGE", width: "minmax(180px, 1.5fr)", sort: true },
  { id: "installed", label: "INSTALLED", width: "minmax(90px, 0.8fr)" },
  { id: "exposed", label: "EXPOSED", width: "76px" },
  { id: "reach", label: "REACH", width: "64px" },
  { id: "fix", label: "FIX", width: "40px", sort: true },
  { id: "fixed", label: "FIXED IN", width: "minmax(90px, 0.8fr)" },
  { id: "summary", label: "SUMMARY", width: "minmax(280px, 2.5fr)" },
];
export const TEMPLATE = COLUMNS.map((column) => column.width).join(" ");

const stop = (event) => event.stopPropagation();
const external = { target: "_blank", rel: "noopener noreferrer", onClick: stop };

export function Row({ finding, selected, onSelect, top }) {
  const dim = finding.weak || finding.ruled_out || finding.patch === "patched";
  return (
    <div
      role="row"
      tabIndex={0}
      aria-selected={selected}
      onClick={() => onSelect(finding)}
      onKeyDown={(event) => event.key === "Enter" && onSelect(finding)}
      className={`absolute inset-x-0 grid cursor-default items-center gap-x-3 border-b border-line/60 px-4 hover:bg-hover focus:outline-none focus-visible:bg-hover ${selected ? "bg-accent/10" : ""} ${dim ? "opacity-60" : ""}`}
      style={{ top, height: ROW, gridTemplateColumns: TEMPLATE }}
    >
      <span><SeverityChip severity={finding.severity} /></span>
      <span className="truncate font-mono text-[12px]">
        {finding.cve}
      </span>
      <span className={`tabular-nums ${SEVERITY[finding.severity].text}`}>{score(finding.cvss)}</span>
      <span className="tabular-nums text-ink-2">{percent(finding.epss)}</span>
      <span>{finding.kev && <KevChip />}</span>
      <span className="truncate text-low">{finding.kind === "unknown" ? "" : finding.kind}</span>
      <span>
        {finding.exploit && (
          <a href={finding.exploit} {...external} className="text-kev hover:underline" title={finding.exploit} aria-label="Exploit repository">
            {finding.exploit_stars ?? 0}★
          </a>
        )}
      </span>
      <span className="truncate font-medium" title={finding.package}>{finding.package}</span>
      <span className="truncate font-mono text-[12px] text-ink-2" title={finding.installed}>{finding.installed}</span>
      <span className={EXPOSURE[finding.exposure]}>{finding.exposure === "unknown" ? "?" : finding.exposure}</span>
      <span className="text-ink-2">{finding.reach}</span>
      <span className={`font-bold ${finding.fixed ? "text-ok" : "text-crit"}`}>{finding.fixed ? "o" : "x"}</span>
      <span className="truncate font-mono text-[12px] text-ok" title={finding.fixed ?? ""}>{finding.fixed ?? ""}</span>
      <span className="truncate text-ink-2" title={finding.summary}>{finding.summary}</span>
    </div>
  );
}

