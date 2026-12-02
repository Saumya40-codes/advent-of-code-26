use std::error::Error;

use crate::runner::Runner;

mod day1;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    println!("Hello, world!");
    day1::Day1.execute(1)?;
    day1::Day1.execute(2)?;

    Ok(())
}
