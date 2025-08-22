use anyhow::Result;
use handlebars::Handlebars;
use serde_json::Value;
use std::collections::HashMap;

use crate::DocConfig;

/// Template renderer for generating HTML documentation
pub struct TemplateRenderer<'a> {
    config: &'a DocConfig,
    handlebars: Handlebars<'a>,
}

impl<'a> TemplateRenderer<'a> {
    pub fn new(config: &'a DocConfig) -> Result<Self> {
        let mut handlebars = Handlebars::new();
        
        // Register built-in templates
        handlebars.register_template_string("crate", include_str!("../templates/crate.hbs"))?;
        handlebars.register_template_string("module", include_str!("../templates/module.hbs"))?;
        handlebars.register_template_string("item", include_str!("../templates/item.hbs"))?;
        handlebars.register_template_string("index", include_str!("../templates/index.hbs"))?;
        
        Ok(Self {
            config,
            handlebars,
        })
    }

    /// Render a template with the given data
    pub fn render(&self, template_name: &str, data: &Value) -> Result<String> {
        let rendered = self.handlebars.render(template_name, data)?;
        Ok(rendered)
    }

    /// Render crate documentation
    pub fn render_crate(&self, data: &HashMap<String, Value>) -> Result<String> {
        let json_data = serde_json::to_value(data)?;
        self.render("crate", &json_data)
    }

    /// Render module documentation
    pub fn render_module(&self, data: &HashMap<String, Value>) -> Result<String> {
        let json_data = serde_json::to_value(data)?;
        self.render("module", &json_data)
    }

    /// Render item documentation
    pub fn render_item(&self, data: &HashMap<String, Value>) -> Result<String> {
        let json_data = serde_json::to_value(data)?;
        self.render("item", &json_data)
    }

    /// Render index page
    pub fn render_index(&self, data: &HashMap<String, Value>) -> Result<String> {
        let json_data = serde_json::to_value(data)?;
        self.render("index", &json_data)
    }
}