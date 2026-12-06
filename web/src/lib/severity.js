export const SEVERITIES = [
  { id: "critical", label: "Critical", text: "text-crit", chip: "bg-crit/15 text-crit", dot: "bg-crit" },
  { id: "high", label: "High", text: "text-high", chip: "bg-high/15 text-high", dot: "bg-high" },
  { id: "medium", label: "Medium", text: "text-med", chip: "bg-med/15 text-med", dot: "bg-med" },
  { id: "low", label: "Low", text: "text-low", chip: "bg-low/15 text-low", dot: "bg-low" },
  { id: "unscored", label: "Unscored", text: "text-muted", chip: "bg-muted/15 text-muted", dot: "bg-muted" },
];

export const SEVERITY = Object.fromEntries(SEVERITIES.map((severity) => [severity.id, severity]));

export const EXPOSURE = {
  network: "text-crit",
  running: "text-high",
  idle: "text-muted",
  unknown: "text-faint",
};
