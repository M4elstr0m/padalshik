use super::render::{Line, Screen, printable, table};
use crate::model::Inventory;
use ratatui::{layout::Constraint, style::Style};
use std::io::{self, Write};

pub fn print(out: &mut impl Write, screen: Screen, inventory: &Inventory) -> io::Result<()> {
    let os = &inventory.os;
    let system = format!(
        "{} {} (kernel {}, {})",
        os.name, os.version, os.kernel, os.arch
    );
    writeln!(out, "System: {}\n", printable(&system))?;
    let users: Vec<Line> = inventory
        .users
        .iter()
        .map(|user| {
            plain(vec![
                user.name.clone(),
                user.uid.map_or("-".to_owned(), |uid| uid.to_string()),
                if user.admin { "admin" } else { "" }.to_owned(),
                user.shell.clone().unwrap_or_default(),
            ])
        })
        .collect();
    let widths = [32, 8, 6, 40].map(Constraint::Length);
    table(
        out,
        screen,
        &["USER", "UID", "ROLE", "SHELL"],
        &widths,
        &users,
    )?;
    writeln!(out, "\nRunning services ({}):", inventory.services.len())?;
    for service in &inventory.services {
        writeln!(out, "  {}", printable(service))?;
    }
    writeln!(out, "\nPackages ({}):", inventory.packages.len())?;
    let packages: Vec<Line> = inventory
        .packages
        .iter()
        .map(|p| plain(vec![p.name.clone(), p.version.clone()]))
        .collect();
    let widths = [48, 48].map(Constraint::Length);
    table(out, screen, &["NAME", "VERSION"], &widths, &packages)?;
    for warning in &inventory.warnings {
        writeln!(out, "warning: {}", printable(warning))?;
    }
    Ok(())
}

fn plain(cells: Vec<String>) -> Line {
    let cells = cells.into_iter().map(|text| (text, Style::new())).collect();
    Line { cells }
}
