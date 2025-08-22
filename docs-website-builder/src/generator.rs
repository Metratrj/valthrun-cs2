//! Site generator module
//! 
//! Handles the generation of individual pages and content processing
//! for the documentation website.

use anyhow::{Context, Result};
use handlebars::Handlebars;
use serde_json::json;
use std::collections::HashMap;
use std::path::Path;

use crate::config::WebsiteConfig;

/// Site generator that handles page creation and content processing
pub struct SiteGenerator {
    config: WebsiteConfig,
}

impl SiteGenerator {
    /// Creates a new site generator with the given configuration
    pub fn new(config: &WebsiteConfig) -> Self {
        Self {
            config: config.clone(),
        }
    }

    /// Generates the main index page
    pub async fn generate_index_page(&self, handlebars: &Handlebars<'_>) -> Result<()> {
        println!("  📄 Generating index page...");
        
        let template_data = json!({
            "site": {
                "title": self.config.site.title,
                "description": self.config.site.description,
                "version": self.config.site.version,
                "base_url": self.config.site.base_url
            },
            "stats": {
                "crates": "18+",
                "functions": "500+",
                "structs": "200+",
                "coverage": "95%"
            },
            "features": [
                {
                    "title": "CS2 Core Interface",
                    "description": "Advanced memory access and entity management for Counter-Strike 2",
                    "icon": "🎯",
                    "link": "./api/cs2/index.html"
                },
                {
                    "title": "Interactive Examples",
                    "description": "Live code examples with real-time execution and visualization",
                    "icon": "💡",
                    "link": "./examples/interactive-examples.html"
                },
                {
                    "title": "Comprehensive Guides",
                    "description": "In-depth tutorials covering CS2 internals and framework architecture",
                    "icon": "📚",
                    "link": "./guides/getting-started.html"
                },
                {
                    "title": "API Documentation",
                    "description": "Complete reference for all modules with enhanced documentation",
                    "icon": "🔧",
                    "link": "./api/index.html"
                }
            ]
        });

        let content = handlebars.render("index", &template_data)
            .context("Failed to render index template")?;

        let output_path = self.config.output_dir.join("index.html");
        std::fs::write(output_path, content)
            .context("Failed to write index.html")?;

        Ok(())
    }

    /// Generates API documentation pages
    pub async fn generate_api_pages(&self, handlebars: &Handlebars<'_>) -> Result<()> {
        println!("  📚 Generating API documentation pages...");
        
        // Generate main API index
        self.generate_api_index(handlebars).await?;
        
        // Generate individual module pages
        self.generate_module_pages(handlebars).await?;
        
        Ok(())
    }

    /// Generates the main API index page
    async fn generate_api_index(&self, handlebars: &Handlebars<'_>) -> Result<()> {
        let template_data = json!({
            "site": {
                "title": self.config.site.title,
                "description": "Complete API reference for all Valthrun-CS2 workspace crates"
            },
            "modules": [
                {
                    "name": "CS2 Core",
                    "description": "Core CS2 game interface with memory access, entity management, and state handling",
                    "path": "cs2",
                    "featured": true,
                    "features": ["Entity System", "Memory Access", "State Management", "Schema Definitions"]
                },
                {
                    "name": "Controller",
                    "description": "Enhancement system with ESP, trigger bot, and visual overlay capabilities",
                    "path": "controller",
                    "featured": false,
                    "features": ["ESP System", "Trigger Bot", "Settings"]
                },
                {
                    "name": "Overlay",
                    "description": "High-performance rendering system for game overlays with DirectX integration",
                    "path": "overlay",
                    "featured": false,
                    "features": ["DirectX Rendering", "Font Management", "Geometry"]
                },
                {
                    "name": "Radar System",
                    "description": "Network-based radar sharing with client-server architecture",
                    "path": "radar",
                    "featured": false,
                    "features": ["WebSocket Server", "Client Library", "Data Sharing"]
                }
            ]
        });

        let content = handlebars.render("api", &template_data)
            .context("Failed to render API index template")?;

        let api_dir = self.config.output_dir.join("api");
        std::fs::create_dir_all(&api_dir)
            .context("Failed to create API directory")?;

        let output_path = api_dir.join("index.html");
        std::fs::write(output_path, content)
            .context("Failed to write API index.html")?;

        Ok(())
    }

    /// Generates individual module documentation pages
    async fn generate_module_pages(&self, handlebars: &Handlebars<'_>) -> Result<()> {
        // Copy existing module pages from docs-website
        let source_api_dir = self.config.source_dir.join("docs-website/api");
        let dest_api_dir = self.config.output_dir.join("api");

        if source_api_dir.exists() {
            self.copy_directory_recursive(&source_api_dir, &dest_api_dir)
                .context("Failed to copy API documentation pages")?;
        }

        Ok(())
    }

