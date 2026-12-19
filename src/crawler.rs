use anyhow::Context;
use scraper::{Html, Selector};
use std::collections::HashSet;
use std::path::PathBuf;
use url::Url;

use crate::saving_images::{get_image_result, SaveImageError, SavedImage};
use crate::url_filename::{normalize_url, url_to_safe_name};

pub struct PageReport {
    pub url: String,
    pub result: anyhow::Result<PageReportOk>,
}

pub struct PageReportOk {
    pub saved_path: PathBuf,
    pub images: Vec<Result<SavedImage, SaveImageError>>,
}

impl PageReport {
    fn from_err(url: &Url, err: anyhow::Error) -> PageReport {
        PageReport {
            url: url.to_string(),
            result: Err(err),
        }
    }

    fn from_url_err(url: &String, err: anyhow::Error) -> PageReport {
        PageReport {
            url: url.clone(),
            result: Err(err),
        }
    }

    fn from_image_results(
        url: &Url,
        path: &PathBuf,
        image_results: Vec<Result<SavedImage, SaveImageError>>,
    ) -> PageReport {
        PageReport {
            url: url.to_string(),
            result: Ok(PageReportOk {
                saved_path: path.clone(),
                images: image_results,
            }),
        }
    }
}

fn process_page(url: &Url, base_path: &PathBuf) -> anyhow::Result<(PageReport, Vec<String>)> {
    let save_path = base_path.join(url_to_safe_name(url));
    std::fs::create_dir(&save_path)?;
    let resp = reqwest::blocking::get(url.clone())
        .with_context(|| format!("failed to make a get request to '{}'", url))?
        .text()
        .with_context(|| format!("couldn't decode the response at '{}'", url))?;
    let document = Html::parse_document(&resp);

    let img_selector = Selector::parse("img[src]").unwrap();
    let links_selector = Selector::parse("a[href]").unwrap();
    let imgs = document.select(&img_selector);
    let report = PageReport::from_image_results(
        url,
        base_path,
        imgs.filter_map(|el| el.value().attr("src"))
            .map(|src| get_image_result(url, src, &save_path))
            .collect(),
    );
    let links = document
        .select(&links_selector)
        .filter_map(|el| el.value().attr("href"))
        .map(|href| href.to_string())
        .collect();
    Ok((report, links))
}

fn crawl_page(
    url: &Url,
    depth: usize,
    max_depth: usize,
    visited: &mut HashSet<Url>,
    pages: &mut Vec<PageReport>,
    base_path: &PathBuf,
) {
    if depth > max_depth {
        return;
    }
    if !visited.insert(url.clone()) {
        return;
    }
    match process_page(url, &base_path) {
        Ok((report, subpages)) => {
            pages.push(report);
            for subpage in &subpages {
                match normalize_url(url, subpage) {
                    Ok(suburl) => {
                        crawl_page(&suburl, depth + 1, max_depth, visited, pages, base_path);
                    }
                    Err(err) => {
                        pages.push(PageReport::from_url_err(subpage, err));
                    }
                }
            }
        }
        Err(err) => {
            pages.push(PageReport::from_err(url, err));
        }
    }
}

pub fn crawl_recursively(url: &Url, max_level: usize, base_path: &PathBuf) -> Vec<PageReport> {
    let mut visited: HashSet<Url> = Default::default();
    let mut reports: Vec<PageReport> = vec![];
    crawl_page(&url, 0, max_level, &mut visited, &mut reports, base_path);
    reports
}
