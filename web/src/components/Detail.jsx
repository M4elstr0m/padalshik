import { daysSince, percent, score } from "../lib/format.js";
import { linksFor } from "../lib/links.js";
import { EXPOSURE, SEVERITY } from "../lib/severity.js";
import { KevChip, SeverityChip } from "./Chips.jsx";
import { Close, External } from "./Icons.jsx";

const MATCH = {
  advisory: "A distribution, GitHub or OSV advisory names this version",
  vendor: "Product and vendor both corroborated",
  "name-only": "Matched on the product name alone, may be an unrelated product",
};

function Fact({ label, children }) {
  return (
    <div className="grid grid-cols-[96px_1fr] gap-3 py-1.5">
      <dt className="text-muted">{label}</dt>
      <dd className="min-w-0 break-words text-ink">{children}</dd>
    </div>
  );
}

export function Detail({ finding, onClose }) {
  const age = finding.known_since ? daysSince(finding.known_since) : null;
  const match = finding.all_versions ? "The record gives no usable version bounds" : MATCH[finding.confidence];
  return (
    <aside className="fixed inset-y-0 right-0 z-20 flex w-[440px] max-w-full flex-col border-l border-line bg-panel shadow-2xl xl:static xl:z-auto xl:shrink-0 xl:shadow-none">
      <div className="flex items-start justify-between gap-3 border-b border-line p-4">
        <div className="min-w-0 space-y-2">
          <h2 className="break-all font-mono text-[15px] font-semibold">{finding.cve}</h2>
          <div className="flex items-center gap-1.5">
            <SeverityChip severity={finding.severity} />
            {finding.kev && <KevChip />}
            {finding.new && <span className="text-xs text-accent">new since last scan</span>}
          </div>
        </div>
        <button type="button" onClick={onClose} aria-label="Close" className="rounded p-1 text-muted hover:bg-hover hover:text-ink">
          <Close />
        </button>
      </div>
      <div className="min-h-0 flex-1 space-y-4 overflow-y-auto p-4">
        <p className="text-ink-2">{finding.summary || "No summary recorded."}</p>
        {finding.ruled_out && <p className="rounded-md bg-ok/10 p-2.5 text-ok">Ruled out: {finding.ruled_out}</p>}
        <div className="flex flex-wrap gap-2">
          {linksFor(finding).map(({ id, label, href }) => (
            <a key={id} href={href} target="_blank" rel="noopener noreferrer" className="inline-flex h-7 items-center gap-1.5 rounded-md border border-line px-2.5 text-xs text-ink-2 hover:bg-hover hover:text-ink">
              {label}
              <External width={11} height={11} />
            </a>
          ))}
        </div>
        <dl className="divide-y divide-line/60">
          <Fact label="CVSS"><span className={SEVERITY[finding.severity].text}>{score(finding.cvss)}</span>{finding.vector && <div className="mt-0.5 break-all font-mono text-[11px] text-muted">{finding.vector}</div>}</Fact>
          <Fact label="EPSS">{percent(finding.epss)} chance of exploitation in the next 30 days</Fact>
          <Fact label="Package">{finding.package}</Fact>
          <Fact label="Installed"><span className="font-mono text-[12px]">{finding.installed}</span></Fact>
          <Fact label="Fixed in">{finding.fixed ? <span className="font-mono text-[12px] text-ok">{finding.fixed}</span> : <span className="text-high">No fixed version listed</span>}</Fact>
          <Fact label="Exposure"><span className={EXPOSURE[finding.exposure]}>{finding.exposure}</span>, reachable: {finding.reach}</Fact>
          {finding.kind !== "unknown" && <Fact label="Flaw type">{finding.kind}</Fact>}
          {finding.weaknesses && <Fact label="Weakness">{finding.weaknesses}</Fact>}
          <Fact label="Match">{match}</Fact>
          {finding.condition && <Fact label="Condition">{finding.condition}</Fact>}
          {finding.known_since && <Fact label="Known since">{finding.known_since.slice(0, 10)}{age != null && ` (${age} days)`}</Fact>}
        </dl>
        {finding.locations.length > 0 && (
          <section className="space-y-2">
            <h3 className="text-[11px] font-medium uppercase tracking-wider text-faint">Found inside</h3>
            <ul className="space-y-1">
              {finding.locations.map((path) => (
                <li key={path} className="break-all rounded bg-bg px-2 py-1 font-mono text-[12px]">{path}</li>
              ))}
            </ul>
            <p className="text-xs text-muted">A module compiled into a binary only updates when that binary is rebuilt.</p>
          </section>
        )}
      </div>
    </aside>
  );
}
