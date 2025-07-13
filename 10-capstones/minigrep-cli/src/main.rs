use std::env;
use std::fs::File;
use std::io::{self, BufReader};
use std::process::ExitCode;

use minigrep_cli::{search_reader, SearchOptions};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let (opts, file_path) = match SearchOptions::parse_args(&args) {
        Ok(parsed) => parsed,
        Err(msg) => {
            eprintln!("error: {msg}");
            return ExitCode::from(2);
        }
    };

    let result = match file_path {
        Some(path) => File::open(&path).and_then(|f| search_reader(BufReader::new(f), &opts)),
        None => search_reader(io::stdin().lock(), &opts),
    };

    match result {
        Ok(matches) => {
            if opts.count_only {
                println!("{}", matches.len());
            } else {
                for m in &matches {
                    if opts.show_line_numbers {
                        println!("{}:{}", m.line_number, m.content);
                    } else {
                        println!("{}", m.content);
                    }
                }
            }
            if matches.is_empty() {
                ExitCode::from(1)
            } else {
                ExitCode::SUCCESS
            }
        }
        Err(err) => {
            eprintln!("io error: {err}");
            ExitCode::from(2)
        }
    }
}
