use clap::Parser;
use std::fs;
use std::process::Command;

#[derive(Parser)]
struct Args {
    file: String,
}

fn main() {
    let args = Args::parse();

    let status = Command::new("shc")
        .arg("-f")
        .arg(&args.file)
        .status()
        .expect("failed to run shc");

    eprintln!("shc exited with: {}", status);
}