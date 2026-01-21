// @name: figconv
// @category: Media
// @description: 将文件夹内的所有 EPS 和 PDF 图片转换为 PNG 图片（不处理子文件夹）

use anyhow::{Result, anyhow};
use console::style;
use indicatif::{MultiProgress, ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use super::BuiltinTool;

// ImageMagick 转换参数常量
const IMAGE_DENSITY: &str = "300";
const PDF_CROPBOX: &str = "pdf:use-cropbox=true";

// 进度条样式常量
const PROGRESS_BAR_TEMPLATE: &str = "{prefix:.bold.dim} [{bar:40.cyan/blue}] {pos}/{len} ({percent}%)";
const PROGRESS_BAR_CHARS: &str = "━━╾─";
const SPINNER_CHARS: &str = "⠁⠂⠄⡀⢀⠠⠐⠈ ";
const SPINNER_TEMPLATE: &str = "{spinner} {wide_msg}";

/// 图片转换工具 - 将 EPS 和 PDF 转换为 PNG
pub struct ConvertImagesTool;

impl BuiltinTool for ConvertImagesTool {
    fn run(&self, args: &[String]) -> Result<()> {
        // 解析参数
        let target_dir = parse_arguments(args)?;

        // 验证路径
        if !target_dir.exists() {
            return Err(anyhow!("路径不存在: {:?}", target_dir));
        }
        if !target_dir.is_dir() {
            return Err(anyhow!("路径不是文件夹: {:?}", target_dir));
        }

        // 转换文件
        convert_images_in_directory(&target_dir)?;

        Ok(())
    }
}

/// 解析命令行参数
fn parse_arguments(args: &[String]) -> Result<PathBuf> {
    let mut path: Option<String> = None;

    for arg in args {
        if !arg.starts_with('-') {
            path = Some(arg.clone());
            break;
        }
    }

    let target_dir = if let Some(p) = path {
        PathBuf::from(super::clean_path(&p))
    } else {
        // 向用户请求输入
        let path_str = dialoguer::Input::<String>::new()
            .with_prompt("请输入目标文件夹路径")
            .interact()?;
        PathBuf::from(super::clean_path(&path_str))
    };

    Ok(target_dir)
}

/// 提取文件名的辅助函数
fn get_file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("unknown")
        .to_string()
}

/// 转换目录中的 EPS 和 PDF 文件为 PNG
fn convert_images_in_directory(dir: &Path) -> Result<()> {
    println!("{}", style("正在扫描文件...").cyan());

    // 检查是否安装了必要的转换工具
    check_conversion_tools()?;

    // 获取目录中的所有 EPS 和 PDF 文件（不递归）
    let mut files_to_convert = Vec::new();

    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();

        // 只处理文件，不处理子文件夹
        if !path.is_file() {
            continue;
        }

        let extension = path
            .extension()
            .and_then(|ext| ext.to_str())
            .unwrap_or("")
            .to_lowercase();

        if extension == "eps" || extension == "pdf" {
            files_to_convert.push(path);
        }
    }

    if files_to_convert.is_empty() {
        println!("{}", style("未找到任何 EPS 或 PDF 文件").yellow());
        return Ok(());
    }

    // 排序文件
    files_to_convert.sort();

    let file_count = files_to_convert.len();
    println!();
    println!(
        "{}",
        style(format!("找到 {} 个文件，开始转换...", file_count)).yellow()
    );
    println!();

    // 创建多进度条管理器
    let m = MultiProgress::new();

    // 创建进度条
    let total_progress = m.add(ProgressBar::new(file_count as u64));
    total_progress.set_style(
        ProgressStyle::default_bar()
            .template(PROGRESS_BAR_TEMPLATE)
            .unwrap()
            .progress_chars(PROGRESS_BAR_CHARS)
    );
    total_progress.set_prefix("转换进度");

    // 创建 spinner 样式用于各个文件转换任务
    let spinner_style = ProgressStyle::default_spinner()
        .tick_chars(SPINNER_CHARS)
        .template(SPINNER_TEMPLATE)
        .unwrap();

    // 并行处理文件转换
    let results: Vec<_> = files_to_convert
        .par_iter()
        .map(|source_file| {
            let file_name = get_file_name(source_file);

            // 为每个文件创建独立的进度指示器
            let pb = m.add(ProgressBar::new_spinner());
            pb.set_style(spinner_style.clone());
            pb.set_message(format!("转换: {}", file_name));
            pb.enable_steady_tick(std::time::Duration::from_millis(100));

            let result = convert_single_file(source_file);

            let (is_success, detail) = match &result {
                Ok(_) => {
                    let output_file = source_file.with_extension("png");
                    let output_name = get_file_name(&output_file);
                    pb.finish_and_clear();
                    (true, output_name)
                }
                Err(e) => {
                    pb.finish_and_clear();
                    (false, e.to_string())
                }
            };

            // 增加总进度
            total_progress.inc(1);

            (is_success, file_name, detail)
        })
        .collect();

    // 完成总进度条
    total_progress.finish_with_message("转换完成");
    println!();

    // 统计结果并收集失败文件（单次遍历）
    let mut success = 0;
    let mut failed = 0;
    let mut failed_files = Vec::new();

    for (is_success, file_name, detail) in &results {
        if *is_success {
            success += 1;
        } else {
            failed += 1;
            failed_files.push((file_name, detail));
        }
    }

    // 输出失败的文件详情
    if !failed_files.is_empty() {
        println!("{}", style("转换失败的文件:").red().bold());
        for (file_name, detail) in failed_files {
            println!(
                "  {} {} ({})",
                style("✗").red(),
                style(file_name).red(),
                style(detail).dim()
            );
        }
        println!();
    }
    
    println!();
    println!(
        "{}",
        style(format!(
            "转换完成: {} 成功, {} 失败 (共 {} 个文件)",
            success, failed, file_count
        ))
        .cyan()
        .bold()
    );

    Ok(())
}

/// 检查是否安装了必要的转换工具
fn check_conversion_tools() -> Result<()> {
    // 检查 ImageMagick 的 convert 命令
    let output = Command::new("convert")
        .arg("--version")
        .output();

    if output.is_err() {
        return Err(anyhow!(
            "未找到 ImageMagick convert 命令。\n\
            请安装 ImageMagick:\n\
            - macOS: brew install imagemagick\n\
            - Linux: sudo apt-get install imagemagick\n\
            - Windows: 从 https://imagemagick.org/script/download.php 下载"
        ));
    }

    Ok(())
}

/// 转换单个文件
fn convert_single_file(source_file: &Path) -> Result<()> {
    let output_file = source_file.with_extension("png");

    let mut cmd = Command::new("convert");

    cmd.arg("-density").arg(IMAGE_DENSITY).arg("-define").arg(PDF_CROPBOX);

    cmd.arg(format!("{}[0]", source_file.display()))
        .arg(&output_file);

    let output = cmd.output()?;

    if !output.status.success() {
        let error_msg = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!("ImageMagick 转换失败: {}", error_msg));
    }

    Ok(())
}
