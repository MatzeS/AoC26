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

#[cfg(test)]
mod tests {
    use super::*;

    const TEST_INPUT: &'static str =
        "57\n57\n55\n57\n76\n78\n57\n45\n43\n78\n43\n76\n43\n78\n57\n45\n57\n76\n43\n43\n76";

    #[test]
    fn test_part_one() {
        assert_eq!(solution(TEST_INPUT.to_string()).0, 186276);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(solution(TEST_INPUT.to_string()).1, 193050);
    }
}
