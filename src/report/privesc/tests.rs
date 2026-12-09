use super::*;

fn local(cve: &str, kev: bool, epss: f64) -> Finding {
    Finding {
        cve: cve.to_owned(),
        kev,
        epss: Some(epss),
        cvss: Some(7.8),
        vector: Some("CVSS:3.1/AV:L/AC:L/PR:L/UI:N/S:U/C:H/I:H/A:H".to_owned()),
        ..Finding::default()
    }
}

#[test]
fn ranks_known_exploited_then_public_exploits_then_epss() {
    let mut exploited = local("CVE-3", true, 0.1);
    exploited.exploit_stars = Some(1);
    let mut public = local("CVE-2", false, 0.2);
    public.exploit = Some("github.com/x/y".to_owned());
    let likely = local("CVE-1", false, 0.9);
    let findings = [likely, public, exploited];
    let order: Vec<&str> = rank(&findings).iter().map(|f| f.cve.as_str()).collect();
    assert_eq!(order, ["CVE-3", "CVE-2", "CVE-1"]);
}

#[test]
fn keeps_only_local_escalations() {
    let mut remote = local("CVE-R", true, 1.0);
    remote.vector = Some("CVSS:3.1/AV:N/AC:L/PR:N/UI:N/S:U/C:H/I:H/A:H".to_owned());
    let mut interactive = local("CVE-U", true, 1.0);
    interactive.vector = Some("CVSS:3.1/AV:L/AC:L/PR:L/UI:R/S:U/C:H/I:H/A:H".to_owned());
    let mut named = Finding {
        cve: "CVE-N".to_owned(),
        kind: "priv esc",
        ..Finding::default()
    };
    assert_eq!(rank(&[remote, interactive, named.clone()]).len(), 1);
    named.ruled_out = Some("n/a".to_owned());
    assert!(rank(&[named]).is_empty());
}

#[test]
fn lists_a_cve_once() {
    let findings = [local("CVE-1", false, 0.5), local("CVE-1", false, 0.5)];
    assert_eq!(rank(&findings).len(), 1);
}
