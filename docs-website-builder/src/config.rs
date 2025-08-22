//! Configuration module for the documentation website builder
//! 
//! This module defines the configuration structures and loading mechanisms
//! for the website builder, including build options, paths, and optimization settings.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Main website configuration
/// 
/// Contains all configuration options for building the documentation website,
/// including source and output paths, template settings, and optimization options.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebsiteConfig {
    /// Source directory containing the documentation content
    pub source_dir: PathBuf,
    
    /// Output directory where the built website will be placed
    pub output_dir: PathBuf,
    
    /// Directory containing Handlebars templates
    pub template_dir: PathBuf,
    
    /// Whether to optimize images during build
    pub optimize_images: bool,
    
    /// Whether to minify CSS files
    pub minify_css: bool,
    
    /// Whether to minify JavaScript files
    pub minify_js: bool,
    
    /// Site metadata configuration
    pub site: SiteConfig,
    
    /// Build optimization settings
    pub optimization: OptimizationConfig,
    
    /// Deployment configuration
    pub deployment: DeploymentConfig,
}

/// Site metadata configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SiteConfig {
    /// Site title
    pub title: String,
    
    /// Site description
    pub description: String,
    
    /// Base URL for the site
    pub base_url: String,
    
    /// Author information
    pub author: String,
    
    /// Site version
    pub version: String,
    
    /// Language code (e.g., "en", "en-US")
    pub language: String,
    
    /// Theme configuration
    pub theme: ThemeConfig,
}

/// Theme configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ThemeConfig {
    /// Primary color hex code
    pub primary_color: String,
    
    /// Secondary color hex code
    pub secondary_color: String,
    
    /// Accent color hex code
    pub accent_color: String,
    
    /// Font family for headers
    pub header_font: String,
    
    /// Font family for body text
    pub body_font: String,
}

/// Build optimization configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptimizationConfig {
    /// Enable image optimization
    pub optimize_images: bool,
    
    /// Enable CSS minification
    pub minify_css: bool,
    
    /// Enable JavaScript minification
    pub minify_js: bool,
    
    /// Enable HTML minification
    pub minify_html: bool,
    
    /// Generate source maps for CSS/JS
    pub generate_source_maps: bool,
    
    /// Compress assets with gzip
    pub gzip_compression: bool,
    
    /// Enable tree shaking for JavaScript
    pub tree_shaking: bool,
}

/// Deployment configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeploymentConfig {
    /// Deployment target (e.g., "github-pages", "netlify", "s3")
    pub target: String,
    
    /// Base path for deployment (useful for subdirectory deployments)
    pub base_path: String,
    
    /// Custom domain name
    pub custom_domain: Option<String>,
    
    /// Enable HTTPS redirect
    pub https_redirect: bool,
    
    /// Cache control headers
    pub cache_control: CacheControlConfig,
}

/// Cache control configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CacheControlConfig {
    /// Cache duration for HTML files (in seconds)
    pub html_cache_duration: u32,
    
    /// Cache duration for CSS files (in seconds)
    pub css_cache_duration: u32,
    
    /// Cache duration for JavaScript files (in seconds)
    pub js_cache_duration: u32,
    
    /// Cache duration for image files (in seconds)
    pub image_cache_duration: u32,
}

impl Default for WebsiteConfig {
    fn default() -> Self {
        Self {
            source_dir: PathBuf::from("."),
            output_dir: PathBuf::from("dist"),
            template_dir: PathBuf::from("templates"),
            optimize_images: true,
            minify_css: true,
            minify_js: true,
            site: SiteConfig::default(),
            optimization: OptimizationConfig::default(),
            deployment: DeploymentConfig::default(),
        }
    }
}

impl Default for SiteConfig {
    fn default() -> Self {
        Self {
            title: "Valthrun-CS2 Documentation".to_string(),
            description: "Comprehensive documentation for the Valthrun-CS2 framework".to_string(),
            base_url: "https://docs.valthrun.org".to_string(),
            author: "Valthrun Contributors".to_string(),
            version: "1.0.0".to_string(),
            language: "en".to_string(),
            theme: ThemeConfig::default(),
        }
    }
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary_color: "#667eea".to_string(),
            secondary_color: "#764ba2".to_string(),
            accent_color: "#ffd700".to_string(),
            header_font: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif".to_string(),
            body_font: "-apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, sans-serif".to_string(),
        }
    }
}

impl Default for OptimizationConfig {
    fn default() -> Self {
        Self {
            optimize_images: true,
            minify_css: true,
            minify_js: true,
            minify_html: false,
            generate_source_maps: false,
            gzip_compression: true,
            tree_shaking: true,
        }
    }
}

impl Default for DeploymentConfig {
    fn default() -> Self {
        Self {
            target: "static".to_string(),
            base_path: "/".to_string(),
            custom_domain: None,
            https_redirect: true,
            cache_control: CacheControlConfig::default(),
        }
    }
}

impl Default for CacheControlConfig {
    fn default() -> Self {
        Self {
            html_cache_duration: 3600,      // 1 hour
            css_cache_duration: 31536000,   // 1 year
            js_cache_duration: 31536000,    // 1 year
            image_cache_duration: 31536000, // 1 year
        }
    }
}

impl WebsiteConfig {
    /// Loads configuration from a TOML file
    /// 
    /// # Arguments
    /// 
    /// * `path` - Path to the configuration file
    /// 
    /// # Returns
    /// 
    /// A `WebsiteConfig` instance loaded from the file
    /// 
    /// # Errors
    /// 
    /// Returns an error if the file cannot be read or parsed
    pub fn from_file<P: AsRef<std::path::Path>>(path: P) -> Result<Self> {
        let content = std::fs::read_to_string(&path)
            .with_context(|| format!("Failed to read config file: {}", path.as_ref().display()))?;
        
        let config: Self = toml::from_str(&content)
            .context("Failed to parse configuration file")?;
        
        Ok(config)
    }

