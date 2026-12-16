use anyhow::Result;
use std::cmp::Reverse;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;
use std::time::Instant;

pub fn main() -> Result<()> {
    let input_path: std::path::PathBuf = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("src")
        .join("day_one_input.txt");

    if std::env::args().nth(1).as_deref() == Some("--benchmark") {
        let input = std::fs::read_to_string(&input_path)?;
        benchmark_solvers(&input)?;
    } else {
        let answer = day_one_optimised(read_lines(&input_path)?)?;
        println!("Day One Part 1 answer: {answer}");

        let answer_pt2 = day_one_pt2(read_lines(&input_path)?)?;
        println!("Day One Part 2 answer: {answer_pt2}")
    }

    Ok(())
}

fn benchmark_solvers(input: &str) -> Result<()> {
    const ITERATIONS: u32 = 20_000;

    std::hint::black_box(day_one(std::io::Cursor::new(input.as_bytes()).lines())?);
    std::hint::black_box(day_one_optimised(
        std::io::Cursor::new(input.as_bytes()).lines(),
    )?);

    let start = Instant::now();
    for _ in 0..ITERATIONS {
        std::hint::black_box(day_one(std::io::Cursor::new(input.as_bytes()).lines())?);
    }
    let original = start.elapsed();

    let start = Instant::now();
    for _ in 0..ITERATIONS {
        std::hint::black_box(day_one_optimised(
            std::io::Cursor::new(input.as_bytes()).lines(),
        )?);
    }
    let optimized = start.elapsed();

    println!("Original:  {:?} per run", original / ITERATIONS);
    println!("Optimized: {:?} per run", optimized / ITERATIONS);
    println!(
        "Speedup:   {:.2}x",
        original.as_secs_f64() / optimized.as_secs_f64()
    );
    Ok(())
}

fn read_lines<P: AsRef<Path>>(filename: &P) -> io::Result<io::Lines<io::BufReader<File>>> {
    let file = File::open(filename)?;
    Ok(io::BufReader::new(file).lines())
}

fn count_values<I>(lines: I) -> Result<HashMap<i32, usize>>
where
    I: IntoIterator<Item = io::Result<String>>,
{
    let mut counts: HashMap<i32, usize> = HashMap::new();
    for (line_number, line) in lines.into_iter().enumerate() {
        let line =
            line.map_err(|err| anyhow::anyhow!("failed to read line {}: {err}", line_number + 1))?;
        let value = line
            .trim()
            .parse::<i32>()
            .map_err(|err| anyhow::anyhow!("failed to parse line {}: {err}", line_number + 1))?;
        *counts.entry(value).or_default() += 1;
    }

    Ok(counts)
}

fn day_one<I>(lines: I) -> Result<i32>
where
    I: IntoIterator<Item = io::Result<String>>,
{
    let counts = count_values(lines)?;
    anyhow::ensure!(
        counts.len() >= 3,
        "expected at least 3 distinct values, found {}",
        counts.len()
    );

    let mut count_vec: Vec<(i32, usize)> = counts.into_iter().collect();
    count_vec.sort_unstable_by_key(|&(value, count)| (Reverse(count), value));

    let answer = count_vec[0]
        .0
        .checked_mul(count_vec[1].0)
        .and_then(|product| product.checked_mul(count_vec[2].0))
        .ok_or_else(|| anyhow::anyhow!("product of the top three values overflows i32"))?;
    Ok(answer)
}

fn day_one_pt2<I>(lines: I) -> Result<i32>
where
    I: IntoIterator<Item = io::Result<String>>,
{
    let counts = count_values(lines)?;
    anyhow::ensure!(
        counts.len() >= 3,
        "expected at least 3 distinct values, found {}",
        counts.len()
    );

    let mut count_vec: Vec<(i32, usize)> = counts.into_iter().collect();
    count_vec.sort_unstable_by_key(|&(value, count)| (count, value));

    // println!("Top three least frequent values: {:?}", &count_vec[..3]);

    let answer = count_vec[0]
        .0
        .checked_mul(count_vec[1].0)
        .and_then(|product| product.checked_mul(count_vec[2].0))
        .ok_or_else(|| anyhow::anyhow!("product of the top three values overflows i32"))?;
    Ok(answer)
}

/*
Original:  207.784µs per run
Optimized: 199.447µs per run
Speedup:   1.04x

Optimisation was a complete waste of time unless the input is huge, but it was fun to implement anyway.
*/
fn day_one_optimised<I>(lines: I) -> Result<i32>
where
    I: IntoIterator<Item = io::Result<String>>,
{
    let counts = count_values(lines)?;
    anyhow::ensure!(
        counts.len() >= 3,
        "expected at least 3 distinct values, found {}",
        counts.len()
    );

    // Keep the best three in order, rather than sorting every distinct value.
    let mut top: [Option<(i32, usize)>; 3] = [None; 3];
    for (&value, &count) in &counts {
        let insertion_index = top.iter().position(|current| match current {
            None => true,
            Some((current_value, current_count)) => {
                count > *current_count || (count == *current_count && value < *current_value)
            }
        });

        if let Some(index) = insertion_index {
            let last = top.len() - 1;
            top.copy_within(index..last, index + 1);
            top[index] = Some((value, count));
        }
    }

    let mut top_values = top.into_iter().flatten().map(|(value, _)| value);
    let (Some(first), Some(second), Some(third)) =
        (top_values.next(), top_values.next(), top_values.next())
    else {
        anyhow::bail!("failed to select the three most frequent values");
    };

    let answer = first
        .checked_mul(second)
        .and_then(|product| product.checked_mul(third))
        .ok_or_else(|| anyhow::anyhow!("product of the top three values overflows i32"))?;
    Ok(answer)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn test_day_one() {
        let test_in = "57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";
        let output = day_one(Cursor::new(test_in.as_bytes()).lines()).unwrap();
        assert_eq!(output, 186276);
        let optimized_output = day_one_optimised(Cursor::new(test_in.as_bytes()).lines()).unwrap();
        assert_eq!(optimized_output, output);
    }

    #[test]
    fn test_day_one_pt2() {
        let test_in = "57
        57
        55
        57
        76
        78
        57
        45
        43
        78
        43
        76
        43
        78
        57
        45
        57
        76
        43
        43
        76";
        let output = day_one_pt2(Cursor::new(test_in.as_bytes()).lines()).unwrap();
        assert_eq!(output, 193050);
    }

    #[test]
    fn test_day_one_optimised_ties_are_deterministic() {
        let input = "10\n10\n1\n1\n2\n2\n3\n3";
        let result = day_one_optimised(Cursor::new(input.as_bytes()).lines());
        assert_eq!(result.unwrap(), 6);
    }

    #[test]
    fn test_day_one_optimised_requires_three_distinct_values() {
        let input = "5\n5\n8";
        let result = day_one_optimised(Cursor::new(input.as_bytes()).lines());
        assert!(result.is_err());
    }
}
