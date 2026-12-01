use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;
use reqwest::Client;

#[tokio::main]
async fn main() -> Result<()> {
    Args::parse().run().await
}

#[derive(Debug, Clone, Parser)]
struct Args {
    /// Your session has a cookie of the form: 'session=ABC..DEF'
    /// Supply the value part of this cookie ('ABC...DEF') to this argument.
    #[arg(long, env = "AOC_COOKIE")]
    cookie: String,

    year: u16,

    day: u8,
}

impl Args {
    async fn run(self) -> Result<()> {
        let puzzle = PuzzleId {
            year: self.year,
            day: self.day,
        };

        let output_path = puzzle.input_file();
        if tokio::fs::try_exists(&output_path).await? {
            println!("Puzzle input already pulled.");
            return Ok(());
        }

        // SAFETY: input files live in the year directory
        tokio::fs::create_dir_all(output_path.parent().unwrap()).await?;

        let client = self.build_client()?;
        let puzzle_input = puzzle.download_input(&client).await?;

        tokio::fs::write(output_path, puzzle_input).await?;

        Ok(())
    }

    fn build_client(&self) -> Result<Client> {
        use reqwest::header;
        let mut headers = header::HeaderMap::new();
        headers.insert(
            header::COOKIE,
            header::HeaderValue::from_str(format!("session={}", self.cookie).as_str())?,
        );

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;

        Ok(client)
    }
}

struct PuzzleId {
    pub year: u16,
    pub day: u8,
}

impl PuzzleId {
    fn url(&self) -> String {
        format!(
            "https://adventofcode.com/{}/day/{}/input",
            self.year, self.day
        )
    }

    fn input_file(&self) -> PathBuf {
        PathBuf::from(format!("./inputs/{}/{}", self.year, self.day))
    }

    async fn download_input(&self, client: &Client) -> Result<String> {
        Ok(client.get(self.url()).send().await?.text().await?)
    }
}
