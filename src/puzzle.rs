mod dayone;

use std::io::Write;

pub use dayone::Dayone;

pub struct Puzzle {
	pub url : String,
	pub sample: String,
	pub sample_solution: i128,
	pub sample2_solution: i128,
	pub input: String
}

impl Puzzle {
	pub fn new (url: impl Into<String>, sample_file_path: impl Into<String>, sample_solution: i128, sample2_solution: i128, input_file_path: impl Into<String>) -> Self {
		Self {
			url: url.into(),
			sample: match std::fs::read_to_string(sample_file_path.into()) {
				Ok(file_as_string) => file_as_string,
				Err(_) => String::new()
			},
			sample_solution,
			sample2_solution,
			input: match std::fs::read_to_string(input_file_path.into()) {
				Ok(file_as_string) => file_as_string,
				Err(_) => String::new()
			}
		}
	}
}

pub trait HasSolutions {
	fn solution_one(&self, do_sample: bool) -> i128;
	fn solution_two(&self, do_sample: bool) -> i128;
}

pub trait HasMenu : HasSolutions {
	fn puzzle(&self) -> &Puzzle;
	
	fn make_menu(&self) {
		let puzzle = self.puzzle();
		
		println!("1) Sample\n2) Real Input\n3) Exit");
		print!("Input >> ");
		std::io::stdout().flush().unwrap_or_default();
		
		// Read input
		let mut input = String::with_capacity(10);
		match std::io::stdin().read_line(&mut input) {
			Ok(_) => {
				match input.trim() {
					"1" => println!(
						"Sample input:\n{}\nExpected solution 1: {}\nExpected Solution 2: {}\n Solution 1: {}\n Solution 2: {}\nChallenge URL: {}", 
						puzzle.sample, 
						puzzle.sample_solution,
						puzzle.sample2_solution,
						self.solution_one(true),
						self.solution_two(true),
						puzzle.url
					),
					"2" => println!(
						"Input:\n{}\nSolution 1: {}\nSolution 2: {}\n Challenge URL: {}",
						puzzle.input,
						self.solution_one(false),
						self.solution_two(false),
						puzzle.url
					),
					other => println!("error: wrong input {other}")
				}
			},
			Err(e) => println!("error: couldn't read your input - {e}")
		}
	}
}
