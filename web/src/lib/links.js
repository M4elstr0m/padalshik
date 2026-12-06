const CVE = /^CVE-\d{4}-\d{4,}$/;
const GHSA = /^GHSA(-[a-z0-9]{4}){3}$/i;
const GO_VULN = /^GO-\d{4}-\d+$/;
const GITHUB_REPO = /^github\.com\/[\w.-]+\/[\w.-]+$/;

export function linksFor(finding) {
  const { cve, kev, exploit } = finding;
  const links = [];
  if (CVE.test(cve)) {
    links.push({ id: "nvd", label: "NVD", href: `https://nvd.nist.gov/vuln/detail/${cve}` });
    links.push({ id: "poc", label: "PoC index", href: `https://pocindex.io/${cve}` });
    links.push({ id: "cve", label: "CVE.org", href: `https://www.cve.org/CVERecord?id=${cve}` });
  }
  if (GHSA.test(cve)) {
    links.push({ id: "ghsa", label: "GitHub advisory", href: `https://github.com/advisories/${cve}` });
  }
  if (GO_VULN.test(cve)) {
    links.push({ id: "govuln", label: "Go vulnerability database", href: `https://pkg.go.dev/vuln/${cve}` });
  }
  if (CVE.test(cve) || GHSA.test(cve) || GO_VULN.test(cve)) {
    links.push({ id: "osv", label: "OSV", href: `https://osv.dev/vulnerability/${cve}` });
  }
  if (kev && CVE.test(cve)) {
    const search = `https://www.cisa.gov/known-exploited-vulnerabilities-catalog?search_api_fulltext=${cve}`;
    links.push({ id: "kev", label: "CISA KEV", href: search });
  }
  if (exploit && GITHUB_REPO.test(exploit)) {
    links.push({ id: "exploit", label: "Exploit repo", href: `https://${exploit}` });
  }
  return links;
}
