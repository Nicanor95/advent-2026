use std::io::{Write};
use std::process;

use crate::puzzle::{Dayone, HasMenu, Daytwo, Daythree};

mod puzzle;

fn main() {
    let mut input = String::with_capacity(10);

    let dayone: Dayone = Dayone::new( "https://adventofcode.com/2026/day/1", "./puzzles/1s.txt", 186276, 193050, "./puzzles/1.txt");
    let daytwo: Daytwo = Daytwo::new("https://adventofcode.com/2026/day/2", "./puzzles/2s.txt", 16, 25, "./puzzles/2.txt");
    let daythree: Daythree = Daythree::new("https://adventofcode.com/2026/day/3", "./puzzles/3s.txt", 1, 0, "./puzzles/3.txt");

    loop {
        println!("== ADVENT OF CODE 2026 ==\n1) Day 1: Dusty Shed\n2) Day 2: Fulminating Farmland\n3) Day 3: Foggy Forest\n13) Exit\n=========================");
        print!("Input >> ");
        std::io::stdout().flush().unwrap_or_default();

        // Read input
        match std::io::stdin().read_line(&mut input)  {
            Ok(_) => {
                match input.trim() {
                    "1" => dayone.make_menu(),
                    "2" => daytwo.make_menu(),
                    "3" => daythree.make_menu(),
                    "13" => process::exit(0),
                    other => eprintln!("error: wrong input {other}")
                }
            },
            Err(e) => eprintln!("error: couldn't read your input - {e}")
        }
        input.clear(); // Clear input string, read_line() appends to the end.
    }
}
