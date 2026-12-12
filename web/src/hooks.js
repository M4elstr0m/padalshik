import { useCallback, useEffect, useState } from "react";
import { getReport, getStatus, startScan } from "./lib/api.js";
import { prepare } from "./lib/model.js";

const POLL_MS = 700;

export function useScan() {
  const [status, setStatus] = useState(null);
  const [report, setReport] = useState(null);
  const [problem, setProblem] = useState(null);
  const running = status?.phase === "running";

  const loadReport = useCallback(async () => {
    try {
      setReport(prepare(await getReport()));
    } catch (error) {
      if (error.status !== 404) setProblem(error);
    }
  }, []);

  useEffect(() => {
    let cancelled = false;
    getStatus()
      .then((first) => {
        if (cancelled) return;
        setStatus(first);
        if (first.has_report) loadReport();
      })
      .catch(setProblem);
    return () => {
      cancelled = true;
    };
  }, [loadReport]);

  useEffect(() => {
    if (!running) return undefined;
    const timer = setInterval(async () => {
      try {
        const next = await getStatus();
        setStatus(next);
        if (next.phase !== "running" && next.has_report) loadReport();
      } catch (error) {
        setProblem(error);
      }
    }, POLL_MS);
    return () => clearInterval(timer);
  }, [running, loadReport]);

  const start = useCallback(async (target) => {
    await startScan(target);
    setStatus(await getStatus());
  }, []);

  return { status, report, problem, start };
}

export function useKeys(handlers) {
  useEffect(() => {
    const onKey = (event) => {
      const typing = /^(INPUT|TEXTAREA)$/.test(event.target.tagName);
      handlers[event.key]?.(event, typing);
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [handlers]);
}

const THEME_KEY = "padalshik-theme";

export function useTheme() {
  const [light, setLight] = useState(() => {
    try {
      return localStorage.getItem(THEME_KEY) === "light";
    } catch {
      return false;
    }
  });
  useEffect(() => {
    document.documentElement.dataset.theme = light ? "light" : "dark";
    try {
      localStorage.setItem(THEME_KEY, light ? "light" : "dark");
    } catch {}
  }, [light]);
  return [light, () => setLight((current) => !current)];
}
