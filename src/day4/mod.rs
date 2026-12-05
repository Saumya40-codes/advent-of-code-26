use std::{collections::HashMap, fs};

use crate::runner::Runner;

pub struct Day4;

impl Runner for Day4 {
    fn execute(&self, _part: u8) -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("src/day4/input.txt")?;
        let pattern: String = input.lines().map(str::trim).collect();

        let mut total_min_len = 0;
        let mut seen: HashMap<usize, char> = HashMap::new();

        for k in 1..=pattern.chars().count() {
            seen.clear();
            let mut valid = true;
            for (i, c) in pattern.chars().enumerate() {
                if c == '?' {
                    continue;
                }

                let slot = i % k;

                if let Some(&previous) = seen.get(&slot) {
                    if previous != c {
                        valid = false;
                        break;
                    }
                } else {
                    seen.insert(slot, c);
                }
            }

            if valid {
                total_min_len += k;
                break;
            }
        }

        println!("{total_min_len}");

        Ok(())
    }
}
