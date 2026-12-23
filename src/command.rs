use Subcommand::*;
use errgonomic::map_err;
use std::process::ExitCode;
use thiserror::Error;

#[derive(clap::Parser, Debug)]
#[command(author, version, about, propagate_version = true, flatten_help = true, disable_help_subcommand = true)]
pub struct Command {
    #[command(subcommand)]
    subcommand: Subcommand,
}

#[derive(clap::Subcommand, Clone, Debug)]
pub enum Subcommand {
    Print(PrintCommand),
    Fnox(FnoxCommand),
    FixYanked(FixYankedCommand),
}

impl Command {
    pub async fn run(self) -> Result<ExitCode, CommandRunError> {
        use CommandRunError::*;
        let Self {
            subcommand,
        } = self;
        match subcommand {
            Print(command) => map_err!(command.run().await, PrintCommandRunFailed),
            Fnox(command) => map_err!(command.run().await, FnoxCommandRunFailed),
            FixYanked(command) => map_err!(command.run().await, FixYankedCommandRunFailed),
        }
    }
}

#[derive(Error, Debug)]
pub enum CommandRunError {
    #[error("failed to run print command")]
    PrintCommandRunFailed { source: PrintCommandRunError },
    #[error("failed to run fnox command")]
    FnoxCommandRunFailed { source: FnoxCommandRunError },
    #[error("failed to run fix-yanked command")]
    FixYankedCommandRunFailed { source: FixYankedCommandRunError },
}

mod print_command;

pub use print_command::*;

mod fnox_command;

pub use fnox_command::*;

mod fnox_github_command;

pub use fnox_github_command::*;

mod fnox_github_init_age_key_command;

pub use fnox_github_init_age_key_command::*;

mod fix_yanked_command;

pub use fix_yanked_command::*;
