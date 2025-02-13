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
        let command: Vec<_> = input.trim().split(' ').collect();

        match command[..] {
            ["exit", code] => std::process::exit(code.parse::<i32>().unwrap()),
            ["echo", ..] => println!("{}", command[1..].join(" ")),
            ["type", ..] => match command[1] {
                "exit" | "echo" | "type" => println!("{} is a shell builtin", command[1]),
                _ => println!("{}: not found", command[1]),
            }, 
            _ => println!("{}: command not found", input.trim()),
        };
        input.clear();
    }
}
