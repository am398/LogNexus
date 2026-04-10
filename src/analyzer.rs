use crate::models::LogEntry;
use crate::parser::parse_line;
use rayon::prelude::*;
use std::fs::File;
use std::time::Instant;
use std::io::{self, BufRead, BufReader, Seek, SeekFrom};
use std::collections::HashMap;
use memmap2::Mmap;
use notify::{Watcher, RecursiveMode, recommended_watcher};
use std::path::Path;
use colored::*;

pub fn analyze_log(file_path: &str) -> io::Result<Vec<LogEntry>> {
    println!(" Advanced Analysis: Memory mapping {}...", file_path);
    let start_time = Instant::now();

    let file = File::open(file_path)?;
    let mmap = unsafe { Mmap::map(&file)? };
    
    // Convert mmap to lines efficiently
    let content = String::from_utf8_lossy(&mmap);
    let lines: Vec<&str> = content.lines().collect();
    let total_lines = lines.len();

    println!("Parsing {} lines...", total_lines);
    let analysis_start = Instant::now();

    // 1. Parallel collection of raw issues
    let raw_entries: Vec<LogEntry> = lines
        .par_iter()
        .enumerate() 
        .filter_map(|(index, line)| {
            if let Some(mut entry) = parse_line(index + 1, line) {
                // Capture context: 3 lines before
                let start_ctx = index.saturating_sub(3);
                entry.context = lines[start_ctx..index]
                    .iter()
                    .map(|s| s.to_string())
                    .collect();
                
                // Simple "Automated Fix" Knowledge Base
                entry.suggested_fix = match entry.message.to_lowercase() {
                    m if m.contains("glue_layer.so") => Some("Missing library! Check if 'lib32-rdkservices' is properly installed in your Yocto image.".to_string()),
                    m if m.contains("address already in use") => Some("Stop the conflicting process or change the dropbear port.".to_string()),
                    m if m.contains("assert") => Some("Possible race condition. Check multi-threading logic in the cited file.".to_string()),
                    m if m.contains("av_acquire_failure") || m.contains("failed to acquire decoders") => Some("Hardware Resource Conflict: Another process is holding the VDISP/AOP resources.".to_string()),
                    m if m.contains("anom_abend") || m.contains("sig=11") => Some("Segmentation Fault detected. Check for null pointers or memory corruption in the crashing component.".to_string()),
                    m if m.contains("classcastexception") => Some("Java IMW Error: Incompatible data model types. Check the GlobalDataModelProcessor logic.".to_string()),
                    _ => None,
                };

                Some(entry)
            } else {
                None
            }
        })
        .collect();

    // 2. Deduplication & Grouping
    let mut grouped_errors: HashMap<String, LogEntry> = HashMap::new();
    
    for entry in raw_entries {
        let key = format!("{:?}-{}", entry.level, entry.message);
        grouped_errors
            .entry(key)
            .and_modify(|e| e.count += 1)
            .or_insert(LogEntry {
                count: 1,
                ..entry
            });
    }

    let mut final_results: Vec<LogEntry> = grouped_errors.into_values().collect();
    final_results.sort_by_key(|e| e.line_number);

    println!("✨ Analysis complete in {:?}.", analysis_start.elapsed());
    Ok(final_results)
}

pub fn process_stdin() -> io::Result<()> {
    println!("{}", "🚀 Mode: Stdin Pipe (Listening for logs...)".green().bold());
    let stdin = io::stdin();
    let reader = stdin.lock();
    
    for (index, line_result) in reader.lines().enumerate() {
        if let Ok(line) = line_result {
            if let Some(entry) = parse_line(index + 1, &line) {
                println!("{}", entry);
            }
        }
    }
    Ok(())
}

pub fn watch_log(file_path: &str) -> io::Result<()> {
    let mut file = File::open(file_path)?;
    let mut pos = file.metadata()?.len();
    
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = recommended_watcher(move |res| {
        let _ = tx.send(res);
    }).map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    watcher.watch(Path::new(file_path), RecursiveMode::NonRecursive)
        .map_err(|e| io::Error::new(io::ErrorKind::Other, e))?;

    println!("Live Mode: Monitoring {}...", file_path.cyan());

    loop {
        match rx.recv() {
            Ok(Ok(event)) if event.kind.is_modify() => {
                file.seek(SeekFrom::Start(pos))?;
                let reader = BufReader::new(&file);
                
                for line_result in reader.lines() {
                    if let Ok(line) = line_result {
                        if let Some(entry) = parse_line(0, &line) {
                            println!("{}", entry);
                        }
                    }
                }
                pos = file.stream_position()?;
            }
            Ok(Err(e)) => eprintln!("Watcher error: {:?}", e),
            _ => {}
        }
    }
}