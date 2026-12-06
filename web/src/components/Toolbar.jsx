import { Search } from "./Icons.jsx";

const TABS = [
  { id: "findings", label: "Findings" },
  { id: "coverage", label: "Coverage" },
];

export function Toolbar({ query, onQuery, searchRef, tab, onTab, summary, gaps }) {
  return (
    <header className="flex items-center gap-3 border-b border-line px-4 py-2.5">
      <div className="relative max-w-xl flex-1">
        <Search className="absolute left-2.5 top-1/2 -translate-y-1/2 text-faint" />
        <input
          ref={searchRef}
          value={query}
          onChange={(event) => onQuery(event.target.value)}
          spellCheck={false}
          placeholder="Search CVE, package, version, path, summary…"
          aria-label="Search findings"
          className="h-8 w-full rounded-md border border-line bg-bg pl-8 pr-8 text-ink placeholder:text-faint focus:border-accent focus:outline-none"
        />
        <kbd className="absolute right-2 top-1/2 -translate-y-1/2 rounded border border-line px-1 text-[10px] text-faint">/</kbd>
      </div>
      <div role="tablist" className="flex rounded-md border border-line p-0.5">
        {TABS.map(({ id, label }) => (
          <button
            key={id}
            type="button"
            role="tab"
            aria-selected={tab === id}
            onClick={() => onTab(id)}
            className={`h-6 rounded px-2.5 text-xs ${tab === id ? "bg-hover text-ink" : "text-muted hover:text-ink-2"}`}
          >
            {label}
            {id === "coverage" && gaps > 0 && <span className="ml-1.5 tabular-nums text-high">{gaps}</span>}
          </button>
        ))}
      </div>
      <span className="ml-auto text-xs tabular-nums text-muted">{summary}</span>
    </header>
  );
}
