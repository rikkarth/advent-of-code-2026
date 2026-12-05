use itertools::Itertools;
use std::collections::HashMap;
use std::env;

pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    dotenvy::dotenv().ok();
    let session = env::var("AOC_SESSION")
        .map_err(|_| "AOC_SESSION is not set - export your AoC session cookie")?;

    let aoc_url = "https://adventofcode.com/2026/day/1/input";

    let input = reqwest::blocking::Client::new()
        .get(aoc_url)
        .header("Cookie", format!("session={session}"))
        .header("User-Agent", "aoc-2026-day-1 (ricardo)")
        .send()?
        .error_for_status()?
        .text()?;

    let numbers: Vec<u32> = input
        .lines()
        .map(|l| l.parse())
        .collect::<Result<_, _>>()?;

    #[rustfmt::skip]
    let mut unique_numbers_map: HashMap<u32, u32> =
        numbers
            .iter()
            .copied()
            .map(|k| (k, 0))
            .collect();

    for n in &numbers {
        *unique_numbers_map.entry(*n).or_insert(0) += 1;
    }

    // cag stands for contraptions, apparatuses, and gizmos (cag)
    let cag_common: u64 = unique_numbers_map
        .iter()
        .sorted_by_key(|(_, v)| **v)
        .rev()
        .take(3)
        .map(|(k, _)| u64::from(*k))
        .product();

    let cag_uncommon: u64 = unique_numbers_map
        .iter()
        .sorted_by_key(|(_, v)| **v)
        .take(3)
        .map(|(k, _)| u64::from(*k))
        .product();

    println!("\n## Day 1 ##");
    println!("{cag_common}");
    println!("{cag_uncommon}");
    print!("## Day 1 ##\n\n");
    Ok(())
}
