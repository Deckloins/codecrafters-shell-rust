use pathsearch::find_executable_in_path;
#[allow(unused_imports)]
use std::io::{self, Write};

fn main() {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut input = String::new();

    const CMDS: [&str; 3] = ["echo", "exit", "type"];

    loop {
        print!("$ ");
        stdout.flush().unwrap();

        // Wait for user input
        stdin.read_line(&mut input).unwrap();
        let command: Vec<_> = input.trim().split(' ').collect();

        match command[..] {
            ["exit", code] => std::process::exit(code.parse::<i32>().unwrap()),
            ["echo", ..] => println!("{}", command[1..].join(" ")),
            ["type", ..] => {
                for arg in command[1].split_ascii_whitespace() {
                    if CMDS.contains(&arg) {
                        println!("{} is a shell builtin", command[1])
                    } else if let Some(path) = find_executable_in_path(arg) {
                        println!("{} is {}", arg, path.to_str().unwrap());
                    } else {
                        println!("{}: not found", arg);
                    }
                }
            }
            _ => println!("{}: command not found", input.trim()),
        }


        input.clear();
    }
}
