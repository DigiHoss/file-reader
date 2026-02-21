

use std::fs::File;
use std::env;
use std::io::{self, BufRead, BufReader};
// Utilities from `std::io` used for reading input and buffering.
//
// - `std::io` (imported as `io`): common I/O types and helpers such as `Result`, `stdin`, and basic I/O error handling.
// - `BufRead`: trait that provides buffered reading helpers like `read_line` and `lines` for convenient line-by-line input.
// - `BufReader`: a buffered reader wrapper that improves read performance for any `Read` implementor by reducing system calls and enabling `BufRead` methods.


fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Failed, Usage: cargo run <file_path> [--lines] [--search <keyword>]");
    }

    let file_path: &String = &args[1];
    let show_lines: bool = args.contains(&"--lines".to_string());
    let keyword = if let Some(pos) = args.iter().position(|x| x == "--search") {
        args.get(pos + 1)
    } else {
         None
    };


    let file = match File::open(file_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("Failed to open file: {}", e);
            return;
        }
    };

    let reader = BufReader::new(file);
    

    for (i, line) in reader.lines().enumerate() {
        let line = line.unwrap();
        let matched: bool = keyword.map_or(true, |k| line.contains(k));

        if matched {
            if show_lines {
                println!("{}: {}", i+1, line);
            } else {
                println!("{}", line);
            }
        }
    }


    

}

