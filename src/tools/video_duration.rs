// @name: viddue
// @category: Media
// @description: 递归地统计文件夹下所有视频的时长，生成 info.md 报告

use anyhow::{Result, anyhow};
use console::style;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

use super::BuiltinTool;

// 视频文件扩展名常量
const VIDEO_EXTENSIONS: &[&str] = &["mp4", "mkv", "avi", "mov", "flv", "wmv", "webm", "m4v"];

// 进度条样式常量
const PROGRESS_BAR_TEMPLATE: &str = "{prefix:.bold.dim} [{bar:40.cyan/blue}] {pos}/{len} ({percent}%)";
const PROGRESS_BAR_CHARS: &str = "━━╾─";

/// 视频文件时长统计工具
pub struct VideoDurationTool;

#[derive(Clone)]
struct VideoInfo {
    relative_path: String,
    duration: Duration,
}

impl BuiltinTool for VideoDurationTool {
    fn run(&self, args: &[String]) -> Result<()> {
        // 解析参数
        let root_path = parse_arguments(args)?;

        // 验证路径
        if !root_path.exists() {
            return Err(anyhow!("路径不存在: {:?}", root_path));
        }
        if !root_path.is_dir() {
            return Err(anyhow!("路径不是文件夹: {:?}", root_path));
        }

        // 检查 ffprobe 是否存在
        check_ffprobe_available()?;

        // 递归处理所有目录
        process_recursive(&root_path)?;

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

    let root_path = if let Some(p) = path {
        PathBuf::from(super::clean_path(&p))
    } else {
        // 向用户请求输入
        let path_str = dialoguer::Input::<String>::new()
            .with_prompt("请输入要统计的文件夹路径")
            .interact()?;
        PathBuf::from(super::clean_path(&path_str))
    };

    Ok(root_path)
}

/// 检查 ffprobe 是否可用
fn check_ffprobe_available() -> Result<()> {
    let output = Command::new("ffprobe")
        .arg("-version")
        .output();

    match output {
        Ok(output) if output.status.success() => Ok(()),
        _ => Err(anyhow!(
            "未找到 ffprobe 命令，请确保已安装 ffmpeg。\n\
            macOS: brew install ffmpeg\n\
            Ubuntu/Debian: sudo apt-get install ffmpeg\n\
            Windows: 从 https://ffmpeg.org/download.html 下载"
        )),
    }
}


/// 递归处理所有目录
fn process_recursive(root_path: &Path) -> Result<()> {
    println!("{}", style("正在扫描视频文件...").cyan());

    // 收集所有包含视频的目录（包括仅子目录包含视频的情况）
    let dirs_with_videos = collect_all_dirs_with_videos(root_path)?;

    if dirs_with_videos.is_empty() {
        println!("{}", style("未找到任何包含视频的目录").yellow());
        return Ok(());
    }

    // 按目录排序
    let mut sorted_dirs = dirs_with_videos;
    sorted_dirs.sort();

    // 统计信息
    let mut total_processed_dirs = 0;
    let mut total_processed_files = 0;
    let mut total_failed_files = 0;
    let mut root_total_duration = Duration::ZERO;

    // 收集所有需要处理的文件信息
    let mut all_tasks = Vec::new();
    for dir in &sorted_dirs {
        let mut video_files = Vec::new();
        collect_all_videos_in_dir(dir, &mut video_files)?;
        video_files.sort();
        
        if !video_files.is_empty() {
            all_tasks.push((dir.clone(), video_files));
        }
    }

    // 计算总文件数
    let total_files: usize = all_tasks.iter().map(|(_, files)| files.len()).sum();
    
    println!(
        "{}",
        style(format!("找到 {} 个目录，共 {} 个视频文件，开始分析...", all_tasks.len(), total_files)).yellow()
    );
    println!();

    // 创建总体进度条
    let progress = ProgressBar::new(total_files as u64);
    progress.set_style(
        ProgressStyle::default_bar()
            .template(PROGRESS_BAR_TEMPLATE)
            .unwrap()
            .progress_chars(PROGRESS_BAR_CHARS)
    );
    progress.set_prefix("处理进度");

    // 处理每个目录
    for (dir, video_files) in all_tasks {
        total_processed_dirs += 1;

        // 并行获取视频时长
        let results: Vec<Result<(String, Duration)>> = video_files
            .par_iter()
            .map(|video_path| {
                let result = get_video_duration(video_path);
                
                // 增加总进度
                progress.inc(1);

                let relative_path = video_path
                    .strip_prefix(&dir)
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|_| video_path.to_string_lossy().to_string());

                result.map(|duration| (relative_path, duration))
            })
            .collect();

        // 处理结果
        let mut video_infos: Vec<VideoInfo> = Vec::new();
        let mut total_duration = Duration::ZERO;

        for result in results {
            match result {
                Ok((relative_path, duration)) => {
                    total_processed_files += 1;
                    total_duration += duration;
                    video_infos.push(VideoInfo {
                        relative_path,
                        duration,
                    });
                }
                Err(_) => {
                    total_failed_files += 1;
                }
            }
        }

        // 按相对路径排序
        video_infos.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));

        // 生成info.md文件
        let md_path = dir.join("info.md");
        generate_markdown(&md_path, &video_infos, total_duration)?;

        // 只保存根目录的总时长
        if dir == root_path {
            root_total_duration = total_duration;
        }
    }

    // 完成进度条
    progress.finish_with_message("分析完成");
    println!();

    // 输出最终统计
    println!();
    println!("{}", style("处理结果统计：").green().bold());
    println!("  处理目录数: {}", style(total_processed_dirs).yellow());
    println!("  成功文件数: {}", style(total_processed_files).green());
    if total_failed_files > 0 {
        println!("  失败文件数: {}", style(total_failed_files).red());
    }
    println!("  总时长: {}", style(format_duration(root_total_duration)).cyan().bold());

    Ok(())
}

