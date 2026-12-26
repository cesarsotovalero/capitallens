use anyhow::{Context, Result, bail};
use capitallens::{EXAMPLES, RULES, answer, language::*, law, mcp};
use clap::{Parser, Subcommand};
use std::{fs, path::PathBuf, process::ExitCode};

/// What a loan or a derivative costs a bank in capital, with the law behind every number.
/// Educational, not for regulatory reporting.
#[derive(Parser)]
#[command(version)]
struct Arguments {
    /// Rules to use instead of the built-in ones. `capitallens rules` prints those
    #[arg(long, global = true)]
    rules: Option<PathBuf>,
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Print an example deal, to save and change
    Example {
        /// home-loan, company-loan, housing-association, office-building or loan-and-swap
        #[arg(default_value = "home-loan")]
        name: String,
    },
    /// Calculate the capital that a deal takes, and what it earns on it
    Price {
        deal: PathBuf,
        /// Print every step as JSON
        #[arg(long)]
        json: bool,
    },
    /// Show the steps behind a number, with the words of the law
    Why {
        deal: PathBuf,
        /// A name from the rules, such as standard_weight or capital
        #[arg(default_value = "deal_rwa")]
        result: String,
    },
    /// Find changes to the deal that lower its capital
    Cheaper {
        deal: PathBuf,
        /// How many to show
        #[arg(long, default_value_t = 10)]
        top: usize,
    },
    /// Print an article of the law, such as "CRR 122"
    Law { article: String },
    /// Print the rules, to read or to change
    Rules,
    /// Answer an assistant over standard input and output (Model Context Protocol)
    Mcp,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let arguments = Arguments::parse();
    let rules = match &arguments.rules {
        Some(path) => read(path)?,
        None => RULES.to_string(),
    };
    let book = Book::parse(&rules).context("the rules can't be read")?;
    match arguments.command {
        Command::Example { name } => match EXAMPLES.iter().find(|example| example.0 == name) {
            Some((_, text)) => print!("{text}"),
            None => bail!("the examples are {}", EXAMPLES.map(|example| example.0).join(", ")),
        },
        Command::Price { deal, json } => {
            let deal = open(&book, &deal)?;
            if json {
                println!("{}", serde_json::to_string_pretty(&answer::price(&book, &deal)?)?);
            } else {
                print!("{}", answer::summary(&book, &deal)?);
            }
        }
        Command::Why { deal, result } => {
            let deal = open(&book, &deal)?;
            print!("{}", answer::why(&book, &deal, &result)?);
        }
        Command::Cheaper { deal, top } => print!("{}", answer::proposals(&book, &open(&book, &deal)?, top)?),
        Command::Law { article } => println!("{}", law::text(&article)?.trim_end()),
        Command::Rules => print!("{rules}"),
        Command::Mcp => mcp::serve(book)?,
    }
    Ok(())
}

fn read(path: &PathBuf) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("can't read {}", path.display()))
}

fn open(book: &Book, path: &PathBuf) -> Result<Deal> {
    book.deal(&read(path)?).with_context(|| path.display().to_string())
}
