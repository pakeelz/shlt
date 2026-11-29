use std::{env::home_dir, io::Write, path::PathBuf};

use crate::error::AppError;

pub async fn handle_icon() -> Result<(), AppError> {
    let mut icons = home_dir().unwrap_or_else(|| PathBuf::from("."));
    icons.push(".local/share/shlt");

    if !icons.exists() {
        println!("Creating dir: {:?}", &icons);
        std::fs::create_dir_all(&icons)?;
    }

    icons.push("shlt.png");

    let url = "https://raw.githubusercontent.com/pakeelz/shlt/main/assets/kaaba.png";
    if !icons.exists() {
        if let Some(basename) = icons.iter().last() {
            println!("Downloading assets: {}", basename.to_string_lossy());
        }
        let response = reqwest::get(url).await?;
        let bytes = response.bytes().await?;

        let mut file = std::fs::File::create(icons)?;
        file.write_all(&bytes)?;
    }

    Ok(())
}

#[tokio::test]
async fn test_handle_icon() {
    handle_icon().await.unwrap();
}
