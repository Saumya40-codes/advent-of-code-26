use std::{collections::HashMap, fs};

use crate::runner::Runner;

pub struct Day7;

type Coordinates = (i64, i64);

enum Instruction<'a> {
    Absolute(Coordinates),
    Relative(Coordinates, &'a str),
    Between(&'a str, &'a str),
}

impl Runner for Day7 {
    fn execute(&self, _part: u8) -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("src/day7/input.txt")?;

        let mut instructions: HashMap<&str, Instruction> = HashMap::new();
        let mut memo: HashMap<&str, Coordinates> = HashMap::new();

        for line in input.trim().lines() {
            let (name, rest) = line.split_once(" is ").ok_or("Invalid instruction")?;

            let instruction = if let Some(coords) = rest.strip_prefix("at ") {
                Instruction::Absolute(Self::parse_coordinates(coords)?)
            } else if let Some(between) = rest.strip_prefix("between ") {
                let (first, second) = between
                    .split_once(" and ")
                    .ok_or("Invalid between instruction")?;

                Instruction::Between(first, second)
            } else if let Some((offset, from)) = rest.split_once(" from ") {
                Instruction::Relative(Self::parse_coordinates(offset)?, from)
            } else {
                return Err("Unknown instruction".into());
            };

            instructions.insert(name, instruction);
        }

        let (x, y) = Self::resolve("SHOVEL", &instructions, &mut memo)?;

        println!("{x},{y}");

        Ok(())
    }
}

impl Day7 {
    fn parse_coordinates(coords: &str) -> Result<Coordinates, Box<dyn std::error::Error>> {
        let (x, y) = coords.split_once(',').ok_or("Invalid coordinates")?;

        Ok((x.parse::<i64>()?, y.parse::<i64>()?))
    }

    fn resolve<'a>(
        name: &'a str,
        instructions: &HashMap<&'a str, Instruction<'a>>,
        memo: &mut HashMap<&'a str, Coordinates>,
    ) -> Result<Coordinates, Box<dyn std::error::Error>> {
        if let Some(&coords) = memo.get(name) {
            return Ok(coords);
        }

        let instruction = instructions
            .get(name)
            .ok_or_else(|| format!("Unknown location: {name}"))?;

        let coords = match instruction {
            Instruction::Absolute(coords) => *coords,

            Instruction::Relative((dx, dy), from) => {
                let (x, y) = Self::resolve(from, instructions, memo)?;
                (x + dx, y + dy)
            }

            Instruction::Between(first, second) => {
                let (x1, y1) = Self::resolve(first, instructions, memo)?;
                let (x2, y2) = Self::resolve(second, instructions, memo)?;

                ((x1 + x2) / 2, (y1 + y2) / 2)
            }
        };

        memo.insert(name, coords);

        Ok(coords)
    }
}
