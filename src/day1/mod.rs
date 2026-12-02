use std::{
    collections::{BinaryHeap, HashMap},
    error::Error,
    fs,
};

use crate::runner::Runner;

pub struct Day1;

impl Runner for Day1 {
    fn execute(&self, part: u8) -> Result<(), Box<dyn Error>> {
        let input = fs::read_to_string("src/day1/input.txt")?;

        let mut freq: HashMap<i32, usize> = HashMap::new();

        for line in input.lines() {
            *freq.entry(line.parse::<i32>().unwrap()).or_insert(0) += 1;
        }

        let mut heap = BinaryHeap::with_capacity(4);

        // most common = 0
        for (key, count) in freq {
            let priority = match part {
                0 => -(count as i64),
                1 => count as i64,
                _ => return Err("Invalid part".into()),
            };

            heap.push((priority, key));

            if heap.len() > 3 {
                heap.pop();
            }
        }

        let mut mult = 1;
        while let Some((_, key)) = heap.pop() {
            mult *= key;
        }

        println!("{mult}");

        Ok(())
    }
}
