use aoc::{Part, solve};

fn load_solution(year: u32, day: u8, part: Part) -> u32 {
    let part = match part {
        Part::One => "a",
        Part::Two => "b",
    };
    let input =
        std::fs::read_to_string(format!("./tests/results/{}/{}/{}", year, day, part)).unwrap();
    input.trim().parse().unwrap()
}

#[tokio::test]
async fn test() {
    let puzzle = aoc::PuzzleId {
        year: 2026,
        day: 01,
    };
    assert_eq!(
        solve(puzzle, puzzle.load_test_input().await.unwrap()).0,
        load_solution(2026, 1, Part::One)
    );
    // TODO part 2
}
