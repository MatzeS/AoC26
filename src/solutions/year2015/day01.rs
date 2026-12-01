fn part_one(input: &str) -> i32 {
    input.chars().fold(0, |acc, e| match e {
        '(' => acc + 1,
        ')' => acc - 1,
        _ => panic!("invalid char"),
    })
}

use itertools::Itertools;

fn part_two(input: &str) -> i32 {
    input
        .chars()
        .fold_while((0, 0), |(level, mut index), e| {
            let level = match e {
                '(' => level + 1,
                ')' => level - 1,
                _ => panic!("invalid char"),
            };
            index += 1;
            use itertools::FoldWhile::{Continue, Done};
            if level >= 0 {
                Continue((level, index))
            } else {
                Done((level, index))
            }
        })
        .into_inner()
        .1
}

pub fn solution(input: String) -> (i32, i32) {
    (part_one(input.as_str()), part_two(input.as_str()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("(())"), 0);
        assert_eq!(part_one("()()"), 0);
        assert_eq!(part_one("((("), 3);
        assert_eq!(part_one("(()(()("), 3);
        assert_eq!(part_one("))((((("), 3);
        assert_eq!(part_one("())"), -1);
        assert_eq!(part_one("))("), -1);
        assert_eq!(part_one(")))"), -3);
        assert_eq!(part_one(")())())"), -3);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(")"), 1);
        assert_eq!(part_two("()())"), 5);
    }
}
