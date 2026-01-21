mod cli;
mod config;
mod executor;
mod tools;
mod tui;

use anyhow::{bail, Result};
use clap::Parser;

use cli::{Cli, Commands};
use config::Config;

fn main() -> Result<()> {
    let cli = Cli::parse();

    // 处理不需要加载配置的子命令
    match cli.command {
        Some(Commands::Config) => {
            executor::open_config_dir()?;
            return Ok(());
        }
        Some(Commands::Init { yes }) => {
            let confirmed = yes || {
                use dialoguer::{theme::ColorfulTheme, Confirm};
                Confirm::with_theme(&ColorfulTheme::default())
                    .with_prompt("⚠️  Warning: This will delete the existing configuration directory and reinitialize it. Continue?")
                    .default(false)
                    .interact()?
            };

            if confirmed {
                Config::reinitialize()?;
                println!("✅ Configuration has been successfully reinitialized.");
            } else {
                println!("Initialization has been canceled.");
            }
            return Ok(());
        }
        None => {}
    }

    // 加载配置（对于需要配置的命令）
    let config = Config::load()?;

    // 处理 --list 标志
    if cli.list {
        tui::print_list(&config);
        return Ok(());
    }

    // 处理直接执行工具
    if let Some(tool_name) = cli.tool_name() {
        // 特殊情况：“config”作为工具名称
        if tool_name == "config" {
            executor::open_config_dir()?;
            return Ok(());
        }

        let tool = config.find_tool(tool_name);
        match tool {
            Some(t) => {
                executor::execute(&config, t, cli.tool_args())?;
            }
            None => {
                bail!(
                    "Tool '{}' not found. Run 'ctk --list' to see available tools.",
                    tool_name
                );
            }
        }
        return Ok(());
    }

    // 交互模式
    if cli.is_interactive() {
        loop {
            match tui::show_menu(&config)? {
                Some(tool) => {
                    executor::execute(&config, tool, &[])?;
                }
                None => break,
            }
        }
        return Ok(());
    }

    Ok(())
}
