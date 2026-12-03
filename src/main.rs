use std::error::Error;

use crate::runner::Runner;

mod day3;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    day3::Day3.execute(0)?;
    day3::Day3.execute(1)?;

    Ok(())
}
