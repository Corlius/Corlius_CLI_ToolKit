use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

/// 工具类型枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ToolType {
    Binary,
    Shell,
    Script,
}

impl ToolType {
    pub fn icon(&self) -> &'static str {
        match self {
            ToolType::Binary => "🦀",
            ToolType::Shell => "🐚",
            ToolType::Script => "🐍",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ToolType::Binary => "Bin",
            ToolType::Shell => "Shell",
            ToolType::Script => "Script",
        }
    }
}

/// 配置中的工具定义
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Tool {
    pub name: String,
    pub category: String,
    #[serde(rename = "type")]
    pub tool_type: ToolType,
    pub path: String,
    pub description: String,
    #[serde(default)]
    pub interpreter: Option<String>,
}

/// 类别元数据
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Category {
    pub name: String,
    #[serde(default = "default_category_emoji")]
    pub emoji: String,
}

fn default_category_emoji() -> String {
    "📂".to_string()
}

/// 全局设置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_theme")]
    pub theme: String,
    #[serde(default = "default_interpreter")]
    pub default_interpreter: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            theme: default_theme(),
            default_interpreter: default_interpreter(),
        }
    }
}

fn default_theme() -> String {
    "colorful".to_string()
}

fn default_interpreter() -> String {
    "bash".to_string()
}

/// 根配置结构
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub settings: Settings,
    #[serde(default, rename = "category")]
    pub categories: Vec<Category>,
    #[serde(default, rename = "tool")]
    pub tools: Vec<Tool>,
}

impl Config {
    /// 获取 ctk 配置目录路径
    pub fn config_dir() -> Result<PathBuf> {
        let config_dir = dirs::config_dir()
            .context("Failed to find config directory")?
            .join("ctk");
        Ok(config_dir)
    }

    /// 获取配置文件路径
    pub fn config_file() -> Result<PathBuf> {
        Ok(Self::config_dir()?.join("config.toml"))
    }

    /// 递归复制目录
    fn copy_dir_all(
        src: impl AsRef<std::path::Path>,
        dst: impl AsRef<std::path::Path>,
    ) -> Result<()> {
        fs::create_dir_all(&dst)?;
        for entry in fs::read_dir(src)? {
            let entry = entry?;
            let ty = entry.file_type()?;
            if ty.is_dir() {
                Self::copy_dir_all(entry.path(), dst.as_ref().join(entry.file_name()))?;
            } else {
                fs::copy(entry.path(), dst.as_ref().join(entry.file_name()))?;
            }
        }
        Ok(())
    }

    /// 重新初始化配置：删除现有目录并从头开始
    pub fn reinitialize() -> Result<()> {
        let config_dir = Self::config_dir()?;
        if config_dir.exists() {
            fs::remove_dir_all(&config_dir)
                .context("Failed to remove existing config directory")?;
        }

        // 调用 load 来执行标准的初始化过程
        let _ = Self::load()?;
        Ok(())
    }

    /// 从文件加载配置，如果不存在则创建默认配置
    pub fn load() -> Result<Self> {
        let config_dir = Self::config_dir()?;
        let config_file = Self::config_file()?;

        // 如果配置目录不存在，尝试对其进行初始化
        if !config_dir.exists() {
            // 检查项目根目录下是否存在 'ctk' 目录
            let project_ctk = std::path::Path::new("ctk");
            if project_ctk.exists() && project_ctk.is_dir() {
                // 将整个项目的 ctk 文件夹复制到 config_dir
                Self::copy_dir_all(project_ctk, &config_dir)
                    .context("Failed to initialize config directory from project ctk folder")?;
            } else {
                // 否则仅创建配置目录
                fs::create_dir_all(&config_dir)?;
            }
        }

        // 加载配置文件
        if config_file.exists() {
            let content = fs::read_to_string(&config_file)?;
            let config: Config = toml::from_str(&content).context("Failed to parse config.toml")?;
            Ok(config)
        } else {
            // 如果文件不存在，则创建默认空配置
            let config = Self::default();
            let toml = toml::to_string(&config)?;
            fs::write(&config_file, toml)?;
            Ok(config)
        }
    }

    /// 按类别将工具分组
    pub fn tools_by_category(&self) -> HashMap<String, Vec<&Tool>> {
        let mut groups: HashMap<String, Vec<&Tool>> = HashMap::new();
        for tool in &self.tools {
            groups.entry(tool.category.clone()).or_default().push(tool);
        }
        groups
    }

    /// 按名称查找工具
    pub fn find_tool(&self, name: &str) -> Option<&Tool> {
        self.tools.iter().find(|t| t.name == name)
    }

    /// 获取工具的完整路径
    pub fn tool_path(&self, tool: &Tool) -> Result<PathBuf> {
        let config_dir = Self::config_dir()?;
        Ok(config_dir.join(&tool.path))
    }

    /// 获取类别的表情符号，如果未配置则默认为 📂
    pub fn get_category_emoji(&self, category_name: &str) -> String {
        self.categories
            .iter()
            .find(|c| c.name == category_name)
            .map(|c| c.emoji.clone())
            .unwrap_or_else(|| "📂".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_tool_type_icon() {
        assert_eq!(ToolType::Binary.icon(), "🦀");
        assert_eq!(ToolType::Shell.icon(), "🐚");
        assert_eq!(ToolType::Script.icon(), "🐍");
    }

    #[test]
    fn test_default_config() {
        let config = Config::default();
        assert_eq!(config.settings.theme, "colorful");
        assert!(config.tools.is_empty());
    }

    #[test]
    fn test_parse_config() {
        let toml_str = r#"
[settings]
theme = "dark"

[[tool]]
name = "test"
category = "Demo"
type = "binary"
path = "bin/test"
description = "Test tool"
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.settings.theme, "dark");
        assert_eq!(config.tools.len(), 1);
    }
}
