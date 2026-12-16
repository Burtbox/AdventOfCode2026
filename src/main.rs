use anyhow::Result;
mod day_one;
mod day_two;
mod day_three;

fn main() -> Result<()> {
    day_one::main()?;
    day_two::main()?;
    day_three::main()?;
    Ok(())
}
