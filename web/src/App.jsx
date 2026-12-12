import { useDeferredValue, useEffect, useMemo, useRef, useState } from "react";
import { Coverage } from "./components/Coverage.jsx";
import { Detail } from "./components/Detail.jsx";
import { FindingsTable } from "./components/FindingsTable.jsx";
import { Sidebar } from "./components/Sidebar.jsx";
import { Toolbar } from "./components/Toolbar.jsx";
import { useKeys, useScan, useTheme } from "./hooks.js";
import { token } from "./lib/api.js";
import { EMPTY_FILTERS, filterFindings, hiddenCounts, severityCounts, sortFindings } from "./lib/model.js";

function Notice({ title, children }) {
  return (
    <div className="flex h-full items-center justify-center p-6">
      <div className="max-w-md space-y-2 rounded-lg border border-line bg-panel p-5">
        <h1 className="text-[15px] font-semibold">{title}</h1>
        <p className="text-ink-2">{children}</p>
      </div>
    </div>
  );
}

function lockedMessage(problem) {
  if (!token) return "Open the link printed by `padalshik server`: it carries the access token.";
  if (problem?.status === 401) return "This tab's token is stale, the server was restarted. Open the new link from the terminal.";
  if (problem) return `Cannot reach the server: ${problem.message}`;
  return null;
}

const nextSort = (current, key) => {
  if (current.key !== key) return { key, descending: !["cve", "package", "type"].includes(key) };
  return current.descending ? { key, descending: false } : { key: null, descending: true };
};

export function App() {
  const { status, report, problem, start } = useScan();
  const [light, toggleTheme] = useTheme();
  const [filters, setFilters] = useState(EMPTY_FILTERS);
  const [tab, setTab] = useState("findings");
  const [sort, setSort] = useState({ key: null, descending: true });
  const [selected, setSelected] = useState(null);
  const searchRef = useRef(null);
  const deferred = useDeferredValue(filters);
  const findings = report?.findings;

  const rows = useMemo(
    () => (findings ? sortFindings(filterFindings(findings, deferred), sort) : []),
    [findings, deferred, sort],
  );
  const counts = useMemo(() => (findings ? severityCounts(findings, deferred) : {}), [findings, deferred]);
  const hidden = useMemo(() => (findings ? hiddenCounts(findings) : {}), [findings]);

  useEffect(() => setSelected(null), [report]);
  const keys = useMemo(
    () => ({
      "/": (event, typing) => {
        if (typing) return;
        event.preventDefault();
        searchRef.current?.focus();
      },
      Escape: (_, typing) => (typing ? searchRef.current?.blur() : setSelected(null)),
    }),
    [],
  );
  useKeys(keys);

  const locked = lockedMessage(problem);
  if (locked) return <Notice title="padalshik">{locked}</Notice>;
  if (!status) return null;

  const gaps = report ? report.warnings.length + report.unmatched.length : 0;
  const summary = tab === "findings" ? `${rows.length} shown` : "";
  return (
    <div className="flex h-full">
      <Sidebar
        status={status}
        onStart={start}
        report={report}
        filters={filters}
        setFilters={setFilters}
        counts={counts}
        hidden={hidden}
        light={light}
        onToggleTheme={toggleTheme}
      />
      <main className="flex min-w-0 flex-1 flex-col">
        {report ? (
          <>
            <Toolbar
              query={filters.query}
              onQuery={(query) => setFilters((current) => ({ ...current, query }))}
              searchRef={searchRef}
              tab={tab}
              onTab={setTab}
              summary={summary}
              gaps={gaps}
            />
            {tab === "findings" ? (
              <FindingsTable
                findings={rows}
                selected={selected}
                onSelect={setSelected}
                sort={sort}
                onSort={(key) => setSort((current) => nextSort(current, key))}
              />
            ) : (
              <Coverage report={report} query={filters.query} />
            )}
          </>
        ) : (
          <Notice title={status.phase === "running" ? "Scanning…" : "No scan yet"}>
            {status.phase === "running"
              ? "Findings appear here when the scan finishes."
              : "Start a scan from the sidebar to list the CVEs affecting this machine."}
          </Notice>
        )}
      </main>
      {selected && tab === "findings" && <Detail finding={selected} onClose={() => setSelected(null)} />}
    </div>
  );
}
