use std::fs::OpenOptions;
use std::io::Write;
use std::time::{Duration, Instant};

use clap::Parser;
use serde::Serialize;

#[derive(Parser)]
#[command(name = "rust-http-watch")]
#[command(about = "Check HTTP endpoint availability")]
struct Cli {
    url: String,
    #[arg(short, long, default_value_t = 30)]
    timeout: u64,
    #[arg(short, long)]
    log: Option<String>,
}

#[derive(Serialize)]
struct CheckRecord {
    url: String,
    status: u16,
    latency_ms: u128,
}

fn main() {
    let cli = Cli::parse();
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(cli.timeout)))
        .build()
        .new_agent();

    let start = Instant::now();
    match agent.get(&cli.url).call() {
        Ok(response) => {
            let status = response.status().as_u16();
            let record = CheckRecord {
                url: cli.url.clone(),
                status,
                latency_ms: start.elapsed().as_millis(),
            };
            println!("{} {} ms", status, record.latency_ms);
            if let Some(path) = cli.log {
                let mut file = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(path)
                    .unwrap();
                writeln!(file, "{}", serde_json::to_string(&record).unwrap()).unwrap();
            }
        }
        Err(error) => {
            eprintln!("Request failed: {error}");
            std::process::exit(1);
        }
    }
}
