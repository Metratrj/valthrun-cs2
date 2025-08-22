//! # Documentation Testing and Validation
//! 
//! Comprehensive testing suite for validating documentation quality, links,
//! code examples, and overall website functionality.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub mod link_checker;
pub mod content_validator;
pub mod code_tester;
pub mod accessibility_checker;
pub mod performance_tester;
pub mod integration_tests;

/// Main documentation testing suite
/// 
/// The `DocsTester` orchestrates all validation and testing activities
/// for the documentation website, providing comprehensive quality assurance.
/// 
/// # Examples
/// 
/// ```rust
/// use docs_testing::{DocsTester, TestConfig};
/// 
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     let config = TestConfig::default();
///     let tester = DocsTester::new(config);
///     
///     let results = tester.run_all_tests().await?;
///     
///     if results.all_passed() {
///         println!("✅ All documentation tests passed!");
///     } else {
///         println!("❌ Some tests failed. See report for details.");
///     }
///     
///     Ok(())
/// }
/// ```
#[derive(Debug)]
pub struct DocsTester {
    config: TestConfig,
    client: reqwest::Client,
}

/// Configuration for documentation testing
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestConfig {
    /// Root directory of the documentation website
    pub docs_root: PathBuf,
    
    /// Base URL for testing (optional, for absolute link checking)
    pub base_url: Option<String>,
    
    /// Whether to check external links
    pub check_external_links: bool,
    
    /// Timeout for HTTP requests (seconds)
    pub request_timeout: u64,
    
    /// Maximum concurrent requests
    pub max_concurrent_requests: usize,
    
    /// List of URL patterns to ignore
    pub ignore_patterns: Vec<String>,
    
    /// Enable accessibility testing
    pub test_accessibility: bool,
    
    /// Enable performance testing
    pub test_performance: bool,
    
    /// Enable code example validation
    pub validate_code_examples: bool,
}

/// Test results for the entire documentation suite
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestResults {
    /// Link checking results
    pub link_check: link_checker::LinkCheckResults,
    
    /// Content validation results
    pub content_validation: content_validator::ContentValidationResults,
    
    /// Code testing results
    pub code_testing: code_tester::CodeTestResults,
    
    /// Accessibility testing results
    pub accessibility: accessibility_checker::AccessibilityResults,
    
    /// Performance testing results
    pub performance: performance_tester::PerformanceResults,
    
    /// Integration testing results
    pub integration: integration_tests::IntegrationResults,
    
    /// Overall test summary
    pub summary: TestSummary,
}

/// Summary of all test results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestSummary {
    /// Total number of tests run
    pub total_tests: usize,
    
    /// Number of tests that passed
    pub passed_tests: usize,
    
    /// Number of tests that failed
    pub failed_tests: usize,
    
    /// Number of tests that were skipped
    pub skipped_tests: usize,
    
    /// Overall test duration
    pub duration_ms: u64,
    
    /// Test coverage percentage
    pub coverage_percentage: f64,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            docs_root: PathBuf::from("docs-website"),
            base_url: None,
            check_external_links: false, // Disabled by default to avoid rate limiting
            request_timeout: 30,
            max_concurrent_requests: 10,
            ignore_patterns: vec![
                "localhost".to_string(),
                "127.0.0.1".to_string(),
                "example.com".to_string(),
                "#.*".to_string(), // Ignore fragment-only links for now
            ],
            test_accessibility: true,
            test_performance: true,
            validate_code_examples: true,
        }
    }
}

impl DocsTester {
    /// Creates a new documentation tester with the given configuration
    pub fn new(config: TestConfig) -> Self {
        let client = reqwest::Client::builder()
            .timeout(std::time::Duration::from_secs(config.request_timeout))
            .build()
            .expect("Failed to create HTTP client");

        Self { config, client }
    }

