use std::{env::home_dir, path::PathBuf};

use mde::{DesktopCategories, DesktopEntry, DesktopEntryFile, Icon::IconPath, Types};
use which::which;

use crate::error::AppError;

pub fn handle_desktop() -> Result<(), AppError> {
    let mut desktop_entry_file = home_dir().unwrap_or_else(|| PathBuf::from("."));
    desktop_entry_file.push(".local/share/applications/shlt.desktop");

    let mut icon_file = home_dir().unwrap_or_else(|| PathBuf::from("."));
    icon_file.push(".local/share/shlt/shlt.png");

    let shlt_bin = which("shlt").map_err(|e| AppError::Other(e.to_string()))?;

    if !desktop_entry_file.exists() {
        println!("Creating .desktop entry in {:?}", desktop_entry_file);
        let entry = DesktopEntry::new("Shlt")
            .types(Types::APPLICATION)
            .comment("Jadwal Sholat Indonesia")
            .exec(shlt_bin)
            .icon(IconPath(&icon_file))
            .terminal()
            .categories(vec![
                DesktopCategories::UTILITY,
                DesktopCategories::DEVELOPMENT,
            ]);
        DesktopEntryFile::new(entry).create(desktop_entry_file)?;
    }
    Ok(())
}
