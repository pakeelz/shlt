use clap::Parser;

use crate::{app::App, cli::Cli, storage::need_update};

mod api;
mod app;
mod cli;
mod error;
mod notify;
mod setup;
mod storage;
mod utils;

#[tokio::main]
async fn main() {
    setup::setup().await;
    let cli = Cli::parse();
    match cli.is_next_pray().await {
        Ok(is_true) => {
            if is_true {
                std::process::exit(0);
            }
        }
        Err(e) => {
            eprintln!("{}", e.to_string());
            std::process::exit(1);
        }
    }

    let mut app = App::new();

    match need_update() {
        Ok(need) => {
            if !need {
                if let Ok(shalat) = storage::read_config() {
                    app.response_state(shalat);
                }
            } else {
                app.set_updating_config_state();
            }
        }
        Err(_e) => {}
    }

    let mut terminal = ratatui::init();

    if let Err(e) = app.run(&mut terminal).await {
        eprintln!("{e}");
    }

    ratatui::restore();
}
