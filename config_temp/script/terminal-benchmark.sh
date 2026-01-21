#!/usr/bin/env zsh
# @name: tebench
# @category: System
# @description: 终端模拟器性能基准测试（支持 Unicode、Emoji、Nerd Fonts、宽字符等）
# @interpreter: zsh

# ==============================================================================
# Zsh Terminal Emulator Benchmark v3.0 (Fixed Alignment)
# 包含: Unicode, Emoji, Nerd Fonts, Wide-Char, Log Stream, Scrollback
# 修复: 使用 Python unicodedata 算法处理中文字符对齐问题
# ==============================================================================

zmodload zsh/datetime

# 检查 Python 环境
if ! command -v python3 &> /dev/null; then
    echo "错误: 需要安装 python3 才能运行此脚本。"
    exit 1
fi

# 初始化
typeset -A RESULTS
TEST_ORDER=()
TERM_NAME=${TERM_PROGRAM:-$TERM}

# ------------------------------------------------------------------------------
# 辅助函数
# ------------------------------------------------------------------------------
start_timer() {
    START_TIME=$EPOCHREALTIME
}

stop_timer() {
    END_TIME=$EPOCHREALTIME
    ELAPSED=$(( END_TIME - START_TIME ))
    printf "%.4f" $ELAPSED
}

print_header() {
    clear
    echo "\033[1;34m==========================================================\033[0m"
    echo " 正在运行: \033[1;33m$1\033[0m"
    echo " 描述: $2"
    echo "\033[1;34m==========================================================\033[0m"
    sleep 1
}

# ------------------------------------------------------------------------------
# 测试模块 (保持高强度测试内容)
# ------------------------------------------------------------------------------

# 1. 基础吞吐量
test_throughput() {
    local name="1. 纯文本吞吐量 (500MB)"
    local desc="生成大量重复ASCII文本，测试原始渲染管线带宽。"
    print_header "$name" "$desc"
    start_timer
    python3 -c 'data = "A" * 1024 * 8; [print(data) for _ in range(6400)]'
    RESULTS[$name]=$(stop_timer)
    TEST_ORDER+=($name)
}

# 2. Scrollback 压力
test_scrollback() {
    local name="2. Scrollback 压力 (200万行)"
    local desc="短行高频换行，测试终端内存分配、历史缓冲区管理及换行开销。"
    print_header "$name" "$desc"
    start_timer
    python3 -c 'for i in range(2000000): print(i)'
    RESULTS[$name]=$(stop_timer)
    TEST_ORDER+=($name)
}

# 3. 复杂字形渲染
test_unicode() {
    local name="3. Unicode/Emoji/NerdFont渲染"
    local desc="包含 Emoji (🚀), Nerd Font ()。测试字体回退与字形缓存。"
    print_header "$name" "$desc"
    start_timer
    python3 -c '
line = "🚀 Warning \033[1;31m⚠️\033[0m  Linux \033[34m\033[0m Git \033[32m✔\033[0m Success    Note"
for i in range(100000): print(f"{i} {line} {line}")'
    RESULTS[$name]=$(stop_timer)
    TEST_ORDER+=($name)
}

# 4. 混合宽窄字符
test_widechar() {
    local name="4. CJK 宽窄字符混合排版"
    local desc="中英文混合输出，测试终端的栅格对齐(Grid Alignment)计算能力。"
    print_header "$name" "$desc"
    start_timer
    python3 -c '
line = "测试 text 宽度 width 对齐 alignment 12345 标点。"
for i in range(100000): print(f"{i:06d} | {line} | {line}")'
    RESULTS[$name]=$(stop_timer)
    TEST_ORDER+=($name)
}

