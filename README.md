# CTK - Corlius' CLI ToolKit

<div align="center">

**🛠️ 可热拓展的命令行工具包**

一个用 Rust 构建的高性能、可扩展的命令行工具集管理系统

</div>

## 特性

- 🚀 **高性能**: 基于 Rust 开发，充分利用并行处理能力
- 🔌 **热拓展**: 支持动态添加自定义工具（Shell/Python），无需重新编译
- 🎨 **交互式 TUI**: 优雅的终端用户界面，键盘导航，轻松选择工具

## 安装

### 从源码构建

```bash
# 克隆仓库
git clone https://github.com/corlius/Corlius_CLI_ToolKit.git
cd Corlius_CLI_ToolKit

# 构建项目
cargo build --release

# 将可执行文件添加到 PATH
cp target/release/ctk /usr/local/bin/
```

## 快速开始

### 初始化配置

首次使用时需要初始化配置目录：

```bash
ctk init
```

这将完全初始化配置目录和默认配置文件。

### 交互使用

直接运行 `ctk` 进入交互式菜单：

```bash
ctk
```

使用上下方向键选择工具，按 `Enter` 执行，按 `Esc` 退出，键入文字进行搜索。

### 命令模式

```bash
# 列出所有可用工具
ctk --list

# 直接执行工具
ctk viddue /path/to/videos
ctk figconv /path/to/images

# 查看帮助
ctk --help

# 查看版本
ctk --version
```

### 管理配置及热拓展脚本

```bash
# 打开配置目录
ctk config
```
可通过配置目录下的 `config.toml` 配置本工具。

可在配置目录下的 script 子目录中添加自定义脚本（Shell 或 Python）。

---

<div align="center">

**用 🦀 Rust 构建**

</div>
