use super::{HasMenu, HasSolutions, Puzzle};

pub struct Daytwo {
    puzzle: Puzzle
}

impl Daytwo {
    pub fn new(url: impl Into<String>, sample_file_path: impl Into<String>, sample_solution: i128, sample2_solution: i128, input_file_path: impl Into<String>) -> Self {
        Self {
            puzzle: Puzzle::new(url, sample_file_path, sample_solution, sample2_solution, input_file_path)
        }
    }
}

impl HasSolutions for Daytwo {
    fn solution_one(&self, do_sample: bool) -> i128 {
        todo!()
    }

    fn solution_two(&self, do_sample: bool) -> i128 {
        todo!()
    }
}

impl HasMenu for Daytwo {
    fn puzzle(&self) -> &Puzzle { &self.puzzle }
}