//! Documentation Testing CLI
//! 
//! Command-line interface for running comprehensive documentation tests.

use anyhow::{Context, Result};
use clap::{Arg, ArgAction, Command};
use docs_testing::{DocsTester, TestConfig};
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let matches = Command::new("docs-test")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Comprehensive testing suite for Valthrun-CS2 documentation")
        .arg(
            Arg::new("docs-dir")
                .short('d')
                .long("docs-dir")
                .value_name("DIR")
                .help("Documentation directory to test")
                .default_value("docs-website")
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("FILE")
                .help("Output file for test results (JSON)")
        )
        .arg(
            Arg::new("report")
                .short('r')
                .long("report")
                .value_name("FILE")
                .help("Generate HTML report")
        )
        .arg(
            Arg::new("external-links")
                .long("external-links")
                .help("Check external links (may be slow)")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("skip-accessibility")
                .long("skip-accessibility")
                .help("Skip accessibility tests")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("skip-performance")
                .long("skip-performance")
                .help("Skip performance tests")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("skip-code")
                .long("skip-code")
                .help("Skip code example validation")
                .action(ArgAction::SetTrue)
        )
        .arg(
            Arg::new("timeout")
                .long("timeout")
                .value_name("SECONDS")
                .help("HTTP request timeout")
                .default_value("30")
        )
        .arg(
            Arg::new("concurrent")
                .short('c')
                .long("concurrent")
                .value_name("NUM")
                .help("Maximum concurrent requests")
                .default_value("10")
        )
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .help("Verbose output")
                .action(ArgAction::SetTrue)
        )
        .get_matches();

    // Build configuration from command line arguments
    let mut config = TestConfig::default();
    
    config.docs_root = PathBuf::from(matches.get_one::<String>("docs-dir").unwrap());
    config.check_external_links = matches.get_flag("external-links");
    config.test_accessibility = !matches.get_flag("skip-accessibility");
    config.test_performance = !matches.get_flag("skip-performance");
    config.validate_code_examples = !matches.get_flag("skip-code");
    
    config.request_timeout = matches.get_one::<String>("timeout").unwrap()
        .parse::<u64>()
        .context("Invalid timeout value")?;
        
    config.max_concurrent_requests = matches.get_one::<String>("concurrent").unwrap()
        .parse::<usize>()
        .context("Invalid concurrent requests value")?;

    // Verify documentation directory exists
    if !config.docs_root.exists() {
        eprintln!("❌ Documentation directory not found: {}", config.docs_root.display());
        eprintln!("💡 Make sure to build the documentation first or specify the correct path with --docs-dir");
        std::process::exit(1);
    }

    println!("🧪 Starting documentation testing suite...");
    println!("📁 Testing directory: {}", config.docs_root.display());
    
    if config.check_external_links {
        println!("🌐 External link checking enabled (this may take longer)");
    }

    // Create tester and run tests
    let tester = DocsTester::new(config);
    
    let start_time = std::time::Instant::now();
    let results = match tester.run_all_tests().await {
        Ok(results) => results,
        Err(e) => {
            eprintln!("❌ Testing failed: {}", e);
            std::process::exit(1);
        }
    };
    
    let duration = start_time.elapsed();
    
    // Print summary
    println!("\n🎯 FINAL RESULTS");
    println!("================");
    println!("Total Tests: {}", results.summary.total_tests);
    println!("Passed: {} ({:.1}%)", 
        results.summary.passed_tests,
        results.summary.coverage_percentage);
    println!("Failed: {}", results.summary.failed_tests);
    println!("Duration: {:?}", duration);

    // Save JSON results if requested
    if let Some(output_file) = matches.get_one::<String>("output") {
        let output_path = PathBuf::from(output_file);
        results.save_to_file(&output_path)
            .with_context(|| format!("Failed to save results to {}", output_path.display()))?;
        println!("💾 Results saved to: {}", output_path.display());
    }

    // Generate HTML report if requested
    if let Some(report_file) = matches.get_one::<String>("report") {
        let report_path = PathBuf::from(report_file);
        tester.generate_html_report(&results, &report_path)
            .with_context(|| format!("Failed to generate report to {}", report_path.display()))?;
        println!("📝 HTML report generated: {}", report_path.display());
    }

    // Exit with appropriate code
    if results.all_passed() {
        println!("\n✅ All tests passed! Documentation is ready for deployment.");
        std::process::exit(0);
    } else {
        println!("\n❌ Some tests failed. Please review the results and fix the issues.");
        std::process::exit(1);
    }
}