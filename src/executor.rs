use anyhow::{bail, Context, Result};
use std::process::Command;

use crate::config::{Config, Tool, ToolType};

/// 执行带有给定参数的工具
pub fn execute(config: &Config, tool: &Tool, args: &[String]) -> Result<()> {
    let tool_path = config.tool_path(tool)?;

    if !tool_path.exists() {
        bail!(
            "Tool '{}' not found at: {}\nRun 'ctk open' to access the config directory.",
            tool.name,
            tool_path.display()
        );
    }

    match tool.tool_type {
        ToolType::Binary => execute_binary(&tool_path, args),
        ToolType::Shell => execute_shell(&tool_path, args, &config.settings.default_interpreter),
        ToolType::Script => execute_script(
            &tool_path,
            args,
            tool.interpreter
                .as_deref()
                .unwrap_or(&config.settings.default_interpreter),
        ),
    }
}

/// 直接执行二进制文件
fn execute_binary(path: &std::path::Path, args: &[String]) -> Result<()> {
    let status = Command::new(path)
        .args(args)
        .status()
        .with_context(|| format!("Failed to execute binary: {}", path.display()))?;

    if !status.success() {
        if let Some(code) = status.code() {
            std::process::exit(code);
        }
    }
    Ok(())
}

/// 执行 Shell 脚本
fn execute_shell(path: &std::path::Path, args: &[String], interpreter: &str) -> Result<()> {
    let mut parts = interpreter.split_whitespace();
    let cmd = parts.next().context("Interpreter command is empty")?;

    let mut command = Command::new(cmd);
    for part in parts {
        command.arg(part);
    }

    let status = command
        .arg(path)
        .args(args)
        .status()
        .with_context(|| format!("Failed to execute shell script: {}", path.display()))?;

    if !status.success() {
        if let Some(code) = status.code() {
            std::process::exit(code);
        }
    }
    Ok(())
}

/// 使用解释器执行脚本
fn execute_script(path: &std::path::Path, args: &[String], interpreter: &str) -> Result<()> {
    let mut parts = interpreter.split_whitespace();
    let cmd = parts.next().context("Interpreter command is empty")?;

    let mut command = Command::new(cmd);
    for part in parts {
        command.arg(part);
    }

    let status = command
        .arg(path)
        .args(args)
        .status()
        .with_context(|| format!("Failed to execute script: {}", path.display()))?;

    if !status.success() {
        if let Some(code) = status.code() {
            std::process::exit(code);
        }
    }
    Ok(())
}

/// 在系统文件管理器中打开配置目录
pub fn open_config_dir() -> Result<()> {
    let config_dir = Config::config_dir()?;

    #[cfg(target_os = "macos")]
    {
        Command::new("open")
            .arg(&config_dir)
            .status()
            .context("Failed to open config directory")?;
    }

    #[cfg(target_os = "linux")]
    {
        Command::new("xdg-open")
            .arg(&config_dir)
            .status()
            .context("Failed to open config directory")?;
    }

    #[cfg(target_os = "windows")]
    {
        Command::new("explorer")
            .arg(&config_dir)
            .status()
            .context("Failed to open config directory")?;
    }

    Ok(())
}
