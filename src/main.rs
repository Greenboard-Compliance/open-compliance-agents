mod catalog;
mod schema;
mod validate;

use std::env;
use std::path::PathBuf;
use std::process;

fn repo_root() -> PathBuf {
    env::current_dir().unwrap_or_else(|err| {
        eprintln!("Failed to determine current directory: {err}");
        process::exit(1);
    })
}

fn print_usage() {
    eprintln!("Usage: cargo run -- <validate|build-catalog>");
}

fn main() {
    let mut args = env::args().skip(1);
    let Some(command) = args.next() else {
        print_usage();
        process::exit(1);
    };
    if args.next().is_some() {
        print_usage();
        process::exit(1);
    }

    let root = repo_root();

    match command.as_str() {
        "validate" => match validate::validate_repo(&root) {
            Ok(count) => {
                println!("Validated {count} agent files and catalog.json cleanly.");
            }
            Err(errors) => {
                eprintln!("Validation failed ({} issue(s)):", errors.len());
                for error in errors {
                    eprintln!("  - {error}");
                }
                process::exit(1);
            }
        },
        "build-catalog" => {
            if let Err(err) = catalog::write_catalog(&root) {
                eprintln!("Failed to build catalog.json: {err}");
                process::exit(1);
            }
        }
        _ => {
            print_usage();
            process::exit(1);
        }
    }
}
