import { SEVERITIES } from "./severity.js";

export const EMPTY_FILTERS = {
  query: "",
  severities: [],
  kev: false,
  fixable: false,
  exploit: false,
  uncertain: false,
  patched: false,
  minor: false,
  ruledOut: false,
};

export function prepare(report) {
  report.findings.forEach((finding, index) => {
    finding.index = index;
    const words = [finding.cve, finding.package, finding.installed, finding.fixed, finding.summary];
    words.push(finding.advisory, finding.weaknesses, finding.kind, ...finding.locations);
    finding.haystack = words.filter(Boolean).join("\n").toLowerCase();
  });
  return report;
}

const isMinor = (finding) => finding.minor && !finding.kev && !finding.fixed;

function visible(finding, filters, tokens) {
  if (finding.ruled_out && !filters.ruledOut) return false;
  if (finding.patch === "patched" && !finding.ruled_out && !filters.patched) return false;
  const open = !finding.ruled_out && finding.patch !== "patched";
  if (open && isMinor(finding) && !filters.minor) return false;
  if (open && finding.weak && !filters.uncertain) return false;
  if (filters.severities.length && !filters.severities.includes(finding.severity)) return false;
  if (filters.kev && !finding.kev) return false;
  if (filters.fixable && !finding.fixed) return false;
  if (filters.exploit && !finding.exploit) return false;
  return tokens.every((token) => finding.haystack.includes(token));
}

const words = (query) => query.toLowerCase().split(/\s+/).filter(Boolean);

export function filterFindings(findings, filters) {
  const tokens = words(filters.query);
  return findings.filter((finding) => visible(finding, filters, tokens));
}

/** Per-severity counts under every filter except the severity one itself. */
export function severityCounts(findings, filters) {
  const tokens = words(filters.query);
  const rest = { ...filters, severities: [] };
  const counts = Object.fromEntries(SEVERITIES.map((severity) => [severity.id, 0]));
  for (const finding of findings) {
    if (visible(finding, rest, tokens)) counts[finding.severity] += 1;
  }
  return counts;
}

/** What each "include" switch would add, in the order the filters apply them. */
export function hiddenCounts(findings) {
  const counts = { ruledOut: 0, patched: 0, minor: 0, uncertain: 0 };
  for (const finding of findings) {
    if (finding.ruled_out) counts.ruledOut += 1;
    else if (finding.patch === "patched") counts.patched += 1;
    else if (isMinor(finding)) counts.minor += 1;
    else if (finding.weak) counts.uncertain += 1;
  }
  return counts;
}

const SORT_KEYS = {
  cve: (finding) => finding.cve,
  cvss: (finding) => finding.cvss ?? -1,
  epss: (finding) => finding.epss ?? -1,
  kev: (finding) => Number(finding.kev),
  package: (finding) => finding.package.toLowerCase(),
  type: (finding) => finding.kind,
  poc: (finding) => finding.exploit_stars ?? -1,
  fix: (finding) => Number(Boolean(finding.fixed)),
};

export function sortFindings(findings, sort) {
  const key = SORT_KEYS[sort.key];
  if (!key) return findings;
  const direction = sort.descending ? -1 : 1;
  return [...findings].sort((a, b) => {
    const [x, y] = [key(a), key(b)];
    const order = x < y ? -1 : x > y ? 1 : 0;
    return order * direction || a.index - b.index;
  });
}
