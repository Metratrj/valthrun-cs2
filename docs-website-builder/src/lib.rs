//! # Documentation Website Builder
//! 
//! A comprehensive static site generator for the Valthrun-CS2 documentation project.
//! This crate provides tools to build, optimize, and deploy documentation websites
//! with enhanced features for technical documentation.

use anyhow::{Context, Result};
use handlebars::Handlebars;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub mod builder;
pub mod config;
pub mod generator;
pub mod templates;
pub mod assets;
pub mod optimization;

use crate::config::WebsiteConfig;
use crate::generator::SiteGenerator;

/// Build result with statistics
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

/// Main website builder structure
/// 
/// The `WebsiteBuilder` is the primary interface for generating static documentation
/// websites. It handles configuration, template processing, asset optimization,
/// and final site generation.
/// 
/// # Examples
/// 
/// ```rust
/// use docs_website_builder::{WebsiteBuilder, WebsiteConfig};
/// 
/// #[tokio::main]
/// async fn main() -> anyhow::Result<()> {
///     let config = WebsiteConfig::from_file("docs.toml")?;
///     let mut builder = WebsiteBuilder::new(config);
///     
///     builder.build_website().await?;
///     println!("Documentation website built successfully!");
///     
///     Ok(())
/// }
/// ```
#[derive(Debug)]
pub struct WebsiteBuilder {
    config: WebsiteConfig,
    handlebars: Handlebars<'static>,
    site_generator: SiteGenerator,
}

impl WebsiteBuilder {
    /// Creates a new website builder with the given configuration
    /// 
    /// # Arguments
    /// 
    /// * `config` - Website configuration including paths, templates, and build options
    /// 
    /// # Returns
    /// 
    /// A new `WebsiteBuilder` instance ready for site generation
    pub fn new(config: &WebsiteConfig) -> Self {
        let mut handlebars = Handlebars::new();
        handlebars.set_strict_mode(true);
        
        let site_generator = SiteGenerator::new(config);
        
        Self {
            config: config.clone(),
            handlebars,
            site_generator,
        }
    }

    /// Builds the complete documentation website
    /// 
    /// This method orchestrates the entire website building process:
    /// 1. Loads and validates templates
    /// 2. Processes content files
    /// 3. Generates static pages
    /// 4. Optimizes assets
    /// 5. Creates deployment artifacts
    /// 
    /// # Returns
    /// 
    /// `Ok(())` if the website was built successfully, or an error if the build failed
    /// 
    /// # Errors
    /// 
    /// This function will return an error if:
    /// - Template files are missing or invalid
    /// - Content files cannot be processed
    /// - Asset optimization fails
    /// - Output directory cannot be created or written to
    pub async fn build_website(&mut self) -> Result<()> {
        println!("🚀 Starting website build process...");
        
        // Step 1: Initialize build environment
        self.initialize_build_environment()
            .context("Failed to initialize build environment")?;
        
        // Step 2: Load and validate templates
        self.load_templates()
            .context("Failed to load templates")?;
        
        // Step 3: Process content and generate pages
        self.generate_pages()
            .await
            .context("Failed to generate pages")?;
        
        // Step 4: Process and optimize assets
        self.process_assets()
            .await
            .context("Failed to process assets")?;
        
        // Step 5: Generate search index and navigation
        self.generate_site_metadata()
            .await
            .context("Failed to generate site metadata")?;
        
        // Step 6: Create deployment artifacts
        self.create_deployment_artifacts()
            .await
            .context("Failed to create deployment artifacts")?;
        
        println!("✅ Website build completed successfully!");
        println!("📍 Output directory: {}", self.config.output_dir.display());
        
        Ok(())
    }

    /// Initializes the build environment
    /// 
    /// Creates necessary directories and sets up the build workspace
    fn initialize_build_environment(&self) -> Result<()> {
        println!("🔧 Initializing build environment...");
        
        // Create output directory
        std::fs::create_dir_all(&self.config.output_dir)
            .context("Failed to create output directory")?;
        
        // Create subdirectories
        let subdirs = ["assets", "api", "guides", "examples", "search"];
        for subdir in &subdirs {
            let path = self.config.output_dir.join(subdir);
            std::fs::create_dir_all(&path)
                .with_context(|| format!("Failed to create {} directory", subdir))?;
        }
        
        println!("✅ Build environment initialized");
        Ok(())
    }

