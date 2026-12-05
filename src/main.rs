mod intel;
mod inventory;
mod model;

fn main() {
    let report = intel::scan(&inventory::collect());
    println!(
        "{}",
        serde_json::to_string(&report.ok()).unwrap_or_default()
    );
}
