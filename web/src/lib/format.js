export const score = (value) => (value == null ? "–" : value.toFixed(1));

export function percent(value) {
  if (value == null) return "–";
  const scaled = value * 100;
  return `${scaled.toFixed(scaled < 1 ? 2 : 1)}%`;
}

export function daysSince(date) {
  const then = Date.parse(date);
  return Number.isNaN(then) ? null : Math.max(0, Math.floor((Date.now() - then) / 86_400_000));
}

export const clock = (seconds) =>
  new Date(seconds * 1000).toLocaleTimeString([], { hour: "2-digit", minute: "2-digit" });
