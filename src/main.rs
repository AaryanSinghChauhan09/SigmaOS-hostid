#![forbid(unsafe_code)]
use std::env;
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.iter().any(|a| a == "--help" || a == "--version") {
        if args.iter().any(|a| a == "--help") {
            println!("Usage: hostid\n\nPrint the numeric host identifier (from the system machine-id).\n\n      --help        display this help and exit\n      --version     output version information and exit");
        } else {
            println!("hostid (SigmaOS) 0.1.0\nLicense GPLv3+: GNU GPL version 3 or later.\nThis is free software: you are free to change and redistribute it.\nThere is NO WARRANTY, to the extent permitted by law.\n\nWritten by Jim Meyering.");
        }
        return ExitCode::SUCCESS;
    }
    if !args.is_empty() {
        eprintln!("hostid: extra operand '{}'", args[0]);
        eprintln!("Try 'hostid --help' for more information.");
        return ExitCode::from(1);
    }
    match sigmaos_hostid::hostid() {
        Ok(id) => {
            println!("{id}");
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("hostid: {e}");
            ExitCode::from(1)
        }
    }
}
