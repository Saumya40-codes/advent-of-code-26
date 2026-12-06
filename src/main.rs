use std::error::Error;

use crate::runner::Runner;

mod day6;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    day6::Day6.execute(0)?;

    Ok(())
}
