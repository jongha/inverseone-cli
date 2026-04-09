use clap::{Parser, Subcommand};
use std::process;

#[derive(Parser)]
#[command(name = "inverseone", version, about = "Market data for contrarian minds")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Fetch stock quotes
    Quote {
        /// Stock symbols (e.g. AAPL 005930.KS)
        #[arg(required = true)]
        symbols: Vec<String>,
    },
    /// Search for stock symbols
    Search {
        /// Search query (e.g. samsung, apple)
        query: String,
    },
    /// Show world market indices
    Index {
        /// Index codes (e.g. KOSPI DJI SPX). If omitted, shows all major indices.
        codes: Vec<String>,
    },
    /// Show exchange rates and commodities
    Market {
        /// Market codes (e.g. USDKRW GOLD WTI). If omitted, shows defaults.
        codes: Vec<String>,
    },
}

fn main() {
    let cli = Cli::parse();
    let client = match inverseone::Client::new() {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: {e}");
            process::exit(1);
        }
    };

    match cli.command {
        Commands::Quote { symbols } => match client.quote(&symbols) {
            Ok(quotes) => {
                println!("{}", serde_json::to_string_pretty(&quotes).unwrap());
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        },
        Commands::Search { query } => match client.search(&query) {
            Ok(results) => {
                println!("{}", serde_json::to_string_pretty(&results).unwrap());
            }
            Err(e) => {
                eprintln!("error: {e}");
                process::exit(1);
            }
        },
        Commands::Index { codes } => {
            let codes = if codes.is_empty() {
                inverseone::DEFAULT_INDICES.iter().map(|s| s.to_string()).collect()
            } else {
                codes
            };
            match client.index(&codes) {
                Ok(indices) => {
                    println!("{}", serde_json::to_string_pretty(&indices).unwrap());
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    process::exit(1);
                }
            }
        }
        Commands::Market { codes } => {
            let codes = if codes.is_empty() {
                inverseone::DEFAULT_MARKET.iter().map(|s| s.to_string()).collect()
            } else {
                codes
            };
            match client.market(&codes) {
                Ok(items) => {
                    println!("{}", serde_json::to_string_pretty(&items).unwrap());
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    process::exit(1);
                }
            }
        }
    }
}
