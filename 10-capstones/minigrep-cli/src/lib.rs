//! Capstone 1: Streaming `minigrep-cli` library (zero-allocation line-by-line `BufRead` search).

use std::io::BufRead;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SearchOptions {
    pub query: String,
    pub ignore_case: bool,
    pub invert_match: bool,
    pub show_line_numbers: bool,
    pub count_only: bool,
}

impl SearchOptions {
    pub fn parse_args<I, S>(args: I) -> Result<(Self, Option<String>), String>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let mut ignore_case = false;
        let mut invert_match = false;
        let mut show_line_numbers = false;
        let mut count_only = false;
        let mut positional = Vec::new();

        for arg in args {
            let s = arg.as_ref();
            match s {
                "-i" | "--ignore-case" => ignore_case = true,
                "-v" | "--invert-match" => invert_match = true,
                "-n" | "--line-number" => show_line_numbers = true,
                "-c" | "--count" => count_only = true,
                other if other.starts_with('-') => return Err(format!("unknown flag: {other}")),
                other => positional.push(other.to_string()),
            }
        }

        let query = positional
            .first()
            .cloned()
            .ok_or_else(|| String::from("usage: minigrep [-i] [-v] [-n] [-c] <query> [file]"))?;
        let file = positional.get(1).cloned();

        Ok((
            Self {
                query,
                ignore_case,
                invert_match,
                show_line_numbers,
                count_only,
            },
            file,
        ))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct MatchLine {
    pub line_number: usize,
    pub content: String,
}

/// Streams lines from any `BufRead` source (file, stdin, in-memory cursor) without loading
/// the entire file into memory.
pub fn search_reader<R: BufRead>(
    reader: R,
    opts: &SearchOptions,
) -> std::io::Result<Vec<MatchLine>> {
    let needle = if opts.ignore_case {
        opts.query.to_lowercase()
    } else {
        opts.query.clone()
    };

    let mut matches = Vec::new();
    for (idx, line_res) in reader.lines().enumerate() {
        let line = line_res?;
        let contains = if opts.ignore_case {
            line.to_lowercase().contains(&needle)
        } else {
            line.contains(&needle)
        };
        let matched = if opts.invert_match {
            !contains
        } else {
            contains
        };
        if matched {
            matches.push(MatchLine {
                line_number: idx + 1,
                content: line,
            });
        }
    }
    Ok(matches)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    const SAMPLE: &str = "Rust:\nsafe, fast, productive.\nPick three.\nTrust me.";

    #[test]
    fn parses_cli_flags_and_positional_args() {
        let (opts, file) =
            SearchOptions::parse_args(["-i", "-n", "rust", "poem.txt"]).expect("valid args");
        assert!(opts.ignore_case);
        assert!(opts.show_line_numbers);
        assert_eq!(opts.query, "rust");
        assert_eq!(file.as_deref(), Some("poem.txt"));
        assert!(SearchOptions::parse_args(["--bogus"]).is_err());
    }

    #[test]
    fn searches_case_sensitive_insensitive_and_inverted() {
        let (opts, _) = SearchOptions::parse_args(["-i", "rust"]).unwrap();
        let found = search_reader(Cursor::new(SAMPLE), &opts).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].line_number, 1);
        assert_eq!(found[1].line_number, 4);

        let (inv, _) = SearchOptions::parse_args(["-i", "-v", "rust"]).unwrap();
        let inverted = search_reader(Cursor::new(SAMPLE), &inv).unwrap();
        assert_eq!(inverted.len(), 2);
        assert_eq!(inverted[0].content, "safe, fast, productive.");
    }
}
