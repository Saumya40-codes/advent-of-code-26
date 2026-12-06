use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs,
};

use crate::runner::Runner;

pub struct Day6;

impl Runner for Day6 {
    fn execute(&self, _part: u8) -> Result<(), Box<dyn std::error::Error>> {
        let input = fs::read_to_string("src/day6/input.txt")?;
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();

        for line in input.trim().lines() {
            if let Some((first, rest)) = line.split_once('-') {
                for val in rest.split(',') {
                    adj.entry(first).or_default().push(val);
                    adj.entry(val).or_default().push(first);
                }
            }
        }

        let mut center = None;
        let mut min_depth = usize::MAX;

        for (&node, neighbours) in &adj {
            if neighbours.len() != 4 {
                continue;
            }

            let mut queue = VecDeque::new();
            let mut visited = HashSet::new();
            let mut max_depth = 0;

            queue.push_back((node, 0));
            visited.insert(node);

            while let Some((curr, depth)) = queue.pop_front() {
                max_depth = max_depth.max(depth);

                for &next in &adj[curr] {
                    if visited.insert(next) {
                        queue.push_back((next, depth + 1));
                    }
                }
            }

            if max_depth < min_depth {
                min_depth = max_depth;
                center = Some(node);
            }
        }

        println!("{center:?}");

        Ok(())
    }
}
