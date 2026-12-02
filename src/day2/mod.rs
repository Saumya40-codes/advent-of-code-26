use std::fs;

use crate::runner::Runner;
pub struct Day2;

impl Runner for Day2 {
    fn execute(&self, part: u8) -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("src/day2/input.txt")?;
        let mut positions = input
            .trim()
            .chars()
            .map(Self::get_mappings)
            .collect::<Result<Vec<i8>, String>>()?;

        if part == 1 {
            positions.sort_unstable_by_key(|&pos| (6 - pos) % 6);
        }
        let mut cost: i64 = 0;
        let mut curr_posn: i8 = 0;
        for next_pos in positions {
            if next_pos <= curr_posn {
                cost += i64::from(6 - curr_posn + next_pos);
            } else {
                cost += i64::from(next_pos - curr_posn);
            }

            curr_posn = next_pos;
        }

        println!("{cost}");
        Ok(())
    }
}

impl Day2 {
    fn get_mappings(c: char) -> Result<i8, String> {
        match c {
            'r' => Ok(0),
            'o' => Ok(1),
            'y' => Ok(2),
            'g' => Ok(3),
            'b' => Ok(4),
            'v' => Ok(5),
            _ => Err(format!("Invalid character: {c}")),
        }
    }
}
