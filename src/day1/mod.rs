use std::{
    collections::{BinaryHeap, HashMap},
    fs,
};

use crate::runner::Runner;

pub struct Day1;

impl Runner for Day1 {
    fn execute(&self, part: u8) {
        let input = fs::read_to_string("src/day1/input.txt").expect("Failed to read day1 input");

        let mut freq: HashMap<i32, usize> = HashMap::new();

        for line in input.lines() {
            *freq.entry(line.parse::<i32>().unwrap()).or_insert(0) += 1;
        }

        let mut heap = BinaryHeap::with_capacity(4);

        // most common = 1
        for (key, count) in freq {
            let priority = if part == 1 {
                -(count as i64)
            } else {
                count as i64
            };

            heap.push((priority, key));

            if heap.len() > 3 {
                heap.pop();
            }
        }

        // least common
        let mut mult = 1;
        while let Some((_, key)) = heap.pop() {
            mult *= key;
        }

        println!("{mult}");
    }
}
