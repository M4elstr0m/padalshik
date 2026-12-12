import { useState } from "react";

const REASON = {
  unrecorded: "No NVD record",
  "no-comparable-version": "Version cannot be compared",
  "no-database": "No NVD database, run `padalshik update-db`",
};
const FIRST = 200;

function Group({ title, note, items, render }) {
  const [all, setAll] = useState(false);
  if (items.length === 0) return null;
  return (
    <section className="space-y-2">
      <h3 className="text-[11px] font-medium uppercase tracking-wider text-faint">
        {title} <span className="tabular-nums">{items.length}</span>
      </h3>
      {note && <p className="text-xs text-muted">{note}</p>}
      <ul className="divide-y divide-line/60 rounded-md border border-line">
        {(all ? items : items.slice(0, FIRST)).map((item, index) => (
          <li key={index} className="px-3 py-1.5 font-mono text-[12px]">{render(item)}</li>
        ))}
      </ul>
      {!all && items.length > FIRST && (
        <button type="button" onClick={() => setAll(true)} className="text-xs text-accent hover:underline">
          Show all {items.length}
        </button>
      )}
    </section>
  );
}

export function Coverage({ report, query }) {
  const needle = query.trim().toLowerCase();
  const matching = (text) => !needle || text.toLowerCase().includes(needle);
  const warnings = report.warnings.filter(matching);
  const unmatched = report.unmatched.filter(({ item }) => matching(item));
  const tracker = report.tracker_only.filter(matching);
  const unrecorded = report.no_record.filter(matching);
  const nothing = !warnings.length && !unmatched.length && !tracker.length && !unrecorded.length;
  return (
    <div className="min-h-0 flex-1 space-y-6 overflow-y-auto p-4">
      <p className="max-w-2xl text-xs text-muted">
        Everything the scan could not check, so a clean table is never mistaken for a clean host.
      </p>
      <Group title="Warnings" items={warnings} render={(text) => <span className="font-sans text-high">{text}</span>} />
      <Group
        title="Not checked"
        note="No source could compare these. They are not reported as safe."
        items={unmatched}
        render={({ item, reason }) => (
          <span className="flex justify-between gap-4">
            <span className="truncate">{item}</span>
            <span className="shrink-0 font-sans text-muted">{REASON[reason] ?? reason}</span>
          </span>
        )}
      />
      <Group title="Checked by a distribution tracker only" items={tracker} render={(item) => item} />
      {nothing && <p className="text-muted">Nothing here matches “{query}”.</p>}
      <Group title="No public record anywhere" items={unrecorded} render={(item) => item} />
    </div>
  );
}
