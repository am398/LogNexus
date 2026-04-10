mod cli;
mod models;
mod parser;
mod analyzer;
use colored::*;

use clap::Parser;
use cli::Args;

fn main() {
    let args = Args::parse();

    // Handle Stdin/Pipe mode if no file is provided
    if args.file.is_none() {
        if let Err(err) = analyzer::process_stdin() {
            eprintln!("{}: {}", "Pipe processing failed".red().bold(), err);
            std::process::exit(1);
        }
        return;
    }

    let file_path = args.file.unwrap();

    if args.live {
        if let Err(err) = analyzer::watch_log(&file_path) {
            eprintln!("{}: {}", "Watcher failed".red().bold(), err);
            std::process::exit(1);
        }
        return;
    }

    let errors = match analyzer::analyze_log(&file_path) {
        Ok(e) => e,
        Err(err) => {
            eprintln!("{}: {}", "Error reading file".red().bold(), err);
            std::process::exit(1);
        }
    };

    if args.json {
        let json = serde_json::to_string_pretty(&errors).unwrap();
        println!("{}", json);
        return;
    }

    println!("\n=== Analysis Results ===");
    if errors.is_empty() {
        println!("No errors found! The build looks clean.");
        return;
    }

    let mut display_count = 0;
    for error in errors {
        // Apply strict filtering if requested
        if args.strict && !matches!(error.level, models::LogLevel::Fatal) {
            continue;
        }
        println!("{}", error);
        display_count += 1;
    }

    println!("\nTotal critical issues found: {}", display_count);
}