# 5. 模拟实时日志流
test_log_stream() {
    local name="5. 模拟实时日志流 (高频Flush)"
    local desc="模拟 tail -f，强制每行刷新，测试 IO 延迟。"
    print_header "$name" "$desc"
    start_timer
    python3 -c '
import sys
line = "[INFO] 2023-10-01 12:00:00 - Processing request ID: awd-123-mk2"
for i in range(50000):
    sys.stdout.write(f"{i} {line}\n")
    if i % 5 == 0: sys.stdout.flush()'
    RESULTS[$name]=$(stop_timer)
    TEST_ORDER+=($name)
}

# 6. 全屏重绘
test_redraw() {
    local name="6. 全屏重绘 (Vim/Tmux模拟)"
    local desc="光标乱序移动与背景色覆盖，测试 GPU 重绘性能。"
    print_header "$name" "$desc"
    clear
    start_timer
    python3 -c '
import sys, random
rows=20; cols=80; colors=[31,32,33,34,35,36,91,92,93]
for i in range(20000):
    sys.stdout.write(f"\033[{random.randint(1,rows)};{random.randint(1,cols)}H\033[{random.choice(colors)}m█\033[0m")
print("\033[H\033[2J")'
    RESULTS[$name]=$(stop_timer)
    TEST_ORDER+=($name)
}

# ==============================================================================
# 执行逻辑
# ==============================================================================

echo "\033[1;31m警告: 准备开始大规模压力测试...\033[0m"
sleep 2

test_throughput
test_scrollback
test_unicode
test_widechar
test_log_stream
test_redraw

# ==============================================================================
# 结果输出 (使用 Python 进行完美的表格对齐)
# ==============================================================================
clear
echo "\n"

# 将结果写入临时变量，传递给 Python
# 格式: 测试名|耗时
RAW_DATA=""
TOTAL_TIME=0
for test_name in $TEST_ORDER; do
    time_val=${RESULTS[$test_name]}
    RAW_DATA+="${test_name}|${time_val}\n"
    TOTAL_TIME=$(( TOTAL_TIME + time_val ))
done

# 使用 Python 处理对齐打印
# 这里嵌入了一段 Python 脚本，专门处理中文字符宽度的对齐问题
python3 -c '
import sys
import unicodedata

# 获取输入的原始数据
raw_data = """'"$RAW_DATA"'""".strip().split("\n")
term_name = "'"$TERM_NAME"'"
total_time = float("'"$TOTAL_TIME"'")

def get_visual_width(s):
    """计算字符串的视觉宽度，中文算2格，英文算1格"""
    width = 0
    for char in s:
        # W=Wide, F=Fullwidth, A=Ambiguous(通常在终端也是宽字符)
        if unicodedata.east_asian_width(char) in ("W", "F", "A"):
            width += 2
        else:
            width += 1
    return width

def print_line(col1, col2, color_code=""):
    # 目标宽度
    w1_target = 40
    w2_target = 15
    
    # 计算填充空格
    pad1 = " " * (w1_target - get_visual_width(col1))
    pad2 = " " * (w2_target - get_visual_width(col2))
    
    reset = "\033[0m"
    print(f"| {col1}{pad1} | {color_code}{col2}{pad2}{reset} |")

print("\033[1;34m" + "#"*64 + "\033[0m")
print(f"                \033[1;37mBenchmark Report: {term_name}\033[0m")
print("\033[1;34m" + "#"*64 + "\033[0m")

# 表头
print("\033[1;30m| Test Case                                | Time (s)        |\033[0m")
print("|" + "-"*42 + "|" + "-"*17 + "|")

for item in raw_data:
    if not item: continue
    name, time_str = item.split("|")
    time_val = float(time_str)
    
    # 颜色评级
    color = "\033[31m" # Red (Slow)
    if time_val < 2.0:
        color = "\033[32m" # Green (Fast)
    elif time_val < 8.0:
        color = "\033[33m" # Yellow (Avg)
        
    print_line(name, f"{time_val:.4f} s", color)

print("|" + "-"*42 + "|" + "-"*17 + "|")
print_line("Total Time (总耗时)", f"{total_time:.4f} s", "\033[1;37m")
print("\033[1;34m" + "#"*64 + "\033[0m")
'
