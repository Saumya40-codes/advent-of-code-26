use std::error::Error;

use crate::runner::Runner;

mod day4;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    day4::Day4.execute(0)?;

    Ok(())
}