    /// Runs all documentation tests and returns comprehensive results
    /// 
    /// This method executes the complete test suite including:
    /// - Link validation (internal and optionally external)
    /// - Content validation (HTML structure, metadata)
    /// - Code example testing (compilation and execution)
    /// - Accessibility compliance checking
    /// - Performance analysis
    /// - Integration testing
    /// 
    /// # Returns
    /// 
    /// `TestResults` containing all test outcomes and metrics
    pub async fn run_all_tests(&self) -> Result<TestResults> {
        let start_time = std::time::Instant::now();
        
        println!("🧪 Starting comprehensive documentation testing...");
        println!("📁 Testing directory: {}", self.config.docs_root.display());

        // Verify docs directory exists
        if !self.config.docs_root.exists() {
            return Err(anyhow::anyhow!(
                "Documentation directory not found: {}", 
                self.config.docs_root.display()
            ));
        }

        // Run all test categories
        let link_check = self.run_link_tests().await
            .context("Link checking failed")?;

        let content_validation = self.run_content_validation().await
            .context("Content validation failed")?;

        let code_testing = if self.config.validate_code_examples {
            self.run_code_tests().await
                .context("Code testing failed")?
        } else {
            code_tester::CodeTestResults::default()
        };

        let accessibility = if self.config.test_accessibility {
            self.run_accessibility_tests().await
                .context("Accessibility testing failed")?
        } else {
            accessibility_checker::AccessibilityResults::default()
        };

        let performance = if self.config.test_performance {
            self.run_performance_tests().await
                .context("Performance testing failed")?
        } else {
            performance_tester::PerformanceResults::default()
        };

        let integration = self.run_integration_tests().await
            .context("Integration testing failed")?;

        // Calculate summary
        let duration_ms = start_time.elapsed().as_millis() as u64;
        let summary = self.calculate_summary(&[
            &link_check, &content_validation, &code_testing, 
            &accessibility, &performance, &integration
        ], duration_ms);

        let results = TestResults {
            link_check,
            content_validation,
            code_testing,
            accessibility,
            performance,
            integration,
            summary,
        };

        // Print summary
        self.print_test_summary(&results);

        Ok(results)
    }

    /// Runs link validation tests
    async fn run_link_tests(&self) -> Result<link_checker::LinkCheckResults> {
        println!("🔗 Running link validation tests...");
        
        let link_checker = link_checker::LinkChecker::new(
            &self.client,
            &self.config
        );
        
        link_checker.check_all_links(&self.config.docs_root).await
    }

    /// Runs content validation tests
    async fn run_content_validation(&self) -> Result<content_validator::ContentValidationResults> {
        println!("📄 Running content validation tests...");
        
        let content_validator = content_validator::ContentValidator::new(&self.config);
        content_validator.validate_all_content(&self.config.docs_root).await
    }

    /// Runs code example tests
    async fn run_code_tests(&self) -> Result<code_tester::CodeTestResults> {
        println!("💻 Running code example tests...");
        
        let code_tester = code_tester::CodeTester::new(&self.config);
        code_tester.test_all_examples(&self.config.docs_root).await
    }

    /// Runs accessibility tests
    async fn run_accessibility_tests(&self) -> Result<accessibility_checker::AccessibilityResults> {
        println!("♿ Running accessibility tests...");
        
        let accessibility_checker = accessibility_checker::AccessibilityChecker::new(&self.config);
        accessibility_checker.check_all_pages(&self.config.docs_root).await
    }

    /// Runs performance tests
    async fn run_performance_tests(&self) -> Result<performance_tester::PerformanceResults> {
        println!("⚡ Running performance tests...");
        
        let performance_tester = performance_tester::PerformanceTester::new(&self.config);
        performance_tester.test_all_pages(&self.config.docs_root).await
    }

    /// Runs integration tests
    async fn run_integration_tests(&self) -> Result<integration_tests::IntegrationResults> {
        println!("🔄 Running integration tests...");
        
        let integration_tester = integration_tests::IntegrationTester::new(&self.config);
        integration_tester.run_all_tests(&self.config.docs_root).await
    }

