use clap::Parser;

#[derive(Parser, Debug)]
#[command(author, version, about = "A high-performance build log analyzer", long_about = None)]
pub struct Args {
    /// Path to the build log file
    #[arg(short, long)]
    pub file: Option<String>,

    /// Only show FATAL errors
    #[arg(long, default_value_t = false)]
    pub strict: bool,

    /// Output results in JSON format
    #[arg(long, default_value_t = false)]
    pub json: bool,

    /// Watch the file for new entries in real-time
    #[arg(long, default_value_t = false)]
    pub live: bool,
}