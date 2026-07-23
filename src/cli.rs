use clap::{Args, Parser, Subcommand, ValueEnum};

// Clap
#[derive(Parser, Debug)]
#[command(version, about, long_about = None)]
pub struct Cli {
    /// Turn debugging information on
    #[arg(short, long, action = clap::ArgAction::Count)]
    debug: u8,

    #[command(subcommand)]
    command: Option<Commands>,
}

impl Cli {
    pub fn command(&self) -> Option<&Commands> {
        self.command.as_ref()
    }
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    Status {
        #[arg(long, short, value_enum, default_value_t = OutputTypes::Human)]
        output: OutputTypes,

        #[command(flatten)]
        selection: StatusSelection,
    },
    Set {
        #[command(subcommand)]
        setting: Setting,
    },
    Suspend,
    Resume,
}

#[derive(Debug, Clone, Subcommand)]
pub enum Setting {
    Profile { profile: ProfileArg },
}

#[derive(Debug, Clone, ValueEnum)]
pub enum ProfileArg {
    Eco,
    Balanced,
    Performance,
}

#[derive(Subcommand, Debug, Clone, Copy, ValueEnum)]
pub enum OutputTypes {
    Human,
    Plain,
}

#[derive(Debug, Args, Clone, Copy)]
pub struct StatusSelection {
    /// Show system stats
    #[arg(long)]
    system: bool,

    /// Show CPU stats
    #[arg(long)]
    cpu: bool,

    /// Show GPU stats
    #[arg(long)]
    gpu: bool,

    /// Show fan stats
    #[arg(long)]
    fan: bool,
}

impl StatusSelection {
    pub fn none_selected(&self) -> bool {
        !self.cpu && !self.gpu && !self.fan
    }

    pub fn show_system(&self) -> bool {
        self.system
    }

    pub fn show_cpu(&self) -> bool {
        self.cpu
    }

    pub fn show_gpu(&self) -> bool {
        self.gpu
    }

    pub fn show_fan(&self) -> bool {
        self.fan
    }
}
