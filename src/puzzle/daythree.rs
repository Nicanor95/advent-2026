use super::{HasMenu, HasSolutions, Puzzle};

pub struct Daythree {
    puzzle: Puzzle
}

impl Daythree {
    pub fn new(url: impl Into<String>, sample_file_path: impl Into<String>, sample_solution: i128, sample2_solution: i128, input_file_path: impl Into<String>) -> Self {
        Self {
            puzzle: Puzzle::new(url, sample_file_path, sample_solution, sample2_solution, input_file_path)
        }
    }
}

impl HasSolutions for Daythree {
    fn solution_one(&self, do_sample: bool) -> i128 {
        todo!()
    }

    fn solution_two(&self, do_sample: bool) -> i128 {
        todo!()
    }
}

impl HasMenu for Daythree {
    fn puzzle(&self) -> &Puzzle {
        &self.puzzle
    }
}

#[cfg(test)]
mod tests {
    use std::slice::ArrayWindows;
    use crate::puzzle::Daythree;
    use super::{HasMenu, HasSolutions, Puzzle};

    fn new_day_three(sample: &str) -> Daythree {
        Daythree {
            puzzle: Puzzle {
                url: String::new(),
                sample: sample.to_string(),
                sample_solution: 0,
                sample2_solution: 0,
                input: String::new(),
            }
        }
    }

    #[test]
    fn solve_one_square() {
        static ONE: [&str; 4] = [
            "#...#\n.....\n.....\n.....\n#...#",
            ".#..#\n.....\n.....\n.#..#\n.....",
            ".....\n.....\n.##..\n.##..\n.....",
            "#.###\n.##.#\n##.##\n.#.#.\n.##.#"
        ];

        ONE.iter().for_each( | input | {
            let day: Daythree = new_day_three(*input);
            assert_eq!(day.solution_one(true), 1);
        });
    }

    #[test]
    fn solve_two_squares() {
        static TWO: [&str; 4] = [
            "#..#\n.##.\n.##.\n#..#",
            "#...#\n.....\n..#.#\n.....\n#.#.#",
            "#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#",
            ".##..\n.##.#\n.....\n#.##.\n..##."
        ];

        TWO.iter().for_each( | input | {
            let day: Daythree = new_day_three(*input);
            assert_eq!(day.solution_one(true), 2);
        });
    }

    #[test]
    fn solve_five_squares() {
        static FIVE: &str = ".##..\n.##.#\n.....\n#.##.\n..##.";

        let day: Daythree = new_day_three(FIVE);
        assert_eq!(day.solution_one(true), 5);
    }

    #[test]
    fn solve_thirty_squares() {
        static THIRTY: &str = "#####\n#####\n#####\n#####\n#####";

        let day: Daythree = new_day_three(THIRTY);
        assert_eq!(day.solution_one(true), 30);
    }
}