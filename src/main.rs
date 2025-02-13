#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    loop {
        print!("$ ");
        stdout.flush().unwrap();

        // Wait for user input
        stdin.read_line(&mut input).unwrap();

        match input.trim() {
            "exit 0" => std::process::exit(0),
            input if input.starts_with("echo") => println!("{}", &input[5..]),
            &_ => {
                println!("{}: command not found", input.trim());
            }
        }
        input.clear();
    }
}
