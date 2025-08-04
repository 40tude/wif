// src/search.rs

use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::Path;
use walkdir::WalkDir;

/// Search for the word in all files with the given extension
pub fn search_in_files(word: &str, ext: &str, show_all: bool, case_insensitive: bool) -> Result<(), Box<dyn std::error::Error>> {
    for entry in WalkDir::new(".").into_iter().filter_map(Result::ok) {
        let path = entry.path();
        if path.is_file() && path.extension().map(|e| e == ext).unwrap_or(false) {
            let lines = find_occurrences(path, word, case_insensitive)?;
            if !lines.is_empty() {
                let to_show = if show_all { lines } else { vec![lines[0]] };
                for line in to_show {
                    println!("{}: line {}", path.display(), line);
                }
            }
        }
    }
    Ok(())
}

/// Find the line numbers of the occurrence of the word in the file
pub fn find_occurrences(path: &Path, word: &str, case_insensitive: bool) -> Result<Vec<usize>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let mut result = Vec::new();

    for (index, line) in BufReader::new(file).lines().enumerate() {
        let line = line?;
        let found = if case_insensitive {
            line.to_lowercase().contains(&word.to_lowercase())
        } else {
            line.contains(word)
        };
        if found {
            result.push(index + 1);
        }
    }
    Ok(result)
}
