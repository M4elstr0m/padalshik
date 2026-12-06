import { useState } from "react";
import { clock } from "../lib/format.js";

function Progress({ status }) {
  const { stage, current, total, found } = status;
  const known = total > 0;
  const bar = known ? "transition-[width]" : "w-full animate-pulse";
  return (
    <div className="mt-3 space-y-1.5" role="status">
      <div className="h-1 overflow-hidden rounded-full bg-line">
        <div
          className={`h-full bg-accent ${bar}`}
          style={known ? { width: `${Math.min(100, (current / total) * 100)}%` } : undefined}
        />
      </div>
      <p className="truncate text-xs text-ink-2" title={stage}>
        {stage}
        {known && ` · ${current}/${total}`}
      </p>
      <p className="text-xs text-muted">
        <span className="tabular-nums text-ink">{found}</span> CVE found so far
      </p>
    </div>
  );
}

export function ScanPanel({ status, onStart }) {
  const [target, setTarget] = useState("");
  const [refused, setRefused] = useState(null);
  const running = status?.phase === "running";

  const submit = async (event) => {
    event.preventDefault();
    setRefused(null);
    try {
      await onStart(target.trim());
    } catch (error) {
      setRefused(error.message);
    }
  };

  return (
    <div>
      <form onSubmit={submit} className="space-y-2">
        <input
          value={target}
          onChange={(event) => setTarget(event.target.value)}
          disabled={running}
          spellCheck={false}
          placeholder="This machine, or user@host (ssh)"
          aria-label="Scan target"
          className="h-8 w-full rounded-md border border-line bg-bg px-2.5 text-ink placeholder:text-faint focus:border-accent focus:outline-none disabled:opacity-50"
        />
        <button
          type="submit"
          disabled={running}
          className="h-8 w-full rounded-md bg-accent font-medium text-white hover:brightness-110 disabled:opacity-50"
        >
          {running ? "Scanning…" : "Start scan"}
        </button>
      </form>
      {running && <Progress status={status} />}
      {status?.phase === "done" && (
        <p className="mt-2 text-xs text-muted">
          Finished {clock(status.finished_at)} · {status.target}
        </p>
      )}
      {(refused || status?.phase === "failed") && (
        <p className="mt-2 text-xs text-crit">{refused ?? status.error}</p>
      )}
    </div>
  );
}