    /// Loads and registers all templates
    fn load_templates(&mut self) -> Result<()> {
        println!("📄 Loading templates...");
        
        let template_dir = &self.config.template_dir;
        if !template_dir.exists() {
            return Err(anyhow::anyhow!(
                "Template directory not found: {}", 
                template_dir.display()
            ));
        }
        
        // Register built-in templates
        self.register_builtin_templates()?;
        
        // Load custom templates from directory
        for entry in WalkDir::new(template_dir) {
            let entry = entry.context("Failed to read template directory")?;
            let path = entry.path();
            
            if path.extension().and_then(|s| s.to_str()) == Some("hbs") {
                let template_name = path
                    .strip_prefix(template_dir)?
                    .with_extension("")
                    .to_string_lossy()
                    .replace(std::path::MAIN_SEPARATOR, "/");
                
                let content = std::fs::read_to_string(path)
                    .with_context(|| format!("Failed to read template: {}", path.display()))?;
                
                self.handlebars
                    .register_template_string(&template_name, content)
                    .with_context(|| format!("Failed to register template: {}", template_name))?;
                
                println!("  📝 Loaded template: {}", template_name);
            }
        }
        
        println!("✅ Templates loaded successfully");
        Ok(())
    }

    /// Registers built-in templates
    fn register_builtin_templates(&mut self) -> Result<()> {
        // Base page template
        let base_template = include_str!("../templates/base.hbs");
        self.handlebars.register_template_string("base", base_template)?;
        
        // API documentation template
        let api_template = include_str!("../templates/api.hbs");
        self.handlebars.register_template_string("api", api_template)?;
        
        // Guide template
        let guide_template = include_str!("../templates/guide.hbs");
        self.handlebars.register_template_string("guide", guide_template)?;
        
        // Index template
        let index_template = include_str!("../templates/index.hbs");
        self.handlebars.register_template_string("index", index_template)?;
        
        Ok(())
    }

    /// Generates all website pages
    async fn generate_pages(&mut self) -> Result<()> {
        println!("📃 Generating website pages...");
        
        // Generate index page
        self.site_generator.generate_index_page(&self.handlebars).await?;
        
        // Generate API documentation pages
        self.site_generator.generate_api_pages(&self.handlebars).await?;
        
        // Generate guide pages
        self.site_generator.generate_guide_pages(&self.handlebars).await?;
        
        // Generate example pages
        self.site_generator.generate_example_pages(&self.handlebars).await?;
        
        println!("✅ Page generation completed");
        Ok(())
    }

    /// Processes and optimizes assets
    async fn process_assets(&self) -> Result<()> {
        println!("🎨 Processing assets...");
        
        // Copy and optimize CSS files
        self.process_stylesheets().await?;
        
        // Process JavaScript files
        self.process_scripts().await?;
        
        // Optimize images (if enabled)
        if self.config.optimize_images {
            self.optimize_images().await?;
        }
        
        // Copy static assets
        self.copy_static_assets().await?;
        
        println!("✅ Asset processing completed");
        Ok(())
    }

    /// Processes CSS stylesheets
    async fn process_stylesheets(&self) -> Result<()> {
        let assets_dir = self.config.output_dir.join("assets");
        
        // Copy main styles
        let source_styles = self.config.source_dir.join("docs-website/assets/styles.css");
        let dest_styles = assets_dir.join("styles.css");
        
        if source_styles.exists() {
            std::fs::copy(&source_styles, &dest_styles)
                .context("Failed to copy main stylesheet")?;
        }
        
        // Copy responsive styles
        let responsive_styles = self.config.source_dir.join("docs-website/assets/responsive.css");
        let dest_responsive = assets_dir.join("responsive.css");
        
        if responsive_styles.exists() {
            std::fs::copy(&responsive_styles, &dest_responsive)
                .context("Failed to copy responsive stylesheet")?;
        }
        
        Ok(())
    }

    /// Processes JavaScript files
    async fn process_scripts(&self) -> Result<()> {
        let assets_dir = self.config.output_dir.join("assets");
        
        // Copy JavaScript files
        let js_files = [
            "navigation.js",
            "mobile.js",
            "validator.js",
        ];
        
        for js_file in &js_files {
            let source = self.config.source_dir.join("docs-website/assets").join(js_file);
            let dest = assets_dir.join(js_file);
            
            if source.exists() {
                std::fs::copy(&source, &dest)
                    .with_context(|| format!("Failed to copy {}", js_file))?;
            }
        }
        
        Ok(())
    }

