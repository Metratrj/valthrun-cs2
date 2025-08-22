//! Link checking module for validating all links in documentation

use anyhow::{Context, Result};
use reqwest::Client;
use scraper::{Html, Selector};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::{TestConfig, TestResultTrait, TestStats};

/// Link checker for validating internal and external links
pub struct LinkChecker<'a> {
    client: &'a Client,
    config: &'a TestConfig,
}

/// Results of link checking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkCheckResults {
    /// All links found and their status
    pub links: Vec<LinkResult>,
    
    /// Summary statistics
    pub stats: LinkStats,
    
    /// Broken links summary
    pub broken_links: Vec<BrokenLink>,
}

/// Statistics for link checking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkStats {
    pub total_links: usize,
    pub valid_links: usize,
    pub broken_links: usize,
    pub external_links: usize,
    pub internal_links: usize,
    pub skipped_links: usize,
}

/// Result for a single link
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LinkResult {
    /// The URL that was checked
    pub url: String,
    
    /// Source file containing the link
    pub source_file: PathBuf,
    
    /// Link type (internal, external, etc.)
    pub link_type: LinkType,
    
    /// Check status
    pub status: LinkStatus,
    
    /// Response time in milliseconds
    pub response_time_ms: Option<u64>,
    
    /// HTTP status code (for external links)
    pub http_status: Option<u16>,
    
    /// Error message if link check failed
    pub error: Option<String>,
}

/// Broken link information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BrokenLink {
    pub url: String,
    pub source_file: PathBuf,
    pub error: String,
    pub suggestions: Vec<String>,
}

/// Type of link
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LinkType {
    Internal,
    External,
    Anchor,
    Email,
    Phone,
    Fragment,
}

/// Status of link check
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LinkStatus {
    Valid,
    Broken,
    Skipped,
    Redirect(String),
}

impl<'a> LinkChecker<'a> {
    /// Creates a new link checker
    pub fn new(client: &'a Client, config: &'a TestConfig) -> Self {
        Self { client, config }
    }

    /// Checks all links in the documentation directory
    pub async fn check_all_links(&self, docs_root: &Path) -> Result<LinkCheckResults> {
        let mut all_links = Vec::new();
        let mut internal_links = HashSet::new();
        
        // First pass: collect all HTML files and extract links
        for entry in WalkDir::new(docs_root)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("html"))
        {
            let file_path = entry.path();
            let links = self.extract_links_from_file(file_path).await?;
            
            for link in links {
                if link.link_type == LinkType::Internal {
                    internal_links.insert(link.url.clone());
                }
                all_links.push(link);
            }
        }

        // Second pass: validate all links
        let mut results = Vec::new();
        let mut broken_links = Vec::new();
        
        println!("  🔍 Checking {} links...", all_links.len());
        
        for mut link in all_links {
            match self.check_single_link(&link, docs_root, &internal_links).await {
                Ok(status) => {
                    link.status = status;
                    
                    if matches!(link.status, LinkStatus::Broken) {
                        broken_links.push(BrokenLink {
                            url: link.url.clone(),
                            source_file: link.source_file.clone(),
                            error: link.error.clone().unwrap_or_default(),
                            suggestions: self.suggest_fixes(&link.url, &internal_links),
                        });
                    }
                }
                Err(e) => {
                    link.status = LinkStatus::Broken;
                    link.error = Some(e.to_string());
                    
                    broken_links.push(BrokenLink {
                        url: link.url.clone(),
                        source_file: link.source_file.clone(),
                        error: e.to_string(),
                        suggestions: self.suggest_fixes(&link.url, &internal_links),
                    });
                }
            }
            
            results.push(link);
        }

        // Calculate statistics
        let stats = self.calculate_stats(&results);
        
        println!("  ✅ Link check complete: {}/{} links valid", 
            stats.valid_links, stats.total_links);

