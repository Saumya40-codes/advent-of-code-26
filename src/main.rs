use std::error::Error;

use crate::runner::Runner;

mod day7;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    day7::Day7.execute(0)?;

    Ok(())
}
