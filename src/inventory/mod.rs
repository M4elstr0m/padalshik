mod linux;
mod linux_packages;
mod macos;
mod run;
mod windows;

use crate::model::Inventory;

pub fn collect() -> Inventory {
    let mut inventory = Inventory::default();
    match std::env::consts::OS {
        "linux" => linux::collect(&mut inventory),
        "macos" => macos::collect(&mut inventory),
        "windows" => windows::collect(&mut inventory),
        other => inventory
            .warnings
            .push(format!("no collector for operating system '{other}'")),
    }
    inventory.os.arch = std::env::consts::ARCH.to_owned();
    inventory
}
