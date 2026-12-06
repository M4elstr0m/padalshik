import { percent, score } from "../lib/format.js";
import { linksFor } from "../lib/links.js";
import { EXPOSURE, SEVERITY } from "../lib/severity.js";
import { KevChip, SeverityChip } from "./Chips.jsx";

export const ROW = 34;

export const COLUMNS = [
  { id: "severity", label: "Severity", width: "88px" },
  { id: "cve", label: "CVE", width: "148px", sort: true },
  { id: "cvss", label: "CVSS", width: "52px", sort: true },
  { id: "epss", label: "EPSS", width: "62px", sort: true },
  { id: "kev", label: "KEV", width: "48px", sort: true },
  { id: "package", label: "Package", width: "minmax(180px, 1.5fr)", sort: true },
  { id: "installed", label: "Installed", width: "minmax(90px, 0.8fr)" },
  { id: "fixed", label: "Fixed in", width: "minmax(90px, 0.8fr)" },
  { id: "exposure", label: "Exposure", width: "80px" },
  { id: "reach", label: "Reach", width: "64px" },
  { id: "links", label: "Links", width: "148px" },
];
export const TEMPLATE = COLUMNS.map((column) => column.width).join(" ");

const stop = (event) => event.stopPropagation();
const external = { target: "_blank", rel: "noopener noreferrer", onClick: stop };

const SHORT = { nvd: "NVD", poc: "PoC", ghsa: "GHSA", govuln: "Go", osv: "OSV" };

function Links({ links, stars }) {
  const shown = links.filter(({ id }) => id in SHORT).slice(0, 2);
  const exploit = links.find(({ id }) => id === "exploit");
  return (
    <span className="flex items-center gap-2.5">
      {shown.map(({ id, href }) => (
        <a key={id} href={href} {...external} className="text-muted hover:text-accent">
          {SHORT[id]}
        </a>
      ))}
      {exploit && (
        <a href={exploit.href} {...external} className="text-kev hover:underline" title={exploit.href} aria-label="Exploit repository">
          ★{stars ?? ""}
        </a>
      )}
    </span>
  );
}

export function Row({ finding, selected, onSelect, top }) {
  const dim = finding.weak || finding.ruled_out || finding.patch === "patched";
  const links = linksFor(finding);
  const nvd = links.find(({ id }) => id === "nvd");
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
        {nvd ? <a href={nvd.href} {...external} className="hover:text-accent">{finding.cve}</a> : finding.cve}
      </span>
      <span className={`tabular-nums ${SEVERITY[finding.severity].text}`}>{score(finding.cvss)}</span>
      <span className="tabular-nums text-ink-2">{percent(finding.epss)}</span>
      <span>{finding.kev && <KevChip />}</span>
      <span className="truncate font-medium" title={finding.package}>{finding.package}</span>
      <span className="truncate font-mono text-[12px] text-ink-2" title={finding.installed}>{finding.installed}</span>
      <span className="truncate font-mono text-[12px] text-ok" title={finding.fixed ?? ""}>{finding.fixed ?? <span className="text-faint">–</span>}</span>
      <span className={EXPOSURE[finding.exposure]}>{finding.exposure}</span>
      <span className="text-ink-2">{finding.reach}</span>
      <Links links={links} stars={finding.exploit_stars} />
    </div>
  );
}

