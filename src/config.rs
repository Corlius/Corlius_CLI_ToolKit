use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::tools;

/// 工具类型枚举
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum ToolType {
    Rust,
    Shell,
    Python,
}

impl ToolType {
    pub fn icon(&self) -> &'static str {
        match self {
            ToolType::Rust => "󱘗 ",
            ToolType::Shell => "_",
            ToolType::Python => "󰌠 ",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            ToolType::Rust => "Rust",
            ToolType::Shell => "Shell",
            ToolType::Python => "Python",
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
    #[serde(default = "default_interpreter")]
    pub default_interpreter: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_interpreter: default_interpreter(),
        }
    }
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
    /// 读取 UTF-8 文本文件，若非 UTF-8 给出明确提示
    fn read_utf8_file(path: &Path) -> Result<String> {
        let bytes = fs::read(path)?;
        String::from_utf8(bytes)
            .map_err(|_| anyhow!("File {:?} is not valid UTF-8", path))
    }

    fn default_template() -> &'static str {
        r#"[settings]
default_interpreter = "bash"

# Categorys ---------------------------------------------
# If not specified, categories will use 📂 by default
[[category]]
name = "System"
emoji = "⚙️"

[[category]]
name = "Development"
emoji = "💻"

[[category]]
name = "Media"
emoji = "🎬"

# Tools -------------------------------------------------
# Tools are automatically discovered from script/ directories.
# Add metadata to script files using comments at the beginning:
#   @name: tool_name
#   @category: Category Name
#   @description: Tool description
#   @interpreter: python3 (optional)
"#
    }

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

    /// 从脚本文件首部注释中提取元数据
    fn extract_metadata_from_script(path: &Path) -> Result<Option<Tool>> {
        let content = match Self::read_utf8_file(path) {
            Ok(c) => c,
            Err(e) => {
                eprintln!("Warning: skip non-UTF8 script {:?}: {}", path, e);
                return Ok(None);
            }
        };
        let lines: Vec<&str> = content.lines().take(20).collect(); // 只读取前20行
        
        let mut name: Option<String> = None;
        let mut category: Option<String> = None;
        let mut description: Option<String> = None;
        let mut interpreter: Option<String> = None;
        
        let extension = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let tool_type = match extension {
            "py" => ToolType::Python,
            "sh" | "bash" | "zsh" => ToolType::Shell,
            _ => return Ok(None),
        };
        
        for line in lines {
            let line = line.trim();
            
            // Python 注释以 # 开头，Shell 脚本也是 # 开头
            if let Some(comment) = line.strip_prefix('#') {
                let comment = comment.trim();
                
                if let Some(val) = comment.strip_prefix("@name:") {
                    name = Some(val.trim().to_string());
                } else if let Some(val) = comment.strip_prefix("@category:") {
                    category = Some(val.trim().to_string());
                } else if let Some(val) = comment.strip_prefix("@description:") {
                    description = Some(val.trim().to_string());
                } else if let Some(val) = comment.strip_prefix("@interpreter:") {
                    interpreter = Some(val.trim().to_string());
                }
            }
        }
        
        // 如果没有找到 name，则返回 None
        if let Some(name) = name {
            Ok(Some(Tool {
                name,
                category: category.unwrap_or_else(|| "Uncategorized".to_string()),
                tool_type,
                path: path.to_string_lossy().to_string(),
                description: description.unwrap_or_else(|| "No description".to_string()),
                interpreter,
            }))
        } else {
            Ok(None)
        }
    }

    /// 扫描指定目录中的所有脚本文件并提取元数据
    fn scan_scripts_directory(dir: &Path) -> Result<Vec<Tool>> {
        let mut tools = Vec::new();
        
        if !dir.exists() || !dir.is_dir() {
            return Ok(tools);
        }
        
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let path = entry.path();
            
            if path.is_file() {
                if let Some(tool) = Self::extract_metadata_from_script(&path)? {
                    tools.push(tool);
                }
            }
        }
        
        Ok(tools)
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

        // 如果配置目录不存在，初始化基本结构
        if !config_dir.exists() {
            // 创建配置目录
            fs::create_dir_all(&config_dir)
                .context("Failed to create config directory")?;
            
            // 创建空的 script 文件夹
            let script_dir = config_dir.join("script");
            fs::create_dir_all(&script_dir)
                .context("Failed to create script directory")?;
        }

        // 加载配置文件
        let mut config: Self = if config_file.exists() {
            match Self::read_utf8_file(&config_file) {
                Ok(content) => toml::from_str(&content).context("Failed to parse config.toml")?,
                Err(e) => {
                    eprintln!(
                        "Warning: config file is not UTF-8. Creating fresh template. ({})",
                        e
                    );
                    let backup = config_file.with_extension("toml.bak");
                    let _ = fs::rename(&config_file, &backup);
                    let template = Self::default_template();
                    fs::write(&config_file, template)
                        .context("Failed to recreate config.toml")?;
                    toml::from_str(template).context("Failed to parse default config template")?
                }
            }
        } else {
            // 如果文件不存在，则创建默认配置模板
            let template = Self::default_template();
            fs::write(&config_file, template)
                .context("Failed to create config.toml")?;
            toml::from_str(template).context("Failed to parse default config template")?
        };

        // 扫描 script 脚本目录，自动加载工具
        let script_dir = config_dir.join("script");
        
        for tool in Self::scan_scripts_directory(&script_dir)? {
            config.tools.push(tool);
        }

        // 加载内置工具配置
        for builtin_config in tools::load_builtin_tools_config() {
            config.tools.push(Tool {
                name: builtin_config.name,
                category: builtin_config.category,
                tool_type: ToolType::Rust,
                path: String::new(),
                description: builtin_config.description,
                interpreter: None,
            });
        }

        Ok(config)
    }

    /// 按类别将工具分组
    pub fn tools_by_category(&self) -> HashMap<String, Vec<&Tool>> {
        self.tools.iter().fold(HashMap::new(), |mut acc, tool| {
            acc.entry(tool.category.clone())
               .or_insert_with(Vec::new)
               .push(tool);
            acc
        })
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