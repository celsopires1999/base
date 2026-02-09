use std::{
    env,
    fs::File,
    io::{BufRead, BufReader},
};

use simple_grep::Config;

fn grep(reader: &mut BufReader<File>, pattern: &str, case_insensitive: bool) {
    let mut line = String::new();

    while let Ok(bytes_read) = reader.read_line(&mut line) {
        if bytes_read == 0 {
            break;
        }

        let matched: bool;

        if case_insensitive {
            matched = line.to_lowercase().contains(&pattern.to_lowercase());
        } else {
            matched = line.contains(&pattern);
        }

        if matched {
            print!("{}", line);
        }

        line.clear();
    }
}

fn grep_file(file: &str, config: &Config) {
    match File::open(file) {
        Ok(f) => {
            let mut reader = BufReader::new(f);
            grep(&mut reader, &config.pattern, config.case_insensitive);
        }
        Err(e) => {
            eprintln!("Could not open file '{}': {}", file, e)
        }
    }
}

fn main() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let config = Config::new(&args)?;

    for file in &config.files {
        grep_file(file, &config);
    }

    Ok(())
}