    /// Creates a default configuration for the Valthrun-CS2 project
    /// 
    /// # Arguments
    /// 
    /// * `project_root` - Root directory of the Valthrun-CS2 project
    /// 
    /// # Returns
    /// 
    /// A `WebsiteConfig` with sensible defaults for the project
    pub fn for_valthrun_project<P: AsRef<std::path::Path>>(project_root: P) -> Self {
        let root = project_root.as_ref();
        
        Self {
            source_dir: root.to_path_buf(),
            output_dir: root.join("docs-website-dist"),
            template_dir: root.join("docs-website-builder/templates"),
            optimize_images: true,
            minify_css: true,
            minify_js: true,
            site: SiteConfig {
                title: "Valthrun-CS2 Documentation".to_string(),
                description: "Advanced CS2 external tool framework with comprehensive API documentation".to_string(),
                base_url: "https://valthrun.github.io/cs2-docs".to_string(),
                author: "Valthrun Contributors".to_string(),
                version: env!("CARGO_PKG_VERSION").to_string(),
                language: "en".to_string(),
                theme: ThemeConfig::default(),
            },
            optimization: OptimizationConfig {
                optimize_images: true,
                minify_css: true,
                minify_js: true,
                minify_html: false, // Keep HTML readable for debugging
                generate_source_maps: false,
                gzip_compression: true,
                tree_shaking: true,
            },
            deployment: DeploymentConfig {
                target: "github-pages".to_string(),
                base_path: "/cs2-docs/".to_string(),
                custom_domain: None,
                https_redirect: true,
                cache_control: CacheControlConfig::default(),
            },
        }
    }

    /// Validates the configuration
    /// 
    /// Checks that all required directories exist and settings are valid
    /// 
    /// # Returns
    /// 
    /// `Ok(())` if the configuration is valid, or an error describing the issue
    pub fn validate(&self) -> Result<()> {
        // Check source directory exists
        if !self.source_dir.exists() {
            return Err(anyhow::anyhow!(
                "Source directory does not exist: {}", 
                self.source_dir.display()
            ));
        }

        // Validate URLs
        if !self.site.base_url.starts_with("http://") && !self.site.base_url.starts_with("https://") {
            return Err(anyhow::anyhow!(
                "Base URL must start with http:// or https://"
            ));
        }

        // Validate colors (basic hex check)
        for color in &[
            &self.site.theme.primary_color,
            &self.site.theme.secondary_color,
            &self.site.theme.accent_color,
        ] {
            if !color.starts_with('#') || color.len() != 7 {
                return Err(anyhow::anyhow!(
                    "Invalid color format: {}. Must be hex format like #667eea", 
                    color
                ));
            }
        }

        Ok(())
    }

    /// Saves the configuration to a TOML file
    /// 
    /// # Arguments
    /// 
    /// * `path` - Path where to save the configuration file
    /// 
    /// # Returns
    /// 
    /// `Ok(())` if the file was saved successfully
    pub fn save_to_file<P: AsRef<std::path::Path>>(&self, path: P) -> Result<()> {
        let content = toml::to_string_pretty(self)
            .context("Failed to serialize configuration")?;
        
        std::fs::write(&path, content)
            .with_context(|| format!("Failed to write config file: {}", path.as_ref().display()))?;
        
        Ok(())
    }

    /// Creates output directory if it doesn't exist
    pub fn ensure_output_dir(&self) -> Result<()> {
        std::fs::create_dir_all(&self.output_dir)
            .with_context(|| format!("Failed to create output directory: {}", self.output_dir.display()))?;
        
        Ok(())
    }

    /// Gets the absolute output directory path
    pub fn absolute_output_dir(&self) -> Result<PathBuf> {
        self.output_dir.canonicalize()
            .with_context(|| format!("Failed to resolve output directory: {}", self.output_dir.display()))
    }

    /// Gets the relative path from source to a file
    pub fn relative_path_from_source<P: AsRef<std::path::Path>>(&self, path: P) -> Result<PathBuf> {
        let path = path.as_ref();
        path.strip_prefix(&self.source_dir)
            .map(|p| p.to_path_buf())
            .with_context(|| format!("Path is not within source directory: {}", path.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn test_default_config() {
        let config = WebsiteConfig::default();
        assert_eq!(config.site.title, "Valthrun-CS2 Documentation");
        assert_eq!(config.site.language, "en");
        assert!(config.optimize_images);
    }

    #[test]
    fn test_valthrun_project_config() {
        let temp_dir = TempDir::new().unwrap();
        let config = WebsiteConfig::for_valthrun_project(temp_dir.path());
        
        assert_eq!(config.source_dir, temp_dir.path());
        assert_eq!(config.site.title, "Valthrun-CS2 Documentation");
        assert_eq!(config.deployment.target, "github-pages");
    }

    #[test]
    fn test_config_validation() {
        let temp_dir = TempDir::new().unwrap();
        let mut config = WebsiteConfig::for_valthrun_project(temp_dir.path());
        
        // Valid config should pass
        assert!(config.validate().is_ok());
        
        // Invalid base URL should fail
        config.site.base_url = "invalid-url".to_string();
        assert!(config.validate().is_err());
        
        // Invalid color should fail
        config.site.base_url = "https://example.com".to_string();
        config.site.theme.primary_color = "invalid-color".to_string();
        assert!(config.validate().is_err());
    }
}