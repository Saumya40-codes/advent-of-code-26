use std::{collections::HashSet, fs};

use crate::runner::Runner;

pub struct Day5;

enum Operations {
    Append,
    Oct,
    Mult,
    Replace,
    Div,
    Bksp,
}

impl Runner for Day5 {
    fn execute(&self, part: u8) -> Result<(), Box<dyn std::error::Error>> {
        let input: String = fs::read_to_string("src/day5/input.txt")?;
        let mut ops: Vec<(i16, i16, Operations)> = Vec::new();
        let limit = match part {
            0 => i64::MAX,
            1 => 9999,
            _ => return Err("Invalid part".into()),
        };

        for op in input.split_whitespace() {
            let curr_op = op.trim_matches(['[', ']']);

            if curr_op.eq("oct") {
                ops.push((-1, -1, Operations::Oct));
            } else if curr_op.eq("bksp") {
                ops.push((-1, -1, Operations::Bksp));
            } else if let Ok(num) = curr_op.parse::<i16>() {
                ops.push((num, -1, Operations::Append));
            } else if curr_op.starts_with('*') || curr_op.starts_with('/') {
                if let Ok(num) = curr_op[1..].parse::<i16>() {
                    let operator = curr_op.chars().next().unwrap();
                    if operator == '*' {
                        ops.push((num, -1, Operations::Mult));
                    } else {
                        ops.push((num, -1, Operations::Div));
                    }
                }
            } else {
                if let Some((from, to)) = curr_op.split_once("->")
                    && let Ok(num1) = from.parse::<i16>()
                    && let Ok(num2) = to.parse::<i16>()
                {
                    ops.push((num1, num2, Operations::Replace));
                }
            }
        }

        let mut seen: HashSet<i64> = HashSet::from([0]);
        let mut current: HashSet<i64> = HashSet::from([0]);

        let mut depth = 0;

        while !current.is_empty() {
            if part == 0 && depth == 3 {
                break;
            }

            let mut next = HashSet::new();

            for &num in &current {
                for op in &ops {
                    if let Some(result) = Self::apply_operation(num, op, limit)
                        && seen.insert(result)
                    {
                        next.insert(result);
                    }
                }
            }

            current = next;
            depth += 1;
        }

        let total: i64 = seen.iter().sum();
        println!("{}", total);

        Ok(())
    }
}

impl Day5 {
    fn apply_operation(curr: i64, op: &(i16, i16, Operations), limit: i64) -> Option<i64> {
        let (num1, num2, operation) = op;

        let num1 = i64::from(*num1);
        let num2 = i64::from(*num2);

        let result = match operation {
            Operations::Append => curr.checked_mul(10)?.checked_add(num1)?,
            Operations::Mult => curr.checked_mul(num1)?,
            Operations::Div => curr.checked_div(num1)?,
            Operations::Bksp => curr / 10,
            Operations::Oct => format!("{:o}", curr).parse::<i64>().ok()?,
            Operations::Replace => curr
                .to_string()
                .replace(&num1.to_string(), &num2.to_string())
                .parse::<i64>()
                .ok()?,
        };

        if result > limit {
            return None;
        }

        Some(result)
    }
}