/// 收集所有包含视频的目录（包括仅子目录包含视频的情况）
fn collect_all_dirs_with_videos(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut dirs_with_videos = Vec::new();
    collect_dirs_with_videos_impl(dir, &mut dirs_with_videos)?;
    Ok(dirs_with_videos)
}

/// 递归收集所有包含视频的目录
fn collect_dirs_with_videos_impl(
    dir: &Path,
    dirs_with_videos: &mut Vec<PathBuf>,
) -> Result<bool> {
    let mut has_videos_in_this_dir = false;
    let mut has_videos_in_subdirs = false;

    let entries = fs::read_dir(dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // 递归处理子目录
            if collect_dirs_with_videos_impl(&path, dirs_with_videos)? {
                has_videos_in_subdirs = true;
            }
        } else if let Some(ext) = path.extension() {
            let ext_str = ext.to_string_lossy().to_lowercase();
            if VIDEO_EXTENSIONS.contains(&ext_str.as_str()) {
                has_videos_in_this_dir = true;
            }
        }
    }

    // 如果该目录本身有视频，或其子目录有视频，则添加到结果
    if has_videos_in_this_dir || has_videos_in_subdirs {
        dirs_with_videos.push(dir.to_path_buf());
        return Ok(true);
    }

    Ok(false)
}

/// 收集指定目录及其所有子目录中的视频文件
fn collect_all_videos_in_dir(dir: &Path, videos: &mut Vec<PathBuf>) -> Result<()> {
    let entries = fs::read_dir(dir)?;

    for entry in entries {
        let entry = entry?;
        let path = entry.path();

        if path.is_dir() {
            // 递归处理子目录
            collect_all_videos_in_dir(&path, videos)?;
        } else if let Some(ext) = path.extension() {
            let ext_str = ext.to_string_lossy().to_lowercase();
            if VIDEO_EXTENSIONS.contains(&ext_str.as_str()) {
                videos.push(path);
            }
        }
    }

    Ok(())
}


/// 使用 ffprobe 获取视频时长
fn get_video_duration(path: &Path) -> Result<Duration> {
    let output = Command::new("ffprobe")
        .args(&[
            "-v",
            "error",
            "-show_entries",
            "format=duration",
            "-of",
            "csv=p=0",
            path.to_string_lossy().as_ref(),
        ])
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(anyhow!(
            "无法获取视频时长: {}\n错误信息: {}",
            path.display(),
            stderr.trim()
        ));
    }

    let duration_str = String::from_utf8_lossy(&output.stdout)
        .trim()
        .to_string();
    
    let seconds = duration_str.parse::<f64>()
        .map_err(|_| anyhow!(
            "无法解析视频时长: {}，ffprobe 输出: {}",
            path.display(),
            duration_str
        ))?;
    
    Ok(Duration::from_secs_f64(seconds))
}

/// 格式化时长为 hours:minutes:seconds
fn format_duration(duration: Duration) -> String {
    let total_seconds = duration.as_secs();
    let hours = total_seconds / 3600;
    let minutes = (total_seconds % 3600) / 60;
    let seconds = total_seconds % 60;
    format!("{:02}:{:02}:{:02}", hours, minutes, seconds)
}

/// 生成 markdown 文件
fn generate_markdown(
    path: &Path,
    video_infos: &[VideoInfo],
    total_duration: Duration,
) -> Result<()> {
    let mut content = String::new();

    // 添加标题
    content.push_str("# 视频文件统计\n\n");

    // 添加表格
    content.push_str("| 文件 | 时长 |\n");
    content.push_str("|--------|------|\n");

    for info in video_infos {
        let formatted_duration = format_duration(info.duration);
        content.push_str(&format!(
            "| {} | {} |\n",
            info.relative_path, formatted_duration
        ));
    }

    // 添加总时长行
    let total_formatted = format_duration(total_duration);
    content.push_str(&format!("| **总计** | **{}** |\n", total_formatted));

    fs::write(path, content)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_format_duration() {
        let duration = Duration::from_secs(3661);
        assert_eq!(format_duration(duration), "01:01:01");

        let duration = Duration::from_secs(7322);
        assert_eq!(format_duration(duration), "02:02:02");
    }
}
