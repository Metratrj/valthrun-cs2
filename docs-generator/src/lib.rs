use anyhow::Result;
use std::path::PathBuf;
use serde::{Deserialize, Serialize};

pub mod analyzer;
pub mod extractor;
pub mod generator;
pub mod template;
pub mod website;
pub mod cs2_enhancer;

/// Configuration for documentation generation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DocConfig {
    /// Root directory of the workspace
    pub workspace_root: PathBuf,
    /// Output directory for generated documentation
    pub output_dir: PathBuf,
    /// Whether to generate enhanced documentation for CS2 module
    pub enhance_cs2: bool,
    /// Whether to include private items in documentation
    pub include_private: bool,
    /// Whether to generate interactive examples
    pub generate_examples: bool,
    /// Template directory for custom templates
    pub template_dir: Option<PathBuf>,
}

impl Default for DocConfig {
    fn default() -> Self {
        Self {
            workspace_root: PathBuf::from("."),
            output_dir: PathBuf::from("docs-website"),
            enhance_cs2: true,
            include_private: false,
            generate_examples: true,
            template_dir: None,
        }
    }
}

/// Main documentation generator
pub struct DocumentationGenerator {
    config: DocConfig,
}

impl DocumentationGenerator {
    /// Create a new documentation generator with the given configuration
    pub fn new(config: DocConfig) -> Self {
        Self { config }
    }

    /// Analyze the entire workspace and extract documentation information
    pub async fn analyze_workspace(&self) -> Result<analyzer::WorkspaceAnalysis> {
        log::info!("Analyzing workspace at {:?}", self.config.workspace_root);
        analyzer::WorkspaceAnalyzer::new(&self.config).analyze().await
    }

    /// Generate API documentation for all crates
    pub async fn generate_api_docs(&self, analysis: &analyzer::WorkspaceAnalysis) -> Result<()> {
        log::info!("Generating API documentation");
        generator::ApiDocGenerator::new(&self.config).generate(analysis).await
    }

    /// Generate enhanced CS2 module documentation
    pub async fn generate_cs2_enhanced_docs(&self, analysis: &analyzer::WorkspaceAnalysis) -> Result<()> {
        if !self.config.enhance_cs2 {
            return Ok(());
        }
        
        log::info!("Generating enhanced CS2 documentation");
        let _enhancement = cs2_enhancer::CS2DocEnhancer::new(&self.config).enhance(analysis).await?;
        // TODO: Use the enhancement data to generate enhanced documentation
        Ok(())
    }

    /// Build the complete documentation website
    pub async fn build_website(&self, analysis: &analyzer::WorkspaceAnalysis) -> Result<()> {
        log::info!("Building documentation website");
        website::WebsiteBuilder::new(&self.config).build(analysis).await
    }

    /// Generate complete documentation (all steps)
    pub async fn generate_complete(&self) -> Result<()> {
        let analysis = self.analyze_workspace().await?;
        self.generate_api_docs(&analysis).await?;
        self.generate_cs2_enhanced_docs(&analysis).await?;
        self.build_website(&analysis).await?;
        
        log::info!("Documentation generation completed successfully");
        log::info!("Output available at: {:?}", self.config.output_dir);
        
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_documentation_generator_creation() {
        let config = DocConfig::default();
        let generator = DocumentationGenerator::new(config);
        assert_eq!(generator.config.workspace_root, PathBuf::from("."));
    }

    #[tokio::test]
    async fn test_config_serialization() {
        let config = DocConfig::default();
        let json = serde_json::to_string(&config).unwrap();
        let deserialized: DocConfig = serde_json::from_str(&json).unwrap();
        assert_eq!(config.workspace_root, deserialized.workspace_root);
    }
}