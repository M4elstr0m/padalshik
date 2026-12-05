use std::{
    fs,
    path::{Path, PathBuf},
};

#[derive(Default)]
pub struct Roots {
    pub python: Vec<PathBuf>,
    pub node: Vec<PathBuf>,
    pub cargo: Vec<PathBuf>,
}

pub fn roots(warnings: &mut Vec<String>) -> Roots {
    let mut roots = Roots::default();
    let mut prefixes = vec!["/usr/local/lib", "/opt/homebrew/lib"];
    if Path::new("/var/lib/pacman/local").exists() {
        prefixes.push("/usr/lib");
    }
    for prefix in prefixes {
        for python in children(Path::new(prefix), "python") {
            roots.python.push(python.join("site-packages"));
            roots.python.push(python.join("dist-packages"));
        }
        roots.node.push(Path::new(prefix).join("node_modules"));
    }
    for home in homes() {
        if fs::read_dir(&home).is_err() {
            let note = format!("{}: not readable, its apps are NOT checked", home.display());
            warnings.push(note);
            continue;
        }
        for python in children(&home.join(".local/lib"), "python") {
            roots.python.push(python.join("site-packages"));
        }
        for venv in children(&home.join(".local/share/pipx/venvs"), "") {
            for python in children(&venv.join("lib"), "python") {
                roots.python.push(python.join("site-packages"));
            }
        }
        for python in children(&home.join("AppData/Local/Programs/Python"), "Python") {
            roots.python.push(python.join("Lib/site-packages"));
        }
        roots.node.push(home.join(".npm-global/lib/node_modules"));
        roots
            .node
            .push(home.join("AppData/Roaming/npm/node_modules"));
        roots.cargo.push(home.join(".cargo/.crates.toml"));
    }
    roots
}

fn homes() -> Vec<PathBuf> {
    let mut homes = vec![PathBuf::from("/root")];
    for parent in ["/home", "/Users", r"C:\Users"] {
        homes.extend(children(Path::new(parent), ""));
    }
    homes.retain(|home| home.is_dir());
    homes
}

fn children(parent: &Path, prefix: &str) -> Vec<PathBuf> {
    let entries = fs::read_dir(parent).into_iter().flatten().flatten();
    entries
        .filter(|entry| entry.file_name().to_string_lossy().starts_with(prefix))
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}