        Ok(LinkCheckResults {
            links: results,
            stats,
            broken_links,
        })
    }

    /// Extracts all links from a single HTML file
    async fn extract_links_from_file(&self, file_path: &Path) -> Result<Vec<LinkResult>> {
        let content = tokio::fs::read_to_string(file_path).await
            .with_context(|| format!("Failed to read file: {}", file_path.display()))?;

        let document = Html::parse_document(&content);
        let link_selector = Selector::parse("a[href], link[href], img[src], script[src]").unwrap();
        
        let mut links = Vec::new();

        for element in document.select(&link_selector) {
            let url = element.value().attr("href")
                .or_else(|| element.value().attr("src"))
                .unwrap_or_default();

            if url.is_empty() {
                continue;
            }

            let link_type = self.classify_link(url);
            
            // Skip certain types if configured to do so
            if self.should_skip_link(url, &link_type) {
                continue;
            }

            links.push(LinkResult {
                url: url.to_string(),
                source_file: file_path.to_path_buf(),
                link_type,
                status: LinkStatus::Valid, // Will be updated during checking
                response_time_ms: None,
                http_status: None,
                error: None,
            });
        }

        Ok(links)
    }

    /// Classifies a link by its URL pattern
    fn classify_link(&self, url: &str) -> LinkType {
        if url.starts_with("mailto:") {
            LinkType::Email
        } else if url.starts_with("tel:") {
            LinkType::Phone
        } else if url.starts_with('#') {
            LinkType::Fragment
        } else if url.starts_with("http://") || url.starts_with("https://") {
            LinkType::External
        } else {
            LinkType::Internal
        }
    }

    /// Determines if a link should be skipped based on configuration
    fn should_skip_link(&self, url: &str, link_type: &LinkType) -> bool {
        // Check ignore patterns
        for pattern in &self.config.ignore_patterns {
            if url.contains(pattern) {
                return true;
            }
        }

        // Skip external links if not configured to check them
        if matches!(link_type, LinkType::External) && !self.config.check_external_links {
            return true;
        }

        false
    }

    /// Checks a single link and returns its status
    async fn check_single_link(
        &self,
        link: &LinkResult,
        docs_root: &Path,
        internal_links: &HashSet<String>,
    ) -> Result<LinkStatus> {
        match &link.link_type {
            LinkType::Internal => self.check_internal_link(&link.url, docs_root).await,
            LinkType::External => self.check_external_link(&link.url).await,
            LinkType::Anchor => Ok(LinkStatus::Valid), // Assume anchors are valid for now
            LinkType::Email | LinkType::Phone => Ok(LinkStatus::Valid), // These are typically valid
            LinkType::Fragment => self.check_fragment_link(&link.url, &link.source_file).await,
        }
    }

    /// Checks an internal link
    async fn check_internal_link(&self, url: &str, docs_root: &Path) -> Result<LinkStatus> {
        // Normalize the URL
        let normalized_url = self.normalize_internal_url(url);
        
        // Convert to file path
        let file_path = if normalized_url.starts_with("./") {
            docs_root.join(&normalized_url[2..])
        } else if normalized_url.starts_with('/') {
            docs_root.join(&normalized_url[1..])
        } else {
            docs_root.join(&normalized_url)
        };

        // Check if file exists
        if file_path.exists() {
            Ok(LinkStatus::Valid)
        } else {
            // Try with .html extension if it doesn't exist
            let html_path = file_path.with_extension("html");
            if html_path.exists() {
                Ok(LinkStatus::Valid)
            } else {
                Ok(LinkStatus::Broken)
            }
        }
    }

    /// Checks an external link
    async fn check_external_link(&self, url: &str) -> Result<LinkStatus> {
        let start_time = std::time::Instant::now();
        
        match self.client.head(url).send().await {
            Ok(response) => {
                let _response_time = start_time.elapsed().as_millis() as u64;
                
                if response.status().is_success() {
                    Ok(LinkStatus::Valid)
                } else if response.status().is_redirection() {
                    if let Some(location) = response.headers().get("location") {
                        if let Ok(redirect_url) = location.to_str() {
                            return Ok(LinkStatus::Redirect(redirect_url.to_string()));
                        }
                    }
                    Ok(LinkStatus::Valid) // Treat redirects as valid
                } else {
                    Ok(LinkStatus::Broken)
                }
            }
            Err(_) => {
                // Try with GET request as fallback
                match self.client.get(url).send().await {
                    Ok(response) => {
                        if response.status().is_success() {
                            Ok(LinkStatus::Valid)
                        } else {
                            Ok(LinkStatus::Broken)
                        }
                    }
                    Err(_) => Ok(LinkStatus::Broken),
                }
            }
        }
    }

    /// Checks a fragment link (anchor)
    async fn check_fragment_link(&self, fragment: &str, source_file: &Path) -> Result<LinkStatus> {
        // Remove the # prefix
        let anchor_id = &fragment[1..];
        
        // Read the source file and check if the anchor exists
        let content = tokio::fs::read_to_string(source_file).await?;
        let document = Html::parse_document(&content);
        
        // Look for elements with matching id
        let id_selector = Selector::parse(&format!("[id='{}']", anchor_id)).unwrap();
        
        if document.select(&id_selector).next().is_some() {
            Ok(LinkStatus::Valid)
        } else {
            Ok(LinkStatus::Broken)
        }
    }

    /// Normalizes internal URLs for consistent checking
    fn normalize_internal_url(&self, url: &str) -> String {
        let mut normalized = url.to_string();
        
        // Remove query parameters and fragments for file existence checking
        if let Some(pos) = normalized.find('?') {
            normalized.truncate(pos);
        }
        if let Some(pos) = normalized.find('#') {
            normalized.truncate(pos);
        }
        
        normalized
    }

    /// Suggests fixes for broken links
    fn suggest_fixes(&self, broken_url: &str, available_links: &HashSet<String>) -> Vec<String> {
        let mut suggestions = Vec::new();
        
        // Simple similarity check
        for available_link in available_links {
            if self.calculate_similarity(broken_url, available_link) > 0.7 {
                suggestions.push(available_link.clone());
            }
        }
        
        // Limit suggestions
        suggestions.truncate(3);
        suggestions
    }

    /// Calculates simple string similarity (Jaccard similarity)
    fn calculate_similarity(&self, s1: &str, s2: &str) -> f64 {
        let chars1: HashSet<char> = s1.chars().collect();
        let chars2: HashSet<char> = s2.chars().collect();
        
        let intersection = chars1.intersection(&chars2).count();
        let union = chars1.union(&chars2).count();
        
        if union == 0 {
            0.0
        } else {
            intersection as f64 / union as f64
        }
    }

    /// Calculates statistics for link check results
    fn calculate_stats(&self, results: &[LinkResult]) -> LinkStats {
        let total_links = results.len();
        let valid_links = results.iter()
            .filter(|r| matches!(r.status, LinkStatus::Valid | LinkStatus::Redirect(_)))
            .count();
        let broken_links = results.iter()
            .filter(|r| matches!(r.status, LinkStatus::Broken))
            .count();
        let skipped_links = results.iter()
            .filter(|r| matches!(r.status, LinkStatus::Skipped))
            .count();
        let external_links = results.iter()
            .filter(|r| matches!(r.link_type, LinkType::External))
            .count();
        let internal_links = results.iter()
            .filter(|r| matches!(r.link_type, LinkType::Internal))
            .count();

        LinkStats {
            total_links,
            valid_links,
            broken_links,
            external_links,
            internal_links,
            skipped_links,
        }
    }
}

