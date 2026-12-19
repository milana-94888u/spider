use anyhow::Context;
use clap::Parser;
use std::path::PathBuf;
use url::Url;

mod crawler;
mod saving_images;
mod url_filename;

use crawler::crawl_recursively;

use crate::crawler::{PageReport, PageReportOk};

#[derive(Parser, Debug)]
#[command(
    name = "spider",
    about = "A simple web scraper to download images.",
    version = "1.0"
)]
struct Args {
    #[arg(short, long, default_value_t = false)]
    pub recursive: bool,
    #[arg(short, long, default_value_t = false)]
    pub verbose: bool,
    #[arg(short, long, default_value_t = 5, requires = "recursive")]
    pub level: usize,
    #[arg(short, long, default_value = "./data/")]
    pub path: PathBuf,
    pub url: String,
}

fn print_ok_report(url: &String, ok_report: &PageReportOk, verbose: bool) {
    let mut successful = Vec::new();
    let mut failures = Vec::new();
    for ir in &ok_report.images {
        match ir {
            Ok(saved_image) => successful.push(saved_image),
            Err(error) => failures.push(error),
        }
    }
    if failures.is_empty() {
        println!(
            "\x1b[34m{}\x1b[0m\x1b[32m: processed successfully, saved \x1b[0m\x1b[35m{}\x1b[0m\x1b[32m image(s) to \x1b[0m\x1b[34m{:?}\x1b[0m",
            url,
            ok_report.images.len(),
            ok_report.saved_path,
        );
    } else {
        println!(
            "\x1b[34m{}\x1b[0m\x1b[33m: processed partially, saved \x1b[0m\x1b[35m{}\x1b[0m\x1b[33m image(s) to \x1b[0m\x1b[34m{:?}\x1b[0m\x1b[33m, failed to save \x1b[0m\x1b[35m{}\x1b[0m\x1b[33m image(s)\x1b[0m",
            url,
            successful.len(),
            ok_report.saved_path,
            failures.len()
        );
    }
    if verbose {
        for si in successful {
            println!(
                "\tSaved \x1b[34m{}\x1b[0m to \x1b[34m{}\x1b[0m",
                si.absolute_url,
                si.local_path.to_string_lossy()
            );
        }
    }
    for err in failures {
        println!("\t\x1b[31m{}\x1b[0m", err);
    }
}

fn print_report(report: &PageReport, verbose: bool) {
    match &report.result {
        Ok(ok_report) => {
            print_ok_report(&report.url, ok_report, verbose);
        }
        Err(err) => {
            println!("{}: failed, {}", report.url, err);
        }
    }
}

fn main() -> anyhow::Result<()> {
    let args = Args::parse();
    std::fs::create_dir_all(&args.path)
        .with_context(|| format!("failed to create directory '{:#?}'", args.path))?;
    let url =
        Url::parse(&args.url).with_context(|| format!("failed to parse url '{}'", args.url))?;
    let max_level = if args.recursive { args.level } else { 0 };
    for report in crawl_recursively(&url, max_level, &args.path) {
        print_report(&report, args.verbose);
    }
    Ok(())
}
