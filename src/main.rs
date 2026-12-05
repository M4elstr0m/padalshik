mod inventory;
mod model;

fn main() {
    let inventory = inventory::collect();
    println!(
        "{}",
        serde_json::to_string_pretty(&inventory).unwrap_or_default()
    );
}
