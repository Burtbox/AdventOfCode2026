use anyhow::Result;
mod day_one;
mod day_two;

fn main() -> Result<()> {
    day_one::main()?;
    day_two::main()?;
    Ok(())
}
