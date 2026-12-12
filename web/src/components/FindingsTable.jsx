import { useCallback, useEffect, useRef, useState } from "react";
import { COLUMNS, ROW, Row, TEMPLATE } from "./Row.jsx";

const OVERSCAN = 8;

export function FindingsTable({ findings, selected, onSelect, sort, onSort }) {
  const ref = useRef(null);
  const [view, setView] = useState({ top: 0, height: 600 });

  useEffect(() => {
    const element = ref.current;
    const measure = () => setView((current) => ({ ...current, height: element.clientHeight }));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(element);
    return () => observer.disconnect();
  }, []);

  useEffect(() => {
    ref.current.scrollTop = 0;
  }, [findings]);

  const onScroll = useCallback((event) => {
    const top = event.currentTarget.scrollTop;
    setView((current) => (current.top === top ? current : { ...current, top }));
  }, []);

  const first = Math.max(0, Math.floor(view.top / ROW) - OVERSCAN);
  const last = Math.min(findings.length, Math.ceil((view.top + view.height) / ROW) + OVERSCAN);

  return (
    <div ref={ref} onScroll={onScroll} role="table" className="relative min-h-0 flex-1 overflow-auto">
      <div className="min-w-[1500px]">
        <div
          role="row"
          className="sticky top-0 z-10 grid h-8 items-center gap-x-3 border-b border-line bg-bg px-4 text-xs text-muted"
          style={{ gridTemplateColumns: TEMPLATE }}
        >
          {COLUMNS.map(({ id, label, sort: sortable }) => (
            <span key={id} role="columnheader" aria-sort={sort.key === id ? (sort.descending ? "descending" : "ascending") : "none"}>
              {sortable ? (
                <button type="button" onClick={() => onSort(id)} className="hover:text-ink">
                  {label}
                  {sort.key === id && (sort.descending ? " ↓" : " ↑")}
                </button>
              ) : (
                label
              )}
            </span>
          ))}
        </div>
        <div className="relative" style={{ height: findings.length * ROW }}>
          {findings.slice(first, last).map((finding, offset) => (
            <Row
              key={finding.index}
              finding={finding}
              top={(first + offset) * ROW}
              selected={selected === finding}
              onSelect={onSelect}
            />
          ))}
        </div>
      </div>
      {findings.length === 0 && (
        <p className="absolute inset-x-0 top-24 text-center text-muted">Nothing matches these filters.</p>
      )}
    </div>
  );
}
