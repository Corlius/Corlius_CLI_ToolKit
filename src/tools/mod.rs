pub mod video_duration;
pub mod convert_figures;

use anyhow::anyhow;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;
use anyhow::Result;

// 在编译时嵌入各内置工具的源码，供元数据解析使用
const BUILTIN_TOOL_SOURCES: &[(&str, &str)] = &[
    ("video_duration", include_str!("video_duration.rs")),
    ("convert_figures", include_str!("convert_figures.rs")),
];

/// 清理和规范化路径
/// 支持处理：路径、单引号路径、双引号路径、带转义的路径
pub fn clean_path(input: &str) -> String {
    let trimmed = input.trim();
    
    // 处理单引号包围的路径（单引号内不处理转义）
    if trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2 {
        return trimmed[1..trimmed.len()-1].to_string();
    }
    
    // 处理双引号包围的路径（需要处理转义字符）
    if trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2 {
        let inner = &trimmed[1..trimmed.len()-1];
        let mut result = String::new();
        let mut chars = inner.chars().peekable();
        
        while let Some(ch) = chars.next() {
            if ch == '\\' {
                if let Some(&next_ch) = chars.peek() {
                    chars.next();
                    match next_ch {
                        '"' | '\\' | '$' | '`' => result.push(next_ch),
                        'n' => result.push('\n'),
                        't' => result.push('\t'),
                        'r' => result.push('\r'),
                        _ => {
                            result.push('\\');
                            result.push(next_ch);
                        }
                    }
                } else {
                    result.push(ch);
                }
            } else {
                result.push(ch);
            }
        }
        return result;
    }
    
    // 处理不带引号但带转义符号的路径（如 /path/to/file\ with\ spaces）
    let mut result = String::new();
    let mut chars = trimmed.chars().peekable();
    
    while let Some(ch) = chars.next() {
        if ch == '\\' {
            if let Some(&next_ch) = chars.peek() {
                // 转义字符，直接取下一个字符的字面值
                chars.next();
                result.push(next_ch);
            } else {
                // 反斜杠在末尾，保留它
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
    }
    
    result
}

/// 内置工具的统一接口
pub trait BuiltinTool {
    fn run(&self, args: &[String]) -> Result<()>;
}

/// 内置工具配置（从各工具源码的头部注释提取）
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuiltinToolConfig {
    pub name: String,
    pub module_name: String,
    pub category: String,
    pub description: String,
}

/// 缓存已解析的内置工具配置
static BUILTIN_TOOLS_CONFIG: OnceLock<Vec<BuiltinToolConfig>> = OnceLock::new();

/// 内置工具注册表
static BUILTIN_TOOLS_REGISTRY: OnceLock<HashMap<String, fn() -> Box<dyn BuiltinTool>>> =
    OnceLock::new();

/// 解析源码中的元数据注释
fn extract_metadata_from_source(module_name: &str, source: &str) -> Option<BuiltinToolConfig> {
    let mut name = None;
    let mut category = None;
    let mut description = None;
    let mut in_header = false;

    for line in source.lines() {
        let trimmed = line.trim();

        if trimmed.is_empty() {
            if in_header {
                // 空行后停止解析，避免扫描正文注释
                break;
            }
            continue;
        }

        if let Some(content) = trimmed.strip_prefix("//") {
            in_header = true;
            let content = content.trim();

            if let Some(val) = content.strip_prefix("@name:") {
                name = Some(val.trim().to_string());
            } else if let Some(val) = content.strip_prefix("@category:") {
                category = Some(val.trim().to_string());
            } else if let Some(val) = content.strip_prefix("@description:") {
                description = Some(val.trim().to_string());
            }

            continue;
        }

        // 非注释行意味着头部结束
        if in_header {
            break;
        }
    }

    let name = name?;
    let module_name = module_name.to_string();

    Some(BuiltinToolConfig {
        name,
        module_name,
        category: category.unwrap_or_else(|| "Uncategorized".to_string()),
        description: description.unwrap_or_else(|| "No description".to_string()),
    })
}

/// 初始化内置工具配置（在编译时解析源码注释）
fn init_config() -> &'static Vec<BuiltinToolConfig> {
    BUILTIN_TOOLS_CONFIG.get_or_init(|| {
        BUILTIN_TOOL_SOURCES
            .iter()
            .filter_map(|(module_name, source)| {
                extract_metadata_from_source(module_name, source).or_else(|| {
                    eprintln!("Warning: Missing metadata for builtin module '{}'", module_name);
                    None
                })
            })
            .collect()
    })
}

/// 初始化内置工具注册表
fn init_registry() -> &'static HashMap<String, fn() -> Box<dyn BuiltinTool>> {
    BUILTIN_TOOLS_REGISTRY.get_or_init(|| {
        let mut registry: HashMap<String, fn() -> Box<dyn BuiltinTool>> = HashMap::new();
        // 根据 module_name 注册工具创建函数
        registry.insert(
            "video_duration".to_string(),
            || Box::new(video_duration::VideoDurationTool),
        );
        registry.insert(
            "convert_figures".to_string(),
            || Box::new(convert_figures::ConvertImagesTool),
        );
        registry
    })
}

/// 获取所有内置工具配置
pub fn load_builtin_tools_config() -> Vec<BuiltinToolConfig> {
    init_config().clone()
}

/// 根据工具名称（name）获取内置工具实例
pub fn get_builtin_tool(_name: &str, module_name: &str) -> Option<Box<dyn BuiltinTool>> {
    let registry = init_registry();
    registry.get(module_name).map(|factory| factory())
}

/// 根据工具名称查找工具配置，返回对应的 module_name
pub fn find_tool_module(tool_name: &str) -> Result<String> {
    let configs = init_config();
    configs
        .iter()
        .find(|c| c.name == tool_name)
        .map(|c| c.module_name.clone())
        .ok_or_else(|| anyhow!("Builtin tool '{}' not found", tool_name))
}

