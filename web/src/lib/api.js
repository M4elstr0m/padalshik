const KEY = "padalshik-token";

export class ApiError extends Error {
  constructor(status, message) {
    super(message);
    this.status = status;
  }
}

function readToken() {
  const fresh = location.hash.slice(1);
  if (fresh) {
    sessionStorage.setItem(KEY, fresh);
    history.replaceState(null, "", location.pathname + location.search);
  }
  return sessionStorage.getItem(KEY);
}

export const token = readToken();

window.addEventListener("hashchange", () => {
  if (location.hash.length > 1) {
    readToken();
    location.reload();
  }
});

async function call(path, init = {}) {
  const headers = { "X-Padalshik-Token": token ?? "" };
  if (init.body) headers["Content-Type"] = "application/json";
  const response = await fetch(path, { ...init, headers, cache: "no-store" });
  const body = await response.json().catch(() => ({}));
  if (!response.ok) throw new ApiError(response.status, body.error ?? response.statusText);
  return body;
}

export const getStatus = () => call("/api/status");
export const getReport = () => call("/api/report");
export const startScan = (target) =>
  call("/api/scan", { method: "POST", body: JSON.stringify({ target: target || null }) });
