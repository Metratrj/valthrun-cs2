use anyhow::Result;
use clap::{Arg, Command};
use docs_generator::{DocConfig, DocumentationGenerator};
use env_logger;
use std::path::PathBuf;

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();

    let matches = Command::new("docs-generator")
        .version("0.1.0")
        .about("Comprehensive documentation generator for Valthrun-CS2")
        .arg(
            Arg::new("workspace")
                .short('w')
                .long("workspace")
                .value_name("PATH")
                .help("Path to the workspace root")
                .default_value(".")
        )
        .arg(
            Arg::new("output")
                .short('o')
                .long("output")
                .value_name("PATH")
                .help("Output directory for generated documentation")
                .default_value("docs-website")
        )
        .arg(
            Arg::new("enhance-cs2")
                .long("enhance-cs2")
                .action(clap::ArgAction::SetTrue)
                .help("Generate enhanced documentation for CS2 module")
        )
        .arg(
            Arg::new("include-private")
                .long("include-private")
                .action(clap::ArgAction::SetTrue)
                .help("Include private items in documentation")
        )
        .arg(
            Arg::new("generate-examples")
                .long("generate-examples")
                .action(clap::ArgAction::SetTrue)
                .help("Generate interactive examples")
        )
        .arg(
            Arg::new("preview")
                .long("preview")
                .action(clap::ArgAction::SetTrue)
                .help("Generate preview documentation for pull requests")
        )
        .arg(
            Arg::new("full")
                .long("full")
                .action(clap::ArgAction::SetTrue)
                .help("Generate full documentation for staging")
        )
        .arg(
            Arg::new("production")
                .long("production")
                .action(clap::ArgAction::SetTrue)
                .help("Generate production documentation")
        )
        .get_matches();

    let config = DocConfig {
        workspace_root: PathBuf::from(matches.get_one::<String>("workspace").unwrap()),
        output_dir: PathBuf::from(matches.get_one::<String>("output").unwrap()),
        enhance_cs2: matches.get_flag("enhance-cs2") || !matches.get_flag("preview"),
        include_private: matches.get_flag("include-private"),
        generate_examples: matches.get_flag("generate-examples") || !matches.get_flag("preview"),
        template_dir: None,
    };

    println!("🚀 Starting documentation generation...");
    println!("📁 Workspace: {:?}", config.workspace_root);
    println!("📝 Output: {:?}", config.output_dir);
    
    if matches.get_flag("preview") {
        println!("👀 Generating preview documentation");
    } else if matches.get_flag("full") {
        println!("🔧 Generating full staging documentation");
    } else if matches.get_flag("production") {
        println!("🚀 Generating production documentation");
    } else {
        println!("📚 Generating complete documentation");
    }

    let generator = DocumentationGenerator::new(config);
    
    match generator.generate_complete().await {
        Ok(()) => {
            println!("✅ Documentation generation completed successfully!");
            println!("🌐 Open docs-website/index.html to view the documentation");
        }
        Err(e) => {
            eprintln!("❌ Documentation generation failed: {}", e);
            std::process::exit(1);
        }
    }

    Ok(())
}