use super::day02::Color;
use std::str::FromStr;

pub fn solution(input: String) -> (i32, i32) {
    (0, 0)
}

struct BarCode {
    colors: Vec<Option<Color>>,
}

impl FromStr for BarCode {
    type Err = ();
    fn from_str(input: &str) -> Result<Self, ()> {
        Ok(BarCode {
            colors: input
                .chars()
                .map(|c| match c {
                    '?' => None,
                    _ => Some(Color::from_char(c)),
                })
                .collect(),
        })
    }
}

impl BarCode {
    fn reprint_cost(&self) -> i32 {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_reprint() {
        assert_eq!(BarCode::from_str("rgbrgbrgbr").unwrap().reprint_cost(), 3);
        assert_eq!(BarCode::from_str("?rv").unwrap().reprint_cost(), 2);
        assert_eq!(BarCode::from_str("o??v???y").unwrap().reprint_cost(), 5);
        assert_eq!(BarCode::from_str("??bg?v??").unwrap().reprint_cost(), 4);
        assert_eq!(BarCode::from_str("??b?????").unwrap().reprint_cost(), 1);
        assert_eq!(BarCode::from_str("???").unwrap().reprint_cost(), 1);
    }

    #[test]
    fn test_part_one() {
        let input = "rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
        // TODO solution signature
        assert_eq!(solution(input.to_string()).0, 16);
    }
}
