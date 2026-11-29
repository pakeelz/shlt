use std::{env::home_dir, path::PathBuf, process::Command};

pub fn notify_send(message: &str) {
    let mut icon_path = home_dir().unwrap_or_else(|| PathBuf::from("."));
    icon_path.push(".local/share/shlt/shlt.png");

    if let Err(e) = Command::new("notify-send")
        .args([
            "-a",
            "Shlt",
            "-e",
            "-n",
            &icon_path.to_string_lossy(),
            "Shlt",
            message,
        ])
        .spawn()
    {
        println!("{:?}", icon_path);
        eprintln!("Error: {}", e.to_string());
    }
}