    /// Calculates overall test summary
    fn calculate_summary(
        &self,
        results: &[&dyn TestResultTrait],
        duration_ms: u64,
    ) -> TestSummary {
        let mut total_tests = 0;
        let mut passed_tests = 0;
        let mut failed_tests = 0;
        let mut skipped_tests = 0;

        for result in results {
            let stats = result.get_stats();
            total_tests += stats.total;
            passed_tests += stats.passed;
            failed_tests += stats.failed;
            skipped_tests += stats.skipped;
        }

        let coverage_percentage = if total_tests > 0 {
            (passed_tests as f64 / total_tests as f64) * 100.0
        } else {
            0.0
        };

        TestSummary {
            total_tests,
            passed_tests,
            failed_tests,
            skipped_tests,
            duration_ms,
            coverage_percentage,
        }
    }

    /// Prints a summary of test results
    fn print_test_summary(&self, results: &TestResults) {
        println!("\n📊 DOCUMENTATION TEST REPORT");
        println!("==============================");
        
        println!("🔗 Link Tests: {}/{} passed", 
            results.link_check.get_stats().passed, 
            results.link_check.get_stats().total);
        
        println!("📄 Content Tests: {}/{} passed", 
            results.content_validation.get_stats().passed, 
            results.content_validation.get_stats().total);
        
        println!("💻 Code Tests: {}/{} passed", 
            results.code_testing.get_stats().passed, 
            results.code_testing.get_stats().total);
        
        println!("♿ Accessibility Tests: {}/{} passed", 
            results.accessibility.get_stats().passed, 
            results.accessibility.get_stats().total);
        
        println!("⚡ Performance Tests: {}/{} passed", 
            results.performance.get_stats().passed, 
            results.performance.get_stats().total);
        
        println!("🔄 Integration Tests: {}/{} passed", 
            results.integration.get_stats().passed, 
            results.integration.get_stats().total);

        println!("\n📈 OVERALL SUMMARY");
        println!("Total Tests: {}", results.summary.total_tests);
        println!("Passed: {} ({}%)", 
            results.summary.passed_tests,
            results.summary.coverage_percentage as u32);
        println!("Failed: {}", results.summary.failed_tests);
        println!("Duration: {}ms", results.summary.duration_ms);

        if results.all_passed() {
            println!("\n✅ All tests passed! Documentation is ready for deployment.");
        } else {
            println!("\n❌ Some tests failed. Please review the detailed results.");
        }
    }

    /// Generates a detailed HTML report
    pub fn generate_html_report(&self, results: &TestResults, output_path: &Path) -> Result<()> {
        let report_html = self.create_html_report(results)?;
        
        std::fs::write(output_path, report_html)
            .with_context(|| format!("Failed to write report to {}", output_path.display()))?;
        
        println!("📝 Detailed test report saved to: {}", output_path.display());
        Ok(())
    }

