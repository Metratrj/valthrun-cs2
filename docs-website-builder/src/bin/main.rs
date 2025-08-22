//! Documentation Website Builder CLI
//! 
//! Command-line interface for building the Valthrun-CS2 documentation website
//! with optimizations and asset processing.

use anyhow::{Context, Result};
use clap::{Arg, Command};
use docs_website_builder::{WebsiteBuilder, WebsiteConfig};
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    let matches = Command::new("docs-website-builder")
        .version(env!("CARGO_PKG_VERSION"))
        .about("Build comprehensive documentation website for Valthrun-CS2")
        .author("Valthrun Contributors")
        .arg(
            Arg::new("config")
                .short('c')
                .long("config")
                .value_name("FILE")
                .help("Configuration file path")
                .default_value("docs-website-builder/config.toml")
        )
        .arg(
            Arg::new("source-dir")
                .short('s')
                .long("source-dir")
                .value_name("DIR")
                .help("Source directory containing documentation")
                .default_value(".")
        )
        .arg(
            Arg::new("output-dir")
                .short('o')
                .long("output-dir")
                .value_name("DIR")
                .help("Output directory for built website")
                .default_value("docs-dist")
        )
        .arg(
            Arg::new("optimize")
                .long("optimize")
                .help("Enable all optimizations (minify, compress, etc.)")
                .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("clean")
                .long("clean")
                .help("Clean output directory before building")
                .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("watch")
                .short('w')
                .long("watch")
                .help("Watch for changes and rebuild automatically")
                .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("serve")
                .long("serve")
                .help("Start local development server after building")
                .action(clap::ArgAction::SetTrue)
        )
        .arg(
            Arg::new("port")
                .short('p')
                .long("port")
                .value_name("PORT")
                .help("Port for development server")
                .default_value("8000")
        )
        .arg(
            Arg::new("verbose")
                .short('v')
                .long("verbose")
                .help("Enable verbose output")
                .action(clap::ArgAction::SetTrue)
        )
        .get_matches();

    // Initialize logging
    if matches.get_flag("verbose") {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("debug")).init();
    } else {
        env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info")).init();
    }

    println!("🚀 Valthrun-CS2 Documentation Website Builder");
    println!("============================================");

    // Load configuration
    let config_path = matches.get_one::<String>("config").unwrap();
    let mut config = if PathBuf::from(config_path).exists() {
        println!("📄 Loading configuration from: {}", config_path);
        WebsiteConfig::from_file(config_path)
            .context("Failed to load configuration file")?
    } else {
        println!("⚙️ Using default configuration");
        WebsiteConfig::default()
    };

    // Override config with CLI arguments
    if let Some(source_dir) = matches.get_one::<String>("source-dir") {
        config.source_dir = PathBuf::from(source_dir);
    }
    
    if let Some(output_dir) = matches.get_one::<String>("output-dir") {
        config.output_dir = PathBuf::from(output_dir);
    }

    if matches.get_flag("optimize") {
        config.optimization.optimize_images = true;
        config.optimization.minify_css = true;
        config.optimization.minify_js = true;
        config.optimization.minify_html = true;
        config.optimization.gzip_compression = true;
    }

    // Validate configuration
    config.validate()
        .context("Configuration validation failed")?;

    println!("📂 Source directory: {}", config.source_dir.display());
    println!("📁 Output directory: {}", config.output_dir.display());

    // Clean output directory if requested
    if matches.get_flag("clean") && config.output_dir.exists() {
        println!("🧹 Cleaning output directory...");
        std::fs::remove_dir_all(&config.output_dir)
            .context("Failed to clean output directory")?;
    }

    // Create website builder
    let builder = WebsiteBuilder::new(&config);

    if matches.get_flag("watch") {
        // Watch mode
        println!("👀 Starting watch mode...");
        builder.watch().await
            .context("Watch mode failed")?;
    } else {
        // Single build
        println!("🔨 Building documentation website...");
        let start_time = std::time::Instant::now();
        
        let build_result = builder.build().await
            .context("Failed to build documentation website")?;
        
        let elapsed = start_time.elapsed();
        
        // Print build summary
        println!("\n✅ Build completed successfully!");
        println!("⏱️  Build time: {:.2}s", elapsed.as_secs_f64());
        println!("📊 Build statistics:");
        println!("   → Pages generated: {}", build_result.pages_generated);
        println!("   → Assets processed: {}", build_result.assets_processed);
        println!("   → Total size: {:.1} MB", build_result.total_size_mb);
        
        if config.optimization.minify_css || config.optimization.minify_js {
            println!("   → Compression saved: {:.1} MB", build_result.compression_saved_mb);
        }

        // Start development server if requested
        if matches.get_flag("serve") {
            let port: u16 = matches.get_one::<String>("port").unwrap()
                .parse()
                .context("Invalid port number")?;
            
            println!("\n🌐 Starting development server...");
            println!("📍 Server URL: http://localhost:{}", port);
            println!("💡 Press Ctrl+C to stop");
            
            builder.serve(port).await
                .context("Development server failed")?;
        }
    }

    Ok(())
}

// Build result statistics
#[derive(Debug, Clone)]
pub struct BuildResult {
    pub pages_generated: usize,
    pub assets_processed: usize,
    pub total_size_mb: f64,
    pub compression_saved_mb: f64,
}

impl Default for BuildResult {
    fn default() -> Self {
        Self {
            pages_generated: 0,
            assets_processed: 0,
            total_size_mb: 0.0,
            compression_saved_mb: 0.0,
        }
    }
}