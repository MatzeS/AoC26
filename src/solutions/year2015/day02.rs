use std::str::FromStr;

pub fn solution(input: String) -> (i32, i32) {
    (
        part_one(input.as_str()) as i32,
        part_two(input.as_str()) as i32,
    )
}

fn part_one(input: &str) -> u32 {
    input
        .trim()
        .split("\n")
        .map(|line| GiftBox::from_str(line).unwrap().paper() as u32)
        .sum::<u32>()
}

// TODO copy pasted from above
fn part_two(input: &str) -> u32 {
    input
        .trim()
        .split("\n")
        .map(|line| GiftBox::from_str(line).unwrap().ribbon() as u32)
        .sum::<u32>()
}

struct GiftBox {
    length: u16,
    width: u16,
    height: u16,
}

impl GiftBox {
    pub fn paper(&self) -> u16 {
        self.surface() + self.slack()
    }

    pub fn surface(&self) -> u16 {
        2 * self.length * self.width + 2 * self.width * self.height + 2 * self.height * self.length
    }

    pub fn slack(&self) -> u16 {
        *[
            self.length * self.width,
            self.width * self.height,
            self.height * self.length,
        ]
        .iter()
        .min()
        .expect("not empty")
    }

    pub fn ribbon(&self) -> u16 {
        self.ribbon_wrap() + self.ribbon_bow()
    }

    pub fn ribbon_wrap(&self) -> u16 {
        *[
            2 * (self.length + self.width),
            2 * (self.width + self.height),
            2 * (self.height + self.length),
        ]
        .iter()
        .min()
        .expect("not empty")
    }

    pub fn ribbon_bow(&self) -> u16 {
        self.length * self.width * self.height
    }
}

impl FromStr for GiftBox {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        // TODO error
        let mut it = s.split('x').map(|e| e.parse::<u16>().unwrap());
        Ok(GiftBox {
            // TODO errors
            length: it.next().expect("length"),
            width: it.next().expect("width"),
            height: it.next().expect("height"),
            // TODO no next element
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_paper_for_box() {
        // TODO Define test boxes
        assert_eq!(GiftBox::from_str("2x3x4").unwrap().paper(), 58);
        assert_eq!(GiftBox::from_str("1x1x10").unwrap().paper(), 43);
    }

    #[test]
    fn test_ribbon() {
        assert_eq!(GiftBox::from_str("2x3x4").unwrap().ribbon(), 34);
        assert_eq!(GiftBox::from_str("1x1x10").unwrap().ribbon(), 14);
    }
}
