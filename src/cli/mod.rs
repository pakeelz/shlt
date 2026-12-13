use clap::Args;
use clap::Parser;

use crate::error::AppError;

mod handlers;

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[command(flatten)]
    cli_args: CliArgs,

    /// No notification if this options used
    #[arg(long)]
    no_notify: bool,
}

#[derive(Args)]
#[group(required = false, multiple = false)]
pub struct CliArgs {
    /// Print prayer times after this
    #[arg(long, short = 'n')]
    next_pray: bool,
}

impl Cli {
    pub async fn is_next_pray(&self) -> Result<bool, AppError> {
        let cli = &self.cli_args;
        if cli.next_pray {
            handlers::handle_next_pray(self.no_notify).await?;
            return Ok(true);
        }
        Ok(false)
    }
}
