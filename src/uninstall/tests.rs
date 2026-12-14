use super::plan::*;
use std::{fs, path::Path};

#[test]
fn only_the_exact_installer_line_is_removed() {
    let line = path_line(Path::new("/home/me/.local/bin"));
    let text = format!("alias ll=ls\n\n{line}\nexport PATH=\"/other:$PATH\"\n");
    assert!(has_line(&text, &line));
    assert_eq!(
        without_line(&text, &line),
        "alias ll=ls\n\nexport PATH=\"/other:$PATH\"\n"
    );
    assert!(!has_line(
        "export PATH=\"/home/me/.local/bin2:$PATH\"\n",
        &line
    ));
}

#[test]
fn the_plan_lists_only_what_exists() {
    let root = std::env::temp_dir().join(format!("padalshik-plan-{}", std::process::id()));
    let (home, data) = (root.join("home"), root.join("data"));
    fs::create_dir_all(data.join("applications")).unwrap();
    fs::create_dir_all(&home).unwrap();
    let exe = home.join(".local/bin/padalshik");
    fs::write(data.join("applications/padalshik.desktop"), "x").unwrap();
    let line = path_line(exe.parent().unwrap());
    fs::write(home.join(".profile"), format!("{line}\n")).unwrap();
    let plan = build(&exe, &home, &data, Some(root.join("missing-cache")));
    assert_eq!(plan.entries.len(), 1);
    assert_eq!(plan.profiles, [home.join(".profile")]);
    assert!(plan.cache.is_none());
    let _ = fs::remove_dir_all(root);
}
