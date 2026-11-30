use clap::{CommandFactory, Parser as _, error::ErrorKind};
use miette::{IntoDiagnostic, Result, WrapErr};
use nom::{IResult, Parser, bytes::complete::tag, character::complete, sequence::preceded};
use reqwest::{
    blocking::{Client, Response},
    header::{COOKIE, USER_AGENT},
};
use std::{fs, path::PathBuf};

/// Advent of Code asks automated tools to identify themselves and how to reach their author
const USER_AGENT_VALUE: &str = "get-input (+https://github.com/kristoferssolo/Advent-of-Code)";
const INPUT_FILES: [&str; 2] = ["input1.txt", "input2.txt"];

#[derive(clap::Parser, Debug)]
#[command(version)]
struct Args {
    /// Day formatted as `day-01`, matching the other recipes in the repo
    #[arg(short, long)]
    day: String,
    /// Justfile directory, so paths resolve from the year root wherever this runs
    #[arg(long)]
    current_working_directory: PathBuf,
    /// Fetch again even if the input files already exist
    #[arg(long)]
    force: bool,
}

fn parse_day(input: &str) -> IResult<&str, u32> {
    preceded(tag("day-"), complete::u32).parse(input)
}

fn main() -> Result<()> {
    let args = Args::parse();
    let Ok((_, day)) = parse_day(&args.day) else {
        Args::command()
            .error(
                ErrorKind::ValueValidation,
                format!("day `{}` must be formatted as `day-01`", args.day),
            )
            .exit()
    };

    let day_dir = args.current_working_directory.join(&args.day);
    let file_paths = INPUT_FILES.map(|name| day_dir.join(name));
    if !args.force && file_paths.iter().all(|path| path.exists()) {
        println!(
            "inputs for {} already exist, pass --force to fetch again",
            args.day
        );
        return Ok(());
    }

    // A missing .env is fine when SESSION comes from the environment
    dotenvy::dotenv().ok();
    let session = std::env::var("SESSION")
        .into_diagnostic()
        .wrap_err("SESSION is not set, add your adventofcode.com session cookie to .env")?;

    let url = format!("https://adventofcode.com/2026/day/{day}/input");
    println!("fetching {url}");
    let input = Client::new()
        .get(&url)
        .header(COOKIE, format!("session={}", session.trim()))
        .header(USER_AGENT, USER_AGENT_VALUE)
        .send()
        .and_then(Response::error_for_status)
        .and_then(Response::text)
        .into_diagnostic()
        .wrap_err_with(|| {
            format!("failed to fetch {url}, check that SESSION is valid and the day is unlocked")
        })?;

    for path in &file_paths {
        fs::write(path, &input)
            .into_diagnostic()
            .wrap_err_with(|| format!("failed to write {}", path.display()))?;
        println!("wrote {}", path.display());
    }

    Ok(())
}
