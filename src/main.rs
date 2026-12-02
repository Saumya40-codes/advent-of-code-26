use std::error::Error;

use crate::runner::Runner;

mod day2;
mod runner;

fn main() -> Result<(), Box<dyn Error>> {
    day2::Day2.execute(0)?;
    day2::Day2.execute(1)?;

    Ok(())
}
