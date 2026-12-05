use std::error::Error;

use crate::runner::Runner;

mod day5;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    day5::Day5.execute(0)?;
    day5::Day5.execute(1)?;

    Ok(())
}
