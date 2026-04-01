use crate::metrics::{StatsSnapshot, WindowHistogram};
use crate::parser::ValueParser;
use crossbeam_channel::{bounded, select, Receiver, Sender};
use crossterm::{
    cursor, execute,
    terminal::{Clear, ClearType},
};
use std::io::{self, BufRead, BufReader, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

const CHANNEL_CAPACITY: usize = 10_000;
const PARSE_ERROR_LOG_INTERVAL: u64 = 100;

#[derive(Debug, Clone)]
pub struct PipelineConfig {
    pub pattern: String,
    pub window_secs: usize,
    pub stats: Vec<String>,
}

pub struct Pipeline {
    config: PipelineConfig,
    shutdown: Arc<AtomicBool>,
}

impl Pipeline {
    pub fn new(config: PipelineConfig) -> Self {
        Self {
            config,
            shutdown: Arc::new(AtomicBool::new(false)),
        }
    }

    pub fn run(&self) -> io::Result<()> {
        let shutdown = self.shutdown.clone();
        ctrlc::set_handler(move || {
            shutdown.store(true, Ordering::SeqCst);
        })
        .expect("Failed to set Ctrl+C handler");

        let (line_tx, line_rx) = bounded::<String>(CHANNEL_CAPACITY);
        let (value_tx, value_rx) = bounded::<u64>(CHANNEL_CAPACITY);
        let (stats_tx, stats_rx) = bounded::<StatsSnapshot>(1);

        let ingest_shutdown = self.shutdown.clone();
        let ingest_handle = thread::spawn(move || {
            ingest_thread(line_tx, ingest_shutdown);
        });

        let parser = ValueParser::new(&self.config.pattern)
            .expect("Invalid pattern");
        let parse_shutdown = self.shutdown.clone();
        let parse_handle = thread::spawn(move || {
            parse_thread(parser, line_rx, value_tx, parse_shutdown);
        });

        let window_secs = self.config.window_secs;
        let agg_shutdown = self.shutdown.clone();
        let agg_handle = thread::spawn(move || {
            aggregate_thread(window_secs, value_rx, stats_tx, agg_shutdown);
        });

        let stats_list = self.config.stats.clone();
        let output_shutdown = self.shutdown.clone();
        let output_handle = thread::spawn(move || {
            output_thread(stats_list, stats_rx, output_shutdown);
        });

        ingest_handle.join().ok();
        parse_handle.join().ok();
        agg_handle.join().ok();
        output_handle.join().ok();

        execute!(io::stdout(), cursor::Show)?;
        println!("\n[stream-reduce] Shutdown complete.");
        Ok(())
    }

    #[allow(dead_code)]
    pub fn request_shutdown(&self) {
        self.shutdown.store(true, Ordering::SeqCst);
    }
}

fn ingest_thread(tx: Sender<String>, shutdown: Arc<AtomicBool>) {
    let stdin = io::stdin();
    let reader = BufReader::new(stdin.lock());

    for line in reader.lines() {
        if shutdown.load(Ordering::Relaxed) {
            break;
        }
        match line {
            Ok(l) => {
                if tx.send(l).is_err() {
                    break;
                }
            }
            Err(_) => break,
        }
    }
}

fn parse_thread(
    parser: ValueParser,
    rx: Receiver<String>,
    tx: Sender<u64>,
    shutdown: Arc<AtomicBool>,
) {
    let mut parse_error_count: u64 = 0;

    loop {
        if shutdown.load(Ordering::Relaxed) {
            break;
        }

        select! {
            recv(rx) -> msg => {
                match msg {
                    Ok(line) => {
                        match parser.parse_line(&line) {
                            Ok(Some(val)) => {
                                if tx.send(val).is_err() {
                                    break;
                                }
                            }
                            Ok(None) => {}
                            Err(err) => {
                                parse_error_count += 1;
                                if parse_error_count == 1
                                    || parse_error_count % PARSE_ERROR_LOG_INTERVAL == 0
                                {
                                    eprintln!(
                                        "[parse-thread] parse errors: {}, latest: {}",
                                        parse_error_count, err
                                    );
                                }
                            }
                        }
                    }
                    Err(_) => break,
                }
            }
            default(Duration::from_millis(100)) => {}
        }
    }
}

fn aggregate_thread(
    window_secs: usize,
    rx: Receiver<u64>,
    tx: Sender<StatsSnapshot>,
    shutdown: Arc<AtomicBool>,
) {
    let mut histogram = WindowHistogram::new(window_secs);
    let tick = crossbeam_channel::tick(Duration::from_secs(1));

    loop {
        if shutdown.load(Ordering::Relaxed) {
            break;
        }

        select! {
            recv(rx) -> msg => {
                match msg {
                    Ok(val) => {
                        histogram.add_value(val);
                    }
                    Err(_) => break,
                }
            }
            recv(tick) -> _ => {
                histogram.maybe_rotate();
                let snap = histogram.snapshot();
                let _ = tx.try_send(snap);
            }
            default(Duration::from_millis(50)) => {
                histogram.maybe_rotate();
            }
        }
    }
}

fn output_thread(
    stats: Vec<String>,
    rx: Receiver<StatsSnapshot>,
    shutdown: Arc<AtomicBool>,
) {
    let mut stdout = io::stdout();
    let _ = execute!(stdout, cursor::Hide);

    loop {
        if shutdown.load(Ordering::Relaxed) {
            break;
        }

        select! {
            recv(rx) -> msg => {
                match msg {
                    Ok(snap) => {
                        render_stats(&mut stdout, &snap, &stats);
                    }
                    Err(_) => break,
                }
            }
            default(Duration::from_millis(100)) => {}
        }
    }
}

fn render_stats(stdout: &mut io::Stdout, snap: &StatsSnapshot, stats: &[String]) {
    let _ = execute!(stdout, cursor::MoveTo(0, 0), Clear(ClearType::All));

    writeln!(stdout, "╔══════════════════════════════════════╗").ok();
    writeln!(stdout, "║       stream-reduce  LIVE STATS      ║").ok();
    writeln!(stdout, "╠══════════════════════════════════════╣").ok();

    for stat in stats {
        let value = match stat.to_lowercase().as_str() {
            "count" => format!("{}", snap.count),
            "avg" | "mean" => format!("{:.2}", snap.mean),
            "min" => format!("{}", snap.min),
            "max" => format!("{}", snap.max),
            "p50" => format!("{}", snap.p50),
            "p90" => format!("{}", snap.p90),
            "p99" => format!("{}", snap.p99),
            _ => "N/A".to_string(),
        };
        writeln!(stdout, "║  {:>8}: {:>24}  ║", stat.to_uppercase(), value).ok();
    }

    writeln!(stdout, "╚══════════════════════════════════════╝").ok();
    writeln!(stdout).ok();
    writeln!(stdout, "  Press Ctrl+C to exit").ok();
    let _ = stdout.flush();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_thread_skips_unmatched_and_keeps_valid_values() {
        let parser = ValueParser::new(r"latency=(?P<val>\d+)").unwrap();
        let (line_tx, line_rx) = bounded::<String>(16);
        let (value_tx, value_rx) = bounded::<u64>(16);
        let shutdown = Arc::new(AtomicBool::new(false));

        line_tx.send("noise".to_string()).unwrap();
        line_tx.send("latency=42".to_string()).unwrap();
        line_tx.send("still-noise".to_string()).unwrap();
        drop(line_tx);

        parse_thread(parser, line_rx, value_tx, shutdown);

        let values: Vec<u64> = value_rx.try_iter().collect();
        assert_eq!(values, vec![42]);
    }

    #[test]
    fn test_parse_thread_continues_after_parse_error() {
        let parser = ValueParser::new(r"latency=(?P<val>\S+)").unwrap();
        let (line_tx, line_rx) = bounded::<String>(16);
        let (value_tx, value_rx) = bounded::<u64>(16);
        let shutdown = Arc::new(AtomicBool::new(false));

        line_tx.send("latency=10".to_string()).unwrap();
        line_tx.send("latency=oops".to_string()).unwrap();
        line_tx.send("latency=20".to_string()).unwrap();
        drop(line_tx);

        parse_thread(parser, line_rx, value_tx, shutdown);

        let values: Vec<u64> = value_rx.try_iter().collect();
        assert_eq!(values, vec![10, 20]);
    }
}
