use std::{collections::{HashMap}};

use crate::puzzle::{HasMenu, HasSolutions};
use super::Puzzle;

pub struct Dayone {
	pub puzzle: Puzzle
}

impl Dayone {
	pub fn new (url: impl Into<String>, sample_file_path: impl Into<String>, sample_solution: i128, sample2_solution: i128, input_file_path: impl Into<String>) -> Self {
		Self {
			puzzle: Puzzle::new(url, sample_file_path, sample_solution, sample2_solution,input_file_path)
		}
	}
}

impl HasSolutions for Dayone {
	// Implementar soluciones
	fn solution_one(&self, do_sample: bool) -> i128 {
		let input: &String = if do_sample { &self.puzzle.sample } else { &self.puzzle.input };
		let input_split= input.split("\n").map(|x| x.trim()); // Iterator, input split and trimmed.
		let mut quantities: HashMap<&str, i128> = HashMap::new();

		for item in input_split {
			match quantities.get(item) {
				None => quantities.insert(item, 1),
				Some(valor_original) => quantities.insert(item, *valor_original + 1)
			}; 
		}
 
		let mut sorted: Vec<(&&str, &i128)> = quantities
			.iter()
			.filter(|&(key, _)| !key.is_empty()) //Filter the possible blank split at the end of the file
			.collect();

		sorted.sort_by_key(| &(_, amount) | amount);
		sorted.reverse();
		sorted.truncate(3);

		let upper_three: Vec<i128> = sorted
			.iter()
			.map(|(key, _)| { // Ignoramos la cantidad, tomamos el codigo y lo pasamos a i128
				match i128::from_str_radix(**key, 10) {
					Ok(x) => x,
					Err(_) => 1
				}
			})
			.collect();
		
		return upper_three.iter().product();
	}

	fn solution_two(&self, do_sample: bool) -> i128 {
		let input: &String = if do_sample { &self.puzzle.sample } else { &self.puzzle.input };
		let input_split= input.split("\n").map(|x| x.trim()); // Iterator, input split and trimmed.
		let mut quantities: HashMap<&str, i128> = HashMap::new();

		for item in input_split {
			match quantities.get(item) {
				None => quantities.insert(item, 1),
				Some(valor_original) => quantities.insert(item, *valor_original + 1)
			}; 
		}
 
		let mut sorted: Vec<(&&str, &i128)> = quantities
			.iter()
			.filter(|&(key, _)| !key.is_empty()) //Filter the possible blank split at the end of the file
			.collect();

		sorted.sort_by_key(| &(_, amount) | amount);
		sorted.truncate(3); 

		let upper_three: Vec<i128> = sorted
			.iter()
			.map(|(key, _)| { // Ignoramos la cantidad, tomamos el codigo y lo pasamos a i128
				match i128::from_str_radix(**key, 10) {
					Ok(x) => x,
					Err(_) => 1
				}
			})
			.collect();
		
		return upper_three.iter().product();
	}
}

impl HasMenu for Dayone {
	fn puzzle(&self) -> &Puzzle {
		&self.puzzle
	}
}