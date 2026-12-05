mod apps;
mod exposure;
mod host;
mod language;
mod language_roots;
mod linux;
mod linux_packages;
mod local;
mod macos;
mod nix;
mod shell;
mod ssh;
mod windows;

use crate::model::Inventory;
pub use host::Host;

pub fn collect(host: &Host) -> Inventory {
    let mut inventory = Inventory::default();
    match host.family() {
        "linux" => linux::collect(host, &mut inventory),
        "macos" => macos::collect(host, &mut inventory),
        "windows" => windows::collect(host, &mut inventory),
        other => inventory
            .warnings
            .push(format!("no collector for operating system '{other}'")),
    }
    if matches!(host, Host::Ssh(_)) && host.family() == "windows" {
        let note = "language packages are NOT inventoried on remote Windows hosts";
        inventory.warnings.push(note.to_owned());
    } else {
        language::collect(host, &mut inventory.packages, &mut inventory.warnings);
    }
    nix::collect(host, &mut inventory.packages, &mut inventory.warnings);
    if host.family() == "linux" {
        exposure::collect(host, &mut inventory);
    }
    inventory.os.arch = host.arch().to_owned();
    inventory
}
