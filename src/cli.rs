use clap::{Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "ctk",
    about = "CTK: Structured, Categorized, Multi-Language CLI Toolkit",
    version,
    author
)]
pub struct Cli {
    /// List all tools grouped by category
    #[arg(short, long)]
    pub list: bool,

    /// Execute a tool by name (or subcommand)
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// Execute a tool directly with arguments
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Open the configuration directory
    Config,

    /// Initialize the configuration
    Init {
        /// Automatically confirm, skip the warning prompt
        #[arg(short, long)]
        yes: bool,
    },
}

impl Cli {
    /// Check if running in interactive mode (no arguments)
    pub fn is_interactive(&self) -> bool {
        !self.list && self.command.is_none() && self.args.is_empty()
    }

    /// If a tool is requested to be executed directly, get the tool name
    pub fn tool_name(&self) -> Option<&str> {
        self.args.first().map(|s| s.as_str())
    }

    /// Get tool parameters (excluding tool name)
    pub fn tool_args(&self) -> &[String] {
        if self.args.len() > 1 {
            &self.args[1..]
        } else {
            &[]
        }
    }
}
