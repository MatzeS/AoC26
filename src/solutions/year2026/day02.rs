pub fn solution(input: String) -> (i32, i32) {
    (
        travel_distance(input.as_str().trim()),
        max_distance(input.as_str().trim()),
    )
}

fn travel_distance(input: &str) -> i32 {
    let mut result: i32 = 0;
    let start = Color::Red;
    let mut current = start;
    for c in input.chars().map(Color::from_char) {
        result += current.distance_to(c);
        current = c;
    }
    result
}
fn max_distance(input: &str) -> i32 {
    use itertools::Itertools;
    let distance = [
        Color::Red,
        Color::Violet,
        Color::Blue,
        Color::Green,
        Color::Yellow,
        Color::Orange,
    ];

    let colors = input
        .trim()
        .chars()
        .map(Color::from_char)
        .sorted_by_key(|e| distance.iter().position(|p| e == p).unwrap())
        .map(|c| c.to_char())
        .collect::<String>();

    // .collect::<Vec<_>>();
    dbg!(&colors);

    travel_distance(colors.as_str())
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Color {
    fn from_char(c: char) -> Color {
        match c {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => panic!("invalid input char"),
        }
    }

    fn to_char(self) -> char {
        match self {
            Color::Red => 'r',
            Color::Orange => 'o',
            Color::Yellow => 'y',
            Color::Green => 'g',
            Color::Blue => 'b',
            Color::Violet => 'v',
        }
    }

    fn next(&self) -> Color {
        use Color::*;
        match self {
            Red => Orange,
            Orange => Yellow,
            Yellow => Green,
            Green => Blue,
            Blue => Violet,
            Violet => Red,
        }
    }

    fn distance_to(mut self, color: Color) -> i32 {
        self = self.next();
        let mut distance = 1;
        while self != color {
            self = self.next();
            distance += 1;
        }
        distance
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_distance_to() {
        assert_eq!(Color::Green.distance_to(Color::Blue), 1);
        // TODO
    }

    #[test]
    fn test() {
        assert_eq!(travel_distance("roygbv"), 11);
        assert_eq!(travel_distance("vbgyor"), 30);
        assert_eq!(travel_distance("vvvvvv"), 35);
    }

    #[test]
    fn test_part_two() {
        assert_eq!(max_distance("rybryb"), 32);
        assert_eq!(max_distance("vrvbvg"), 33);
        assert_eq!(max_distance("groovyyoyo"), 55);
        assert_eq!(max_distance("roygbvroygbvroygbv"), 103);
    }
}
