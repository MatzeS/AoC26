use itertools::Itertools;
use std::str::FromStr;

pub fn solution(input: String) -> (i32, i32) {
    let sorted_counts = input
        .split("\n")
        .filter(|e| !e.is_empty())
        .map(i32::from_str)
        .map(|e| e.unwrap())
        .sorted()
        .dedup_with_count()
        .sorted_by_key(|(count, _)| *count);

    let a: i32 = sorted_counts
        .clone()
        .rev()
        .take(3)
        .map(|(_, num)| num)
        .product();

    let b: i32 = sorted_counts.take(3).map(|(_, num)| num).product();

    (a, b)
}
