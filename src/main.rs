mod metrics;
mod parser;
mod pipeline;

use clap::Parser;
use pipeline::{Pipeline, PipelineConfig};
use std::process;

#[derive(Parser, Debug)]
#[command(
    name = "stream-reduce",
    version,
    about = "Real-time streaming log aggregator with sliding window statistics",
    long_about = "A CLI tool that reads log streams from stdin, extracts numeric values using regex,\nand computes real-time statistics over a sliding time window.\n\nLike Prometheus, but for your command line."
)]
struct Args {
    #[arg(
        short,
        long,
        help = "Regex pattern with named capture group (?P<val>...)",
        value_name = "REGEX"
    )]
    pattern: String,

    #[arg(
        short,
        long,
        default_value = "10",
        help = "Sliding window size in seconds",
        value_name = "SECONDS"
    )]
    window: usize,

    #[arg(
        short,
        long,
        default_value = "count,avg,p50,p90,p99",
        help = "Comma-separated list of stats to display",
        value_name = "STATS"
    )]
    stats: String,
}

fn main() {
    let args = Args::parse();

    if let Err(e) = parser::ValueParser::new(&args.pattern) {
        eprintln!("Error: {}", e);
        process::exit(1);
    }

    if args.window == 0 {
        eprintln!("Error: Window size must be greater than 0");
        process::exit(1);
    }

    let stats: Vec<String> = args
        .stats
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect();

    if stats.is_empty() {
        eprintln!("Error: At least one stat must be specified");
        process::exit(1);
    }

    let valid_stats = ["count", "avg", "mean", "min", "max", "p50", "p90", "p99"];
    for stat in &stats {
        if !valid_stats.contains(&stat.to_lowercase().as_str()) {
            eprintln!(
                "Error: Unknown stat '{}'. Valid options: {}",
                stat,
                valid_stats.join(", ")
            );
            process::exit(1);
        }
    }

    let config = PipelineConfig {
        pattern: args.pattern,
        window_secs: args.window,
        stats,
    };

    let pipeline = Pipeline::new(config);

    if let Err(e) = pipeline.run() {
        eprintln!("Error: {}", e);
        process::exit(1);
    }
}
