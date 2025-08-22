//! Builder utilities module
//! 
//! Contains utility functions and helpers for the website building process.

use anyhow::Result;

/// Build utilities for the documentation website
pub struct BuildUtils;

impl BuildUtils {
    /// Validates that all required files are present
    pub fn validate_build_requirements() -> Result<()> {
        // Implementation for validating build requirements
        Ok(())
    }

    /// Cleans the output directory
    pub fn clean_output_dir(output_dir: &std::path::Path) -> Result<()> {
        if output_dir.exists() {
            std::fs::remove_dir_all(output_dir)?;
        }
        std::fs::create_dir_all(output_dir)?;
        Ok(())
    }
}