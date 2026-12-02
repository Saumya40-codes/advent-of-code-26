use std::error::Error;

pub trait Runner {
    fn execute(&self, part: u8) -> Result<(), Box<dyn Error>>;
}