impl Default for LinkCheckResults {
    fn default() -> Self {
        Self {
            links: Vec::new(),
            stats: LinkStats {
                total_links: 0,
                valid_links: 0,
                broken_links: 0,
                external_links: 0,
                internal_links: 0,
                skipped_links: 0,
            },
            broken_links: Vec::new(),
        }
    }
}

impl TestResultTrait for LinkCheckResults {
    fn get_stats(&self) -> TestStats {
        TestStats {
            total: self.stats.total_links,
            passed: self.stats.valid_links,
            failed: self.stats.broken_links,
            skipped: self.stats.skipped_links,
        }
    }
}

impl PartialEq for LinkType {
    fn eq(&self, other: &Self) -> bool {
        std::mem::discriminant(self) == std::mem::discriminant(other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_link_classification() {
        let checker = LinkChecker {
            client: &reqwest::Client::new(),
            config: &TestConfig::default(),
        };

        assert!(matches!(checker.classify_link("https://example.com"), LinkType::External));
        assert!(matches!(checker.classify_link("./index.html"), LinkType::Internal));
        assert!(matches!(checker.classify_link("#section"), LinkType::Fragment));
        assert!(matches!(checker.classify_link("mailto:test@example.com"), LinkType::Email));
        assert!(matches!(checker.classify_link("tel:+1234567890"), LinkType::Phone));
    }

    #[test]
    fn test_url_normalization() {
        let checker = LinkChecker {
            client: &reqwest::Client::new(),
            config: &TestConfig::default(),
        };

        assert_eq!(checker.normalize_internal_url("./page.html#section"), "./page.html");
        assert_eq!(checker.normalize_internal_url("./page.html?param=value"), "./page.html");
        assert_eq!(checker.normalize_internal_url("./page.html"), "./page.html");
    }

    #[test]
    fn test_similarity_calculation() {
        let checker = LinkChecker {
            client: &reqwest::Client::new(),
            config: &TestConfig::default(),
        };

        assert!(checker.calculate_similarity("test", "test") == 1.0);
        assert!(checker.calculate_similarity("test", "best") > 0.5);
        assert!(checker.calculate_similarity("abc", "xyz") < 0.5);
    }
}