//! Content validation module for checking HTML structure and metadata

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{TestConfig, TestResultTrait, TestStats};

pub struct ContentValidator<'a> {
    config: &'a TestConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentValidationResults {
    pub html_validation: Vec<HtmlValidationResult>,
    pub metadata_validation: Vec<MetadataValidationResult>,
    pub stats: ContentStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentStats {
    pub total_pages: usize,
    pub valid_pages: usize,
    pub invalid_pages: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HtmlValidationResult {
    pub file_path: std::path::PathBuf,
    pub is_valid: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MetadataValidationResult {
    pub file_path: std::path::PathBuf,
    pub has_title: bool,
    pub has_description: bool,
    pub has_viewport: bool,
}

impl<'a> ContentValidator<'a> {
    pub fn new(config: &'a TestConfig) -> Self {
        Self { config }
    }

    pub async fn validate_all_content(&self, docs_root: &Path) -> Result<ContentValidationResults> {
        // Stub implementation
        Ok(ContentValidationResults::default())
    }
}

impl Default for ContentValidationResults {
    fn default() -> Self {
        Self {
            html_validation: Vec::new(),
            metadata_validation: Vec::new(),
            stats: ContentStats {
                total_pages: 0,
                valid_pages: 0,
                invalid_pages: 0,
            },
        }
    }
}

impl TestResultTrait for ContentValidationResults {
    fn get_stats(&self) -> TestStats {
        TestStats {
            total: self.stats.total_pages,
            passed: self.stats.valid_pages,
            failed: self.stats.invalid_pages,
            skipped: 0,
        }
    }
}