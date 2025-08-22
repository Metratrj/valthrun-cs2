//! Code example testing module

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::Path;

use crate::{TestConfig, TestResultTrait, TestStats};

pub struct CodeTester<'a> {
    config: &'a TestConfig,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeTestResults {
    pub compilation_tests: Vec<CompilationResult>,
    pub execution_tests: Vec<ExecutionResult>,
    pub stats: CodeTestStats,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeTestStats {
    pub total_examples: usize,
    pub passed_examples: usize,
    pub failed_examples: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompilationResult {
    pub example_name: String,
    pub compiled: bool,
    pub errors: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExecutionResult {
    pub example_name: String,
    pub executed: bool,
    pub output: String,
    pub errors: Vec<String>,
}

impl<'a> CodeTester<'a> {
    pub fn new(config: &'a TestConfig) -> Self {
        Self { config }
    }

    pub async fn test_all_examples(&self, docs_root: &Path) -> Result<CodeTestResults> {
        // Stub implementation
        Ok(CodeTestResults::default())
    }
}

impl Default for CodeTestResults {
    fn default() -> Self {
        Self {
            compilation_tests: Vec::new(),
            execution_tests: Vec::new(),
            stats: CodeTestStats {
                total_examples: 0,
                passed_examples: 0,
                failed_examples: 0,
            },
        }
    }
}

impl TestResultTrait for CodeTestResults {
    fn get_stats(&self) -> TestStats {
        TestStats {
            total: self.stats.total_examples,
            passed: self.stats.passed_examples,
            failed: self.stats.failed_examples,
            skipped: 0,
        }
    }
}