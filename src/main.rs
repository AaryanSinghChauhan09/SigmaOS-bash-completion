#![forbid(unsafe_code)]
//! bash-completion — programmable completion engine for bash.
//!
//! Commands:
//!   complete <words...>   Print completion candidates for a command line
//!   __complete <line> <point>  Internal: newline-separated candidates
//!   script [--binary NAME]      Emit an installable bash completion script
//!   specs                       List registered completion commands

use bash_completion::{default_specs, CompletionEngine};
use std::process::ExitCode;

fn engine() -> CompletionEngine {
    let mut e = CompletionEngine::new();
    e.register_all(default_specs());
    e
}

fn print_candidates(comps: Vec<bash_completion::Completion>, with_desc: bool) {
    for c in comps {
        if with_desc && !c.description.is_empty() {
            println!("{}\t{}", c.text, c.description);
        } else {
            println!("{}", c.text);
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some(cmd) = args.first() else {
        eprintln!("usage: bash-completion <complete|script|specs> [args]");
        return ExitCode::from(2);
    };
    let eng = engine();
    match cmd.as_str() {
        "complete" => {
            let line = args[1..].join(" ");
            let comps = eng.complete(&line, line.len());
            print_candidates(comps, false);
            ExitCode::SUCCESS
        }
        "__complete" => {
            if args.len() < 3 {
                eprintln!("usage: bash-completion __complete <line> <point>");
                return ExitCode::from(2);
            }
            let line = &args[1];
            let point: usize = args[2].parse().unwrap_or(line.len());
            let truncated = line.get(..point.min(line.len())).unwrap_or(line);
            let comps = eng.complete(truncated, point.min(line.len()));
            print_candidates(comps, false);
            ExitCode::SUCCESS
        }
        "script" => {
            let binary = args
                .iter()
                .position(|a| a == "--binary")
                .and_then(|i| args.get(i + 1))
                .cloned()
                .unwrap_or_else(|| "bash-completion".to_string());
            print!("{}", eng.bash_script(&binary));
            ExitCode::SUCCESS
        }
        "specs" => {
            for c in eng.commands() {
                println!("{c}");
            }
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unknown command: {other}");
            ExitCode::from(2)
        }
    }
}
