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
    #[arg(short, long, default_value_t = 5, requires = "recursive")]
    pub level: usize,
    #[arg(short, long, default_value = "./data/")]
    pub path: PathBuf,
    pub url: String,
}

fn print_ok_report(url: &String, ok_report: &PageReportOk) {
    let mut n_success = 0;
    let mut failures = Vec::new();
    for ir in &ok_report.images {
        match ir {
            Ok(..) => n_success += 1,
            Err(error) => failures.push(error),
        }
    }
    if failures.is_empty() {
        println!(
            "{}: processed successfully, saved {} image(s) to {:?}",
            url,
            ok_report.images.len(),
            ok_report.saved_path,
        );
        return;
    }
    println!("{}: processed partially, saved {} image(s) to {:?}, failed to save {} image(s)", url, n_success, ok_report.saved_path, failures.len());
    for err in failures {
        println!("\t{}", err);
    }
}

fn print_report(report: &PageReport) {
    match &report.result {
        Ok(ok_report) => {
            print_ok_report(&report.url, ok_report);
        },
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
        print_report(&report);
    }
    Ok(())
}
