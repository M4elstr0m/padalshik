use std::{fs, io, path::Path, process::Command};

const MAX_DEPTH: usize = 24;

pub fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let output = Command::new(program)
        .args(args)
        .env("LC_ALL", "C")
        .output()
        .map_err(|error| format!("{program}: {error}"))?;
    if !output.status.success() {
        return Err(format!("{program}: exited with {}", output.status));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub fn output(program: &str, args: &[&str]) -> String {
    let output = Command::new(program).args(args).env("LC_ALL", "C").output();
    output.map_or_else(
        |_| String::new(),
        |output| String::from_utf8_lossy(&output.stdout).into_owned(),
    )
}

pub fn process_maps() -> String {
    let mut all = String::new();
    for entry in fs::read_dir("/proc").into_iter().flatten().flatten() {
        let path = entry.path().join("maps");
        let text = fs::read_to_string(&path).unwrap_or_default();
        for line in text.lines() {
            all.push_str(&format!("{}:{line}\n", path.display()));
        }
    }
    all
}

pub fn read(path: &str) -> Result<String, String> {
    fs::read_to_string(path).map_err(|error| format!("{path}: {error}"))
}

pub fn list(directory: &str) -> Result<Vec<String>, String> {
    match fs::read_dir(directory) {
        Ok(entries) => Ok(entries
            .flatten()
            .map(|entry| entry.file_name().to_string_lossy().into_owned())
            .collect()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("{directory}: {error}")),
    }
}

pub fn files(directory: &str, name: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    walk(Path::new(directory), name, 0, &mut found);
    found
}

fn walk(directory: &Path, name: &str, depth: usize, found: &mut Vec<(String, String)>) {
    for entry in fs::read_dir(directory).into_iter().flatten().flatten() {
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() && depth < MAX_DEPTH {
            walk(&entry.path(), name, depth + 1, found);
        } else if kind.is_file() && entry.file_name() == name {
            let path = entry.path().to_string_lossy().replace('\\', "/");
            if let Ok(text) = fs::read_to_string(entry.path()) {
                found.push((path, text));
            }
        }
    }
}
