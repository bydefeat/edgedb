//! Command-line runner: executes an EdgeQL script given as arguments or on stdin.
//!
//! ```text
//! cargo run --bin edgedb -- "select 1 + 2;"
//! echo "select 1 + 2;" | cargo run --bin edgedb
//! ```

use std::io::Read;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.iter().any(|a| a == "-h" || a == "--help") {
        println!("usage: edgedb [QUERY...]   (reads the query from stdin when none is given)");
        return ExitCode::SUCCESS;
    }
    let src = if args.is_empty() {
        let mut s = String::new();
        if let Err(e) = std::io::stdin().read_to_string(&mut s) {
            eprintln!("error: cannot read stdin: {e}");
            return ExitCode::FAILURE;
        }
        s
    } else {
        args.join(" ")
    };
    match edgedb_engine::run(&src) {
        Ok(results) => {
            for r in results {
                println!("{r}");
            }
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("{}", e.render(&src));
            ExitCode::FAILURE
        }
    }
}
