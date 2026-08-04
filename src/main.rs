use std::env;
use std::path::{PathBuf};
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashSet;

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();

    if args.is_empty() {
        eprintln!("Missing file to cat");
        std::process::exit(1);
    }

    let (potential_file_paths, flags) = extract_flags(args);

    let files_result = extract_files(potential_file_paths);

    if let Err(errors) = files_result {
        for error in errors {
            eprintln!("{error}");
        }
        std::process::exit(1);
    }

    let files = files_result.unwrap();

    if files.is_empty() {
        eprintln!("A file must be provided");
        std::process::exit(1);
    }

    print_files(files, flags);
}


fn extract_flags(mut args: Vec<String>) -> (Vec<String>, HashSet<String>) {
    let mut flags = HashSet::new();

    args.retain(|item| {
        if item.starts_with('-') && item.len() > 1 {
            flags.insert(item.clone());
            false
        } else {
            true
        }
    });

    (args, flags)
}

fn extract_files(potential_file_paths: Vec<String>) -> Result<Vec<File>, Vec<String>> {
    let mut files: Vec<File> = Vec::new();
    let mut errors: Vec<String> = Vec::new();

    for file_path in potential_file_paths {
        let file_path_clone = file_path.clone();
        let path = PathBuf::from(file_path);

        if !path.exists() {
            errors.push(format!("{}: File does not exist", file_path_clone).to_string());
            continue;
        } else if !path.is_file() {
            let kind = if path.is_dir() {
                "directory"
            } else if path.is_symlink() {
                "symoblic link"
            } else {
                "unknown (socket/pipe/device)?"
            };

            errors.push(format!("{}: Path is exists but the file is a '{}'", file_path_clone, kind).to_string());
            continue;
        } 

        let file_pointer = File::open(path);

        match file_pointer {
            Err(e) => {
                errors.push(format!("{}: Cannot open file: {}", file_path_clone, e).to_string());
            },
            Ok(file) => {
                files.push(file);
            }
        }
    }

    if !errors.is_empty() {
        return Err(errors)
    }

    return Ok(files);
}

fn print_files(files: Vec<File>, flags: HashSet<String>) {
    let line_numbering = flags.contains("-n");
    let display_ending = flags.contains("-e");

    let format_line = |content: String, l_num: usize| {
        let original_content = content.clone();
        let mut output = content;

        if line_numbering {
            output = format!("{:>4}\t{}", l_num, output);
        }

        if display_ending && !original_content.is_empty() {
            output = format!("{}$", output);
        }

        return output;
    };

    let total_files = files.len();

    for (index, file) in files.into_iter().enumerate() {
        let reader = BufReader::new(file);
        
        for (index, line) in reader.lines().enumerate() {
            match line {
                Ok(content) => {
                    println!("{}", format_line(content, index + 1))
                },
                Err(e) => {
                    let formatted_error = format_line(
                        format!(
                            "----Error reading line: {}", 
                            e
                        ),
                        index + 1
                    );
                    eprint!("{}", formatted_error)
                },
            }
        }

        if index < total_files - 1 {
            for _ in 0..5 {
                println!();
            }
        }
    }
}