    /// Optimizes images (placeholder implementation)
    async fn optimize_images(&self) -> Result<()> {
        println!("🖼️ Optimizing images...");
        // Image optimization would be implemented here
        Ok(())
    }

    /// Copies static assets
    async fn copy_static_assets(&self) -> Result<()> {
        // Copy any additional static assets like fonts, icons, etc.
        Ok(())
    }

    /// Generates site metadata including search index and navigation data
    async fn generate_site_metadata(&self) -> Result<()> {
        println!("🔍 Generating site metadata...");
        
        // Generate search index
        self.generate_search_index().await?;
        
        // Generate navigation data
        self.generate_navigation_data().await?;
        
        println!("✅ Site metadata generated");
        Ok(())
    }

    /// Generates search index for client-side search
    async fn generate_search_index(&self) -> Result<()> {
        let search_dir = self.config.output_dir.join("search");
        
        // Copy search JavaScript
        let source_search = self.config.source_dir.join("docs-website/search/search.js");
        let dest_search = search_dir.join("search.js");
        
        if source_search.exists() {
            std::fs::copy(&source_search, &dest_search)
                .context("Failed to copy search script")?;
        }
        
        Ok(())
    }

    /// Generates navigation data
    async fn generate_navigation_data(&self) -> Result<()> {
        // Navigation data generation would be implemented here
        Ok(())
    }

    /// Creates deployment artifacts
    async fn create_deployment_artifacts(&self) -> Result<()> {
        println!("📦 Creating deployment artifacts...");
        
        // Create .htaccess for Apache servers
        self.create_htaccess_file()?;
        
        // Create robots.txt
        self.create_robots_txt()?;
        
        // Create sitemap.xml
        self.create_sitemap().await?;
        
        println!("✅ Deployment artifacts created");
        Ok(())
    }

    /// Creates .htaccess file for Apache servers
    fn create_htaccess_file(&self) -> Result<()> {
        let htaccess_content = r#"# Valthrun-CS2 Documentation .htaccess
RewriteEngine On

# Enable compression
<IfModule mod_deflate.c>
    AddOutputFilterByType DEFLATE text/plain
    AddOutputFilterByType DEFLATE text/html
    AddOutputFilterByType DEFLATE text/xml
    AddOutputFilterByType DEFLATE text/css
    AddOutputFilterByType DEFLATE application/xml
    AddOutputFilterByType DEFLATE application/xhtml+xml
    AddOutputFilterByType DEFLATE application/rss+xml
    AddOutputFilterByType DEFLATE application/javascript
    AddOutputFilterByType DEFLATE application/x-javascript
</IfModule>

# Set cache headers
<IfModule mod_expires.c>
    ExpiresActive on
    ExpiresByType text/css "access plus 1 year"
    ExpiresByType application/javascript "access plus 1 year"
    ExpiresByType image/png "access plus 1 year"
    ExpiresByType image/jpg "access plus 1 year"
    ExpiresByType image/jpeg "access plus 1 year"
    ExpiresByType image/gif "access plus 1 year"
    ExpiresByType image/svg+xml "access plus 1 year"
</IfModule>
"#;

        let htaccess_path = self.config.output_dir.join(".htaccess");
        std::fs::write(htaccess_path, htaccess_content)
            .context("Failed to create .htaccess file")?;
        
        Ok(())
    }

    /// Creates robots.txt file
    fn create_robots_txt(&self) -> Result<()> {
        let robots_content = r#"User-agent: *
Allow: /

Sitemap: /sitemap.xml
"#;

        let robots_path = self.config.output_dir.join("robots.txt");
        std::fs::write(robots_path, robots_content)
            .context("Failed to create robots.txt file")?;
        
        Ok(())
    }

