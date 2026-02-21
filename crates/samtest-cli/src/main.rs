use anyhow::Result;
use clap::{Parser, Subcommand};
use samtest_core::{install_panic_hook, TestCollector};
use std::io::{BufRead, BufReader};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Parser)]
#[command(name = "samtest")]
#[command(about = "Vitest-inspired testing for Rust", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run {
        pattern: Option<String>,
    },
    Watch {
        #[arg(long, default_value_t = true)]
        clear: bool,
        #[arg(long)]
        smart: bool,
    },
}

fn main() -> Result<()> {
    install_panic_hook();
    let cli = Cli::parse();
    match cli.command {
        Commands::Run { pattern } => run_once(pattern, None),
        Commands::Watch { clear, smart } => watch(clear, smart),
    }
}

fn run_once(pattern: Option<String>, package: Option<String>) -> Result<()> {
    test_discovery::generate_test_harness(std::path::Path::new("."))?;
    let mut cmd = Command::new("cargo");
    cmd.arg("test");
    if let Some(package) = package {
        cmd.args(["-p", &package]);
    }
    if let Some(pattern) = pattern {
        cmd.arg(pattern);
    }
    cmd.arg("--message-format=json")
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit());

    let mut child = cmd.spawn()?;
    let stdout = child.stdout.take().expect("missing stdout");
    let reader = BufReader::new(stdout);
    let mut collector = TestCollector::new();
    let start = Instant::now();
    for line in reader.lines() {
        if let Ok(line) = line {
            collector.ingest_line(&line);
        }
    }
    let status = child.wait()?;
    let duration = start.elapsed();
    println!("{}", collector.render(duration));
    if !status.success() {
        std::process::exit(status.code().unwrap_or(1));
    }
    Ok(())
}

fn watch(clear: bool, smart: bool) -> Result<()> {
    use notify::{Config, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
    let (tx, rx) = std::sync::mpsc::channel();
    let mut watcher = RecommendedWatcher::new(tx, Config::default())?;
    let _ = watcher.watch(std::path::Path::new("src"), RecursiveMode::Recursive);
    let _ = watcher.watch(std::path::Path::new("tests"), RecursiveMode::Recursive);

    let mut last_run = Instant::now() - Duration::from_secs(10);
    let smart_map = if smart {
        smart_watch::build_package_map()?
    } else {
        smart_watch::PackageMap::default()
    };
    let _ = run_once(None, None);
    loop {
        if let Ok(event) = rx.recv() {
            let Ok(event) = event else {
                continue;
            };
            if !matches!(event.kind, EventKind::Modify(_)) {
                continue;
            }
            if last_run.elapsed() < Duration::from_millis(200) {
                continue;
            }
            last_run = Instant::now();
            if clear {
                print!("\x1B[2J\x1B[1;1H");
            }
            let package = if smart {
                smart_map.package_for_paths(&event.paths)
            } else {
                None
            };
            if smart {
                let _ = run_once(None, package.clone());
                if package.is_none() {
                    let _ = run_once(None, None);
                }
            } else {
                let _ = run_once(None, None);
            }
        }
    }
}

mod smart_watch;
mod test_discovery;
