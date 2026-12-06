use super::Host;

#[derive(Default)]
pub struct Roots {
    pub python: Vec<String>,
    pub node: Vec<String>,
    pub cargo: Vec<String>,
    pub go_bin: Vec<String>,
}

pub fn roots(host: &Host, warnings: &mut Vec<String>) -> Roots {
    let mut roots = Roots::default();
    roots.go_bin.push("/usr/bin".to_owned());
    roots.go_bin.push("/usr/local/bin".to_owned());
    let mut prefixes = vec!["/usr/local/lib", "/opt/homebrew/lib"];
    if host.exists("/var/lib/pacman/local") {
        prefixes.push("/usr/lib");
    }
    for prefix in prefixes {
        for python in children(host, prefix, "python") {
            roots.python.push(format!("{python}/site-packages"));
            roots.python.push(format!("{python}/dist-packages"));
        }
        roots.node.push(format!("{prefix}/node_modules"));
    }
    for home in homes(host) {
        if host.list(&home).is_err() {
            warnings.push(format!("{home}: not readable, its apps are NOT checked"));
            continue;
        }
        for python in children(host, &format!("{home}/.local/lib"), "python") {
            roots.python.push(format!("{python}/site-packages"));
        }
        for venv in children(host, &format!("{home}/.local/share/pipx/venvs"), "") {
            for python in children(host, &format!("{venv}/lib"), "python") {
                roots.python.push(format!("{python}/site-packages"));
            }
        }
        let windows = format!("{home}/AppData/Local/Programs/Python");
        for python in children(host, &windows, "Python") {
            roots.python.push(format!("{python}/Lib/site-packages"));
        }
        roots
            .node
            .push(format!("{home}/.npm-global/lib/node_modules"));
        roots
            .node
            .push(format!("{home}/AppData/Roaming/npm/node_modules"));
        roots.cargo.push(format!("{home}/.cargo/.crates.toml"));
        roots.go_bin.push(format!("{home}/go/bin"));
        roots.go_bin.push(format!("{home}/.local/bin"));
    }
    roots
}

fn homes(host: &Host) -> Vec<String> {
    let mut homes = vec!["/root".to_owned()];
    for parent in ["/home", "/Users", "C:/Users"] {
        homes.extend(children(host, parent, ""));
    }
    homes.retain(|home| host.exists(home));
    homes
}

fn children(host: &Host, parent: &str, prefix: &str) -> Vec<String> {
    let names = host.list(parent).unwrap_or_default();
    names
        .iter()
        .filter(|name| name.starts_with(prefix))
        .map(|name| format!("{parent}/{name}"))
        .collect()
}
