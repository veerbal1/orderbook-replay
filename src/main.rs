use clap::Parser;
use csv::Reader;
use serde::Deserialize;
use std::error::Error;

// CLI arguments parser
#[derive(Parser)]
#[command(name = "orderbook-replay")]
struct Cli {
    /// Path to the input CSV file
    #[arg(short, long)]
    input: String,
}

#[derive(Debug, Deserialize)]
struct Trade {
    price: f64,
    quantity: u32,
    timestamp: u64,
    side: Side,
}

#[derive(Debug, Deserialize)]
enum Side {
    Buy,
    Sell,
}

fn run(input: &str) -> Result<Vec<Trade>, Box<dyn Error>> {
    let mut rdr = Reader::from_path(input)?;
    let mut trades = Vec::new();
    // Deserialize each row into a Trade struct
    for result in rdr.deserialize() {
        let trade: Trade = result?;
        trades.push(trade);
    }
    Ok(trades)
}

fn main() {
    // Parse CLI arguments
    let cli = Cli::parse();
    // Execute ingestion and handle errors
    match run(&cli.input) {
        Ok(trades) => println!("Loaded {} trades", trades.len()),
        Err(err) => eprintln!("Error reading CSV: {}", err),
    }
}
