use anyhow::Result;
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<()> {
    println!("Hello, world!");
    let _ = day_one("".into()).await;
    Ok(())
}

async fn day_one(input: String) -> Result<i32> {
    println!("Day One");
    // HTTP request method requires cookie to retrieve input data, interesting but want to try file approach as well
    // let res = reqwest::get("https://adventofcode.com/2026/day/1/input").await?;
    // println!("Status: {}", res.status());
    // println!("Headers:\n{:#?}", res.headers());

    // let body = res.text().await?;
    // println!("Body:\n{}", body);

    // file appraoch:
    // TODO

    //Parse and hashmap input data
    let mut m: HashMap<i32, usize> = HashMap::new();
    input.lines().for_each(|line| {
        println!("Line: {}", line);
        line.trim()
            .parse::<i32>()
            .map(|num| {
                // println!("Parsed number: {}", num);
                *m.entry(num).or_default() += 1;
            })
            .unwrap_or_else(|err| {
                println!("Failed to parse line: {}. Error: {}", line, err);
            });
    });
    println!("HashMap: {:?}", m);

    // Sort hashmap by value 
    let mut count_vec: Vec<(&i32, &usize)> = m.iter().collect();
    println!("Count Vec: {:?}", count_vec);
    
    count_vec.sort_by(|a, b| b.1.cmp(a.1));
    println!("Sorted Count Vec: {:?}", count_vec);

    // Get top 3 values and multiply them together
    let answer = count_vec[0].0 * count_vec[1].0 * count_vec[2].0;
    println!("Answer: {}", answer);
    Ok(answer)
}

#[cfg(test)]
mod tests {
    // Note this useful idiom: importing names from outer (for mod tests) scope.
    use super::*;

    #[tokio::test]
    async fn test_day_one() {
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
        let result = day_one(test_in.into()).await;
        let output = result.unwrap();
        assert_eq!(output, 186276);
    }
}
