use clap::{Parser, Subcommand};

/// 命令行参数结构体
#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
pub struct Args {
    /// 输入文件名
    #[arg(short, long)]
    pub input: String,

    /// 输出文件名（可选）
    #[arg(short, long)]
    pub output: Option<String>,

    /// 查看版本（可选）
    #[arg(short, long)]
    pub version: Option<String>,

    /// 帮助（可选）
    #[arg(short, long)]
    pub help: Option<String>,
    // 是否启用调试模式
    // #[arg(short, long, default_value_t = false)]
    // pub debug: bool,
}

// #[command(author, version, about)]
#[derive(Parser)]
#[command(
    author = "ydaqiong <ydaqiong@gmail.com>",
    version = "1.0.0",
    about = "Multi functional file operation tool",
    long_about = r#"
Multi functional file compression tool
Support the following functions:
  • Asar file processing (Electron format)
  • Universal compressed file processing

Usage example:
  • ynd asar -i input_path -o output.asar    # Package directory as asar
  • ynd asar -i app.asar -o output_path      # Unpack Asar file
  • ynd unzip -m extract  -i xxx.zip -o output_path -p password  # extract files
  • ynd unzip -m compress -i input_path -o output_path/xxx.zip -p password  # Compress files
"#,
    after_help = "For more information, please visit: https://github.com/yndgroup/tooly"
)]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Asar decompresses/packages files
    Asar {
        //  input parameter
        #[arg(
            short,
            long,
            value_name = "INPUT",
            help = "Enter the path of the file or directory"
        )]
        input: String,

        // output parameter
        #[arg(
            short,
            long,
            value_name = "OUTPUT",
            help = "Path to output file or directory"
        )]
        output: Option<String>,
    },
    /// Unzip decompression/packaging files similar to 7zip
    Unzip {
        //  input parameter
        #[arg(
            short,
            long,
            value_name = "INPUT",
            help = "Enter the path of the file or directory"
        )]
        input: String,

        // output parameter
        #[arg(
            short,
            long,
            value_name = "OUTPUT",
            help = "Path to output file or directory"
        )]
        output: String,

        // password parameter
        #[arg(
            short,
            long,
            value_name = "PASSWORD",
            help = "Compress password, can be empty"
        )]
        password: Option<String>,
    },
}