    /// Creates sitemap.xml file
    async fn create_sitemap(&self) -> Result<()> {
        let sitemap_content = r#"<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
    <url>
        <loc>/</loc>
        <changefreq>weekly</changefreq>
        <priority>1.0</priority>
    </url>
    <url>
        <loc>/api/</loc>
        <changefreq>weekly</changefreq>
        <priority>0.9</priority>
    </url>
    <url>
        <loc>/guides/getting-started.html</loc>
        <changefreq>monthly</changefreq>
        <priority>0.8</priority>
    </url>
    <url>
        <loc>/examples/basic-examples.html</loc>
        <changefreq>monthly</changefreq>
        <priority>0.7</priority>
    </url>
</urlset>"#;

        let sitemap_path = self.config.output_dir.join("sitemap.xml");
        std::fs::write(sitemap_path, sitemap_content)
            .context("Failed to create sitemap.xml file")?;
        
        Ok(())
    }

    /// Gets build statistics
    pub fn get_build_stats(&self) -> BuildStats {
        BuildStats {
            pages_generated: self.count_generated_pages(),
            assets_processed: self.count_processed_assets(),
            total_size_kb: self.calculate_total_size(),
        }
    }

    fn count_generated_pages(&self) -> usize {
        // Count HTML files in output directory
        WalkDir::new(&self.config.output_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.path().extension().and_then(|s| s.to_str()) == Some("html"))
            .count()
    }

    fn count_processed_assets(&self) -> usize {
        // Count asset files
        let assets_dir = self.config.output_dir.join("assets");
        if assets_dir.exists() {
            WalkDir::new(assets_dir)
                .into_iter()
                .filter_map(|e| e.ok())
                .filter(|e| e.file_type().is_file())
                .count()
        } else {
            0
        }
    }

    fn calculate_total_size(&self) -> u64 {
        // Calculate total size of generated files
        WalkDir::new(&self.config.output_dir)
            .into_iter()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_type().is_file())
            .filter_map(|e| e.metadata().ok())
            .map(|m| m.len())
            .sum()
    }

    /// Builds the website and returns build statistics
    /// 
    /// This is the main method called by the CLI to build the documentation website.
    pub async fn build(&self) -> Result<BuildResult> {
        println!("🚀 Building documentation website...");
        
        // Use the existing build_website method but make it work with &self
        let mut builder = Self::new(&self.config);
        builder.build_website().await?;
        
        // Calculate statistics
        let stats = builder.get_build_stats();
        
        Ok(BuildResult {
            pages_generated: stats.pages_generated,
            assets_processed: stats.assets_processed,
            total_size_mb: stats.total_size_mb(),
            compression_saved_mb: 0.0, // Would be calculated during optimization
        })
    }

    /// Watches for file changes and rebuilds automatically
    pub async fn watch(&self) -> Result<()> {
        println!("👀 Starting watch mode for documentation...");
        println!("💡 File watching not yet implemented - performing single build");
        
        // For now, just perform a single build
        // In a full implementation, this would use a file watcher like notify
        self.build().await?;
        
        println!("✅ Build completed. File watching would continue here...");
        Ok(())
    }

    /// Starts a development server to serve the built documentation
    pub async fn serve(&self, port: u16) -> Result<()> {
        println!("🌐 Starting development server on port {}...", port);
        println!("📍 Server URL: http://localhost:{}", port);
        println!("💡 Development server not yet implemented");
        
        // For now, just simulate serving
        // In a full implementation, this would start an actual HTTP server
        println!("📁 Serving content from: {}", self.config.output_dir.display());
        println!("💡 Press Ctrl+C to stop (simulated)");
        
        // Simulate server running
        tokio::time::sleep(tokio::time::Duration::from_secs(1)).await;
        println!("✅ Development server simulation complete");
        
        Ok(())
    }
}

/// Build statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BuildStats {
    pub pages_generated: usize,
    pub assets_processed: usize,
    pub total_size_kb: u64,
}

impl BuildStats {
    /// Returns the total size in KB
    pub fn total_size_kb(&self) -> f64 {
        self.total_size_kb as f64 / 1024.0
    }
    
    /// Returns the total size in MB
    pub fn total_size_mb(&self) -> f64 {
        self.total_size_kb() / 1024.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[tokio::test]
    async fn test_website_builder_creation() {
        let temp_dir = TempDir::new().unwrap();
        let config = WebsiteConfig {
            source_dir: temp_dir.path().to_path_buf(),
            output_dir: temp_dir.path().join("output"),
            template_dir: temp_dir.path().join("templates"),
            optimize_images: false,
            minify_css: false,
            minify_js: false,
        };

        let builder = WebsiteBuilder::new(config);
        assert_eq!(builder.config.optimize_images, false);
    }
}