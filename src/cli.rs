use clap::{ArgAction, Parser, Subcommand};

#[derive(Parser, Debug)]
#[command(
    name = "ctk",
    about = "CTK: 可热拓展的命令行工具包",
    version,
    author,
    disable_help_flag = true,
    disable_help_subcommand = true,
    disable_version_flag = true
)]
pub struct Cli {
    /// 列出所有工具，按类别分组
    #[arg(short, long)]
    pub list: bool,

    /// 显示帮助信息
    #[arg(short = 'h', long = "help", action = ArgAction::Help, help = "显示帮助信息")]
    pub help: Option<bool>,

    /// 显示版本信息
    #[arg(short = 'V', long = "version", action = ArgAction::Version, help = "显示版本信息")]
    pub version: Option<bool>,

    /// 通过名称（或子命令）执行工具
    #[command(subcommand)]
    pub command: Option<Commands>,

    /// 直接执行工具并传递参数
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// 打开配置目录
    Config,

    /// 初始化配置目录
    Init {
        /// 自动确认，跳过警告提示
        #[arg(short, long)]
        yes: bool,
    },
}

impl Cli {
    /// 检查是否以交互模式运行（无参数）
    pub fn is_interactive(&self) -> bool {
        !self.list && self.command.is_none() && self.args.is_empty()
    }

    /// 如果请求直接执行工具，获取工具名称
    pub fn tool_name(&self) -> Option<&str> {
        self.args.first().map(|s| s.as_str())
    }

    /// 获取工具参数（不包括工具名称）
    pub fn tool_args(&self) -> &[String] {
        self.args.get(1..).unwrap_or(&[])
    }
}