    /// Creates HTML report content
    fn create_html_report(&self, results: &TestResults) -> Result<String> {
        let report = format!(r#"
<!DOCTYPE html>
<html>
<head>
    <title>Documentation Test Report</title>
    <style>
        body {{ font-family: Arial, sans-serif; margin: 20px; }}
        .header {{ background: #f0f0f0; padding: 20px; border-radius: 5px; }}
        .summary {{ display: flex; gap: 20px; margin: 20px 0; }}
        .stat-card {{ background: #e8f4fd; padding: 15px; border-radius: 5px; flex: 1; }}
        .passed {{ background: #d4edda; }}
        .failed {{ background: #f8d7da; }}
        .test-section {{ margin: 20px 0; }}
        .test-details {{ background: #f8f9fa; padding: 15px; border-left: 4px solid #007bff; }}
    </style>
</head>
<body>
    <div class="header">
        <h1>📊 Documentation Test Report</h1>
        <p>Generated on: {}</p>
        <p>Test Duration: {}ms</p>
    </div>
    
    <div class="summary">
        <div class="stat-card passed">
            <h3>✅ Passed</h3>
            <p>{} tests</p>
        </div>
        <div class="stat-card failed">
            <h3>❌ Failed</h3>
            <p>{} tests</p>
        </div>
        <div class="stat-card">
            <h3>📊 Coverage</h3>
            <p>{:.1}%</p>
        </div>
    </div>
    
    <div class="test-section">
        <h2>🔗 Link Testing Results</h2>
        <div class="test-details">
            <p>Total Links Checked: {}</p>
            <p>Valid Links: {}</p>
            <p>Broken Links: {}</p>
        </div>
    </div>
    
    <div class="test-section">
        <h2>📄 Content Validation Results</h2>
        <div class="test-details">
            <p>Pages Validated: {}</p>
            <p>HTML Validation: {} passed</p>
            <p>Metadata Validation: {} passed</p>
        </div>
    </div>
    
    <div class="test-section">
        <h2>💻 Code Example Testing Results</h2>
        <div class="test-details">
            <p>Examples Tested: {}</p>
            <p>Compilation Tests: {} passed</p>
            <p>Execution Tests: {} passed</p>
        </div>
    </div>
    
</body>
</html>
        "#,
            chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC"),
            results.summary.duration_ms,
            results.summary.passed_tests,
            results.summary.failed_tests,
            results.summary.coverage_percentage,
            results.link_check.get_stats().total,
            results.link_check.get_stats().passed,
            results.link_check.get_stats().failed,
            results.content_validation.get_stats().total,
            results.content_validation.get_stats().passed,
            results.content_validation.get_stats().total - results.content_validation.get_stats().passed,
            results.code_testing.get_stats().total,
            results.code_testing.get_stats().passed,
            results.code_testing.get_stats().total - results.code_testing.get_stats().passed,
        );

        Ok(report)
    }
}

/// Trait for test result types to provide common statistics
pub trait TestResultTrait {
    fn get_stats(&self) -> TestStats;
}

/// Common test statistics
#[derive(Debug, Clone)]
pub struct TestStats {
    pub total: usize,
    pub passed: usize,
    pub failed: usize,
    pub skipped: usize,
}

impl TestResults {
    /// Returns true if all tests passed
    pub fn all_passed(&self) -> bool {
        self.summary.failed_tests == 0
    }

    /// Returns the overall success rate as a percentage
    pub fn success_rate(&self) -> f64 {
        self.summary.coverage_percentage
    }

    /// Saves results to a JSON file
    pub fn save_to_file(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(self)
            .context("Failed to serialize test results")?;
        
        std::fs::write(path, json)
            .with_context(|| format!("Failed to write results to {}", path.display()))?;
        
        Ok(())
    }

    /// Loads results from a JSON file
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read results from {}", path.display()))?;
        
        let results: Self = serde_json::from_str(&content)
            .context("Failed to parse test results")?;
        
        Ok(results)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_config_default() {
        let config = TestConfig::default();
        assert_eq!(config.docs_root, PathBuf::from("docs-website"));
        assert!(!config.check_external_links);
        assert!(config.test_accessibility);
    }

    #[tokio::test]
    async fn test_docs_tester_creation() {
        let config = TestConfig::default();
        let tester = DocsTester::new(config);
        assert_eq!(tester.config.request_timeout, 30);
    }

    #[test]
    fn test_test_results_serialization() {
        let results = TestResults {
            link_check: link_checker::LinkCheckResults::default(),
            content_validation: content_validator::ContentValidationResults::default(),
            code_testing: code_tester::CodeTestResults::default(),
            accessibility: accessibility_checker::AccessibilityResults::default(),
            performance: performance_tester::PerformanceResults::default(),
            integration: integration_tests::IntegrationResults::default(),
            summary: TestSummary {
                total_tests: 10,
                passed_tests: 8,
                failed_tests: 2,
                skipped_tests: 0,
                duration_ms: 5000,
                coverage_percentage: 80.0,
            },
        };

        let json = serde_json::to_string(&results).unwrap();
        let deserialized: TestResults = serde_json::from_str(&json).unwrap();
        
        assert_eq!(results.summary.total_tests, deserialized.summary.total_tests);
        assert_eq!(results.summary.coverage_percentage, deserialized.summary.coverage_percentage);
    }
}