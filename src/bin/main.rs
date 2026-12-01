use anyhow::Result;
use aoc::PuzzleId;
use clap::Parser;

#[tokio::main]
async fn main() -> Result<()> {
    Args::parse().run().await
}

// TODO make the crate bin, to get dead code detection

#[derive(Debug, Clone, Parser)]
struct Args {
    // TODO replace by puzzle id, also in pull_input
    // TODO consider unifying executables
    // TODO consider test unification
    year: u16,
    day: u8,
}

impl Args {
    async fn run(self) -> Result<()> {
        let puzzle = PuzzleId {
            year: self.year,
            day: self.day,
        };

        let input = puzzle.load_input().await?;

        let solution = aoc::solve(puzzle, input);
        println!("{}", solution.0);
        println!("{}", solution.1);
        Ok(())
    }
}
