use anyhow::Result;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

pub fn main() -> Result<()> {
    let input_path: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("day_two_input.txt");

    let answer = day_two_pt1(read_lines(&input_path)?)?;
    println!("Day Two answer: {answer}");

    let answer_pt2 = day_two_pt2(read_lines(&input_path)?)?;
    println!("Day Two Part 2 answer: {answer_pt2}");

    Ok(())
}

fn read_lines<P: AsRef<Path>>(filename: &P) -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn day_two_pt1(lines: io::Lines<io::BufReader<File>>) -> Result<i32> {
    Ok(1)
}

fn day_two_pt2(lines: io::Lines<io::BufReader<File>>) -> Result<i32> {
    Ok(1)
}
