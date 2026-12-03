use std::fs;

use crate::runner::Runner;

pub struct Day3;

impl Runner for Day3 {
    fn execute(&self, part: u8) -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("src/day3/input.txt")?;

        let posn: Vec<Vec<char>> = input
            .trim()
            .lines()
            .map(|line| line.trim().chars().collect())
            .collect();

        let rows = posn.len() as isize;
        let cols = posn[0].len() as isize;
        let min_dim = rows.min(cols);

        let mut mappings = 0;

        let is_valid = |i: isize, j: isize| {
            i >= 0 && j >= 0 && i < rows && j < cols && posn[i as usize][j as usize] == '#'
        };

        let dx_limit = if part == 0 { 1 } else { min_dim };

        for i in 0..rows {
            for j in 0..cols {
                if !is_valid(i, j) {
                    continue;
                }

                for dx in 0..dx_limit {
                    for dy in 1..min_dim - dx {
                        if is_valid(i + dx, j + dy)
                            && is_valid(i + dy, j - dx)
                            && is_valid(i + dx + dy, j + dy - dx)
                        {
                            mappings += 1;
                        }
                    }
                }
            }
        }

        println!("{mappings}");
        Ok(())
    }
}
