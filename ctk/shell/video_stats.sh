#!/bin/bash

# 生成视频统计的函数
generate_video_stats() {
  local folder="$1"
  local temp_file="$folder/video_stats_temp.md"
  local total_duration=0

  # 导出标题行到临时文件
  echo "| Video file name | Duration |" > "$temp_file"
  echo "| ----------- | ---- |" >> "$temp_file"

  # 使用进程替换而不是管道来避免子shell
  while IFS= read -r video_file; do
    duration=$(mediainfo --Inform="General;%Duration%" "$video_file" 2>/dev/null)
    if [ -n "$duration" ]; then
      seconds=$(printf "%.0f" "$(echo "$duration / 1000" | bc -l)")
      # 调试：检查 duration 和 seconds 的值
      echo "Video: $video_file, Duration (ms): $duration, Seconds: $seconds"
      
      filename=$(basename "$video_file")
      formatted_duration=$(printf "%02d:%02d:%02d" $((seconds/3600)) $((seconds%3600/60)) $((seconds%60)))
      echo "| $filename | $formatted_duration |" >> "$temp_file"
      
      total_duration=$((total_duration + seconds))
    else
      echo "Warning: No duration found for $video_file"
    fi
  done < <(find "$folder" -type f | sort)


  # 输出总视频时间到临时文件
  total_hours=$((total_duration / 3600))
  total_minutes=$((total_duration % 3600 / 60))
  total_seconds=$((total_duration % 60))
  formatted_total_duration=$(printf "%d:%02d:%02d" "$total_hours" "$total_minutes" "$total_seconds")

  echo "| Summation | $formatted_total_duration |" >> "$temp_file"

  cp "$temp_file" "$folder/video_stats.md"
  rm "$temp_file"
}

# 提示用户输入主文件夹路径
read -p "Please enter the main folder path: " main_folder_path

# 检查主文件夹是否存在
if [ ! -d "$main_folder_path" ]; then
  echo "The main folder does not exist or the path is invalid."
  exit 1
fi

# 检查 MediaInfo 是否已安装
if ! command -v mediainfo &> /dev/null; then
  echo "MediaInfo is not installed. Please install it and try again."
  exit 1
fi

# 遍历主文件夹及其子文件夹并生成视频信息
find "$main_folder_path" -type d | sort | while IFS= read -r folder; do
  generate_video_stats "$folder"
done

echo "Completed, video information has been saved to the video_stats.md file in the main folder and its subfolders"