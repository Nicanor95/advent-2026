use std::collections::HashMap;
use super::{HasMenu, HasSolutions, Puzzle};

pub struct Daytwo {
    waypoints: Vec<u8>,
    puzzle: Puzzle
}

impl Daytwo {
    pub fn new(url: impl Into<String>, sample_file_path: impl Into<String>, sample_solution: i128, sample2_solution: i128, input_file_path: impl Into<String>) -> Self {
        Self {
            waypoints: Vec::from("roygbv"),
            puzzle: Puzzle::new(url, sample_file_path, sample_solution, sample2_solution, input_file_path)
        }
    }

    fn solve (&self, do_sample: bool, part_two: bool) -> i128 {
        // We make input a vector of 8-bit unsigned ints, these are the chars in utf-8 encoding
        let mut input: Vec<u8> = Vec::from(
            str::from_utf8(
                (if do_sample { &self.puzzle.sample } else { &self.puzzle.input })
                    .as_ref()
            )
                .unwrap_or_default()
        );

        if part_two {
            let distances: HashMap<u8, i128> = HashMap::from(
                [
                    (114, 0), //r
                    (118, 1), //v
                    (98, 3),  //b
                    (103, 4), //g
                    (121, 5), //y
                    (111, 6)  //o
                ]
            );
            input.sort_by_key(| chr | distances.get(chr));
        }

        let mut position: usize = 0; // originally 0, we always start from red (roygbv)
        let mut distance: i128 = 0;

        for character in input {
            /*  We go right along the vector, using a % to keep it within waypoint's size:
                like position % self.waypoints.iter().count().This way you could find the waypoint
                by simply doing position++.
            */

            let wp_length = self.waypoints.iter().count();

            for _ in 0..wp_length { // After 6 iterations, it should've gone through all waypoints.
                position = (position + 1) % wp_length;
                distance += 1;
                if self.waypoints[position] == character {
                    break;
                }
            }
        }

        return distance;
    }
}

impl HasSolutions for Daytwo {
    fn solution_one(&self, do_sample: bool) -> i128 {
        self.solve(do_sample, false)
    }

    fn solution_two(&self, do_sample: bool) -> i128 {
        self.solve(do_sample, true)
    }
}

impl HasMenu for Daytwo {
    fn puzzle(&self) -> &Puzzle { &self.puzzle }
}