    /// Generates guide pages
    pub async fn generate_guide_pages(&self, handlebars: &Handlebars<'_>) -> Result<()> {
        println!("  📖 Generating guide pages...");
        
        // Copy existing guide pages
        let source_guides_dir = self.config.source_dir.join("docs-website/guides");
        let dest_guides_dir = self.config.output_dir.join("guides");

        if source_guides_dir.exists() {
            std::fs::create_dir_all(&dest_guides_dir)
                .context("Failed to create guides directory")?;
            
            self.copy_directory_recursive(&source_guides_dir, &dest_guides_dir)
                .context("Failed to copy guide pages")?;
        }

        Ok(())
    }

    /// Generates example pages
    pub async fn generate_example_pages(&self, handlebars: &Handlebars<'_>) -> Result<()> {
        println!("  💡 Generating example pages...");
        
        // Copy existing example pages
        let source_examples_dir = self.config.source_dir.join("docs-website/examples");
        let dest_examples_dir = self.config.output_dir.join("examples");

        if source_examples_dir.exists() {
            std::fs::create_dir_all(&dest_examples_dir)
                .context("Failed to create examples directory")?;
            
            self.copy_directory_recursive(&source_examples_dir, &dest_examples_dir)
                .context("Failed to copy example pages")?;
        }

        Ok(())
    }

    /// Recursively copies a directory
    fn copy_directory_recursive(&self, source: &Path, dest: &Path) -> Result<()> {
        if !source.exists() {
            return Ok(());
        }

        std::fs::create_dir_all(dest)
            .with_context(|| format!("Failed to create destination directory: {}", dest.display()))?;

        for entry in std::fs::read_dir(source)
            .with_context(|| format!("Failed to read source directory: {}", source.display()))?
        {
            let entry = entry.context("Failed to read directory entry")?;
            let file_type = entry.file_type().context("Failed to get file type")?;
            let source_path = entry.path();
            let dest_path = dest.join(entry.file_name());

            if file_type.is_dir() {
                self.copy_directory_recursive(&source_path, &dest_path)?;
            } else {
                std::fs::copy(&source_path, &dest_path)
                    .with_context(|| format!(
                        "Failed to copy file from {} to {}", 
                        source_path.display(), 
                        dest_path.display()
                    ))?;
            }
        }

        Ok(())
    }

    /// Processes Markdown content to HTML
    pub fn process_markdown(&self, markdown: &str) -> Result<String> {
        use pulldown_cmark::{Parser, Options, html};
        
        let mut options = Options::empty();
        options.insert(Options::ENABLE_STRIKETHROUGH);
        options.insert(Options::ENABLE_TABLES);
        options.insert(Options::ENABLE_FOOTNOTES);
        options.insert(Options::ENABLE_TASKLISTS);

        let parser = Parser::new_ext(markdown, options);
        let mut html_output = String::new();
        html::push_html(&mut html_output, parser);

        Ok(html_output)
    }

    /// Extracts metadata from Markdown frontmatter
    pub fn extract_frontmatter(&self, content: &str) -> Result<(HashMap<String, String>, String)> {
        if content.starts_with("---\n") {
            if let Some(end_pos) = content[4..].find("\n---\n") {
                let frontmatter_str = &content[4..end_pos + 4];
                let content_str = &content[end_pos + 8..];
                
                let frontmatter: HashMap<String, String> = serde_yaml::from_str(frontmatter_str)
                    .context("Failed to parse frontmatter")?;
                
                return Ok((frontmatter, content_str.to_string()));
            }
        }
        
        Ok((HashMap::new(), content.to_string()))
    }

    /// Generates navigation data for the site
    pub fn generate_navigation(&self) -> Result<serde_json::Value> {
        let navigation = json!({
            "main": [
                {
                    "title": "Home",
                    "url": "/",
                    "icon": "🏠"
                },
                {
                    "title": "API Documentation",
                    "url": "/api/",
                    "icon": "🔧",
                    "children": [
                        {
                            "title": "CS2 Core",
                            "url": "/api/cs2/",
                            "icon": "🎯"
                        },
                        {
                            "title": "Controller",
                            "url": "/api/controller/",
                            "icon": "🎮"
                        },
                        {
                            "title": "Overlay",
                            "url": "/api/overlay/",
                            "icon": "🎨"
                        },
                        {
                            "title": "Radar",
                            "url": "/api/radar/",
                            "icon": "📡"
                        }
                    ]
                },
                {
                    "title": "Guides",
                    "url": "/guides/getting-started.html",
                    "icon": "📚",
                    "children": [
                        {
                            "title": "Getting Started",
                            "url": "/guides/getting-started.html",
                            "icon": "🚀"
                        },
                        {
                            "title": "CS2 Internals",
                            "url": "/guides/cs2-internals/",
                            "icon": "🔬"
                        },
                        {
                            "title": "Architecture",
                            "url": "/guides/architecture/",
                            "icon": "🏗️"
                        }
                    ]
                },
                {
                    "title": "Examples",
                    "url": "/examples/basic-examples.html",
                    "icon": "💡"
                }
            ]
        });

        Ok(navigation)
    }
}