use anyhow::{bail, Context, Result};
use std::process::Command;

use crate::config::{Config, Tool, ToolType};
use crate::tools;

/// 执行带有给定参数的工具
pub fn execute(config: &Config, tool: &Tool, args: &[String]) -> Result<()> {
    match tool.tool_type {
        ToolType::Rust => execute_builtin(&tool.name, args),
        ToolType::Shell | ToolType::Python => {
            // 对于从脚本扫描得到的工具，path 已经是完整路径
            // 对于从 config.toml 定义的工具，需要转换为完整路径
            let tool_path = if tool.path.starts_with('/') || tool.path.starts_with("~") {
                // 已经是绝对路径
                std::path::PathBuf::from(&tool.path)
            } else if tool.path.is_empty() {
                bail!("Tool '{}' has no path configured", tool.name);
            } else {
                // 相对路径，需要拼接 config_dir
                config.tool_path(tool)?
            };

            if !tool_path.exists() {
                bail!(
                    "Tool '{}' not found at: {}\nRun 'ctk open' to access the config directory.",
                    tool.name,
                    tool_path.display()
                );
            }

            match tool.tool_type {
                ToolType::Shell => execute_shell(&tool_path, args, tool.interpreter.as_deref().unwrap_or(&config.settings.default_interpreter)),
                ToolType::Python => execute_script(
                    &tool_path,
                    args,
                    tool.interpreter
                        .as_deref()
                        .unwrap_or(&config.settings.default_interpreter),
                ),
                _ => unreachable!(),
            }
        }
    }
}

/// 执行内置工具
fn execute_builtin(tool_name: &str, args: &[String]) -> Result<()> {
    // 查找工具对应的 module_name
    let module_name = tools::find_tool_module(tool_name)?;
    
    let tool = tools::get_builtin_tool(tool_name, &module_name)
        .ok_or_else(|| anyhow::anyhow!("Builtin tool '{}' not found", tool_name))?;
    
    tool.run(args)
}

/// 处理子进程退出状态
fn handle_child_exit(status: std::process::ExitStatus) {
    if !status.success() {
        if let Some(code) = status.code() {
            std::process::exit(code);
        }
    }
}

/// 使用解释器执行脚本（支持 Shell 和 Python 等）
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

    handle_child_exit(status);
    Ok(())
}

/// 执行 Shell 脚本（execute_shell 是 execute_script 的别名）
fn execute_shell(path: &std::path::Path, args: &[String], interpreter: &str) -> Result<()> {
    execute_script(path, args, interpreter)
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
