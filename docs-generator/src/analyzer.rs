use anyhow::{Context, Result};
use cargo_metadata::{MetadataCommand, Package};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

use crate::DocConfig;

/// Analysis result for the entire workspace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceAnalysis {
    /// Metadata about the workspace
    pub metadata: WorkspaceMetadata,
    /// Analysis for each crate in the workspace
    pub crates: HashMap<String, CrateAnalysis>,
    /// Cross-references between crates
    pub cross_references: CrossReferenceMap,
    /// Overall statistics
    pub statistics: WorkspaceStatistics,
}

/// Metadata about the workspace
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceMetadata {
    pub root: PathBuf,
    pub name: String,
    pub version: String,
    pub members: Vec<String>,
    pub dependencies: Vec<String>,
}

/// Analysis result for a single crate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrateAnalysis {
    pub name: String,
    pub version: String,
    pub description: Option<String>,
    pub authors: Vec<String>,
    pub modules: HashMap<String, ModuleAnalysis>,
    pub dependencies: Vec<String>,
    pub examples: Vec<ExampleInfo>,
    pub tests: Vec<TestInfo>,
}

/// Analysis result for a module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleAnalysis {
    pub name: String,
    pub path: PathBuf,
    pub documentation: Option<String>,
    pub items: Vec<ItemAnalysis>,
    pub submodules: Vec<String>,
}

/// Analysis result for an item (struct, enum, function, etc.)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ItemAnalysis {
    pub name: String,
    pub kind: ItemKind,
    pub visibility: Visibility,
    pub documentation: Option<String>,
    pub attributes: Vec<String>,
    pub location: SourceLocation,
    pub complexity: ComplexityMetrics,
}

/// Kind of item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ItemKind {
    Struct { fields: Vec<FieldInfo> },
    Enum { variants: Vec<VariantInfo> },
    Function { signature: FunctionSignature },
    Constant { type_name: String },
    Static { type_name: String },
    Trait { methods: Vec<String> },
    Impl { target: String, methods: Vec<String> },
    Module,
    Use,
}

/// Visibility of an item
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Visibility {
    Public,
    PublicCrate,
    PublicSuper,
    Private,
}

/// Information about a struct/enum field
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldInfo {
    pub name: String,
    pub type_name: String,
    pub documentation: Option<String>,
    pub visibility: Visibility,
}

/// Information about an enum variant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VariantInfo {
    pub name: String,
    pub fields: Vec<FieldInfo>,
    pub documentation: Option<String>,
}

/// Function signature information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FunctionSignature {
    pub parameters: Vec<ParameterInfo>,
    pub return_type: Option<String>,
    pub is_async: bool,
    pub is_unsafe: bool,
    pub generics: Vec<String>,
}

/// Function parameter information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ParameterInfo {
    pub name: String,
    pub type_name: String,
    pub is_mutable: bool,
}

/// Source location information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceLocation {
    pub file: PathBuf,
    pub line: usize,
    pub column: usize,
}

/// Code complexity metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComplexityMetrics {
    pub cyclomatic_complexity: usize,
    pub lines_of_code: usize,
    pub cognitive_complexity: usize,
}

/// Information about examples
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExampleInfo {
    pub name: String,
    pub path: PathBuf,
    pub description: Option<String>,
    pub dependencies: Vec<String>,
}

/// Information about tests
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TestInfo {
    pub name: String,
    pub path: PathBuf,
    pub test_type: TestType,
}

/// Type of test
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TestType {
    Unit,
    Integration,
    Doc,
    Benchmark,
}

/// Cross-references between different parts of the codebase
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CrossReferenceMap {
    pub type_usages: HashMap<String, Vec<String>>,
    pub function_calls: HashMap<String, Vec<String>>,
    pub module_imports: HashMap<String, Vec<String>>,
}

/// Overall workspace statistics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WorkspaceStatistics {
    pub total_crates: usize,
    pub total_modules: usize,
    pub total_items: usize,
    pub documented_items: usize,
    pub lines_of_code: usize,
    pub documentation_coverage: f64,
}

/// Main workspace analyzer
pub struct WorkspaceAnalyzer<'a> {
    config: &'a DocConfig,
}

impl<'a> WorkspaceAnalyzer<'a> {
    pub fn new(config: &'a DocConfig) -> Self {
        Self { config }
    }

    /// Analyze the workspace and return comprehensive analysis
    pub async fn analyze(&self) -> Result<WorkspaceAnalysis> {
        log::info!("Starting workspace analysis");

        // Get cargo metadata
        let metadata = MetadataCommand::new()
            .manifest_path(self.config.workspace_root.join("Cargo.toml"))
            .exec()
            .context("Failed to get cargo metadata")?;

        let workspace_metadata = WorkspaceMetadata {
            root: metadata.workspace_root.clone().into(),
            name: metadata.workspace_packages()
                .first()
                .map(|p| p.name.clone())
                .unwrap_or_else(|| "valthrun-cs2".to_string()),
            version: metadata.workspace_packages()
                .first()
                .map(|p| p.version.to_string())
                .unwrap_or_else(|| "0.1.0".to_string()),
            members: metadata.workspace_members.iter()
                .map(|id| id.repr.clone())
                .collect(),
            dependencies: Vec::new(), // TODO: Extract workspace dependencies
        };

        // Analyze each crate
        let mut crates = HashMap::new();
        for package in metadata.workspace_packages() {
            let crate_analysis = self.analyze_crate(package).await?;
            crates.insert(package.name.clone(), crate_analysis);
        }

        // Build cross-references
        let cross_references = self.build_cross_references(&crates).await?;

        // Calculate statistics
        let statistics = self.calculate_statistics(&crates);

        Ok(WorkspaceAnalysis {
            metadata: workspace_metadata,
            crates,
            cross_references,
            statistics,
        })
    }

    async fn analyze_crate(&self, package: &Package) -> Result<CrateAnalysis> {
        log::debug!("Analyzing crate: {}", package.name);

        let manifest_dir = package.manifest_path.parent()
            .context("Failed to get package directory")?;

        // Find source files
        let src_dir = manifest_dir.join("src");
        let mut modules = HashMap::new();

        if src_dir.exists() {
            self.analyze_directory(src_dir.as_std_path(), &mut modules).await?;
        }

        // Find examples
        let examples_dir = manifest_dir.join("examples");
        let mut examples = Vec::new();
        if examples_dir.exists() {
            for entry in WalkDir::new(&examples_dir).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() && 
                   entry.path().extension().map_or(false, |ext| ext == "rs") {
                    examples.push(ExampleInfo {
                        name: entry.file_name().to_string_lossy().to_string(),
                        path: entry.path().to_path_buf(),
                        description: None, // TODO: Extract from file comments
                        dependencies: Vec::new(), // TODO: Parse dependencies
                    });
                }
            }
        }

        // Find tests
        let tests_dir = manifest_dir.join("tests");
        let mut tests = Vec::new();
        if tests_dir.exists() {
            for entry in WalkDir::new(&tests_dir).into_iter().filter_map(|e| e.ok()) {
                if entry.file_type().is_file() && 
                   entry.path().extension().map_or(false, |ext| ext == "rs") {
                    tests.push(TestInfo {
                        name: entry.file_name().to_string_lossy().to_string(),
                        path: entry.path().to_path_buf(),
                        test_type: TestType::Integration,
                    });
                }
            }
        }

        Ok(CrateAnalysis {
            name: package.name.clone(),
            version: package.version.to_string(),
            description: package.description.clone(),
            authors: package.authors.clone(),
            modules,
            dependencies: package.dependencies.iter()
                .map(|dep| dep.name.clone())
                .collect(),
            examples,
            tests,
        })
    }

    async fn analyze_directory(
        &self,
        dir: &Path,
        modules: &mut HashMap<String, ModuleAnalysis>
    ) -> Result<()> {
        for entry in WalkDir::new(dir).into_iter().filter_map(|e| e.ok()) {
            if entry.file_type().is_file() && 
               entry.path().extension().map_or(false, |ext| ext == "rs") {
                
                let module_name = entry.path().file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_string();

                let module_analysis = self.analyze_file(entry.path()).await?;
                modules.insert(module_name, module_analysis);
            }
        }
        Ok(())
    }

    async fn analyze_file(&self, file_path: &Path) -> Result<ModuleAnalysis> {
        let content = tokio::fs::read_to_string(file_path).await
            .context("Failed to read source file")?;

        // Parse the Rust file using syn
        let syntax_tree = syn::parse_file(&content)
            .context("Failed to parse Rust file")?;

        let mut items = Vec::new();
        for item in syntax_tree.items {
            if let Some(item_analysis) = self.analyze_item(&item, file_path) {
                items.push(item_analysis);
            }
        }

        Ok(ModuleAnalysis {
            name: file_path.file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .to_string(),
            path: file_path.to_path_buf(),
            documentation: None, // TODO: Extract module-level documentation
            items,
            submodules: Vec::new(), // TODO: Find submodules
        })
    }

    fn analyze_item(&self, item: &syn::Item, file_path: &Path) -> Option<ItemAnalysis> {
        let (name, kind, visibility, attrs) = match item {
            syn::Item::Struct(item_struct) => {
                let fields = match &item_struct.fields {
                    syn::Fields::Named(fields) => {
                        fields.named.iter().filter_map(|field| {
                            Some(FieldInfo {
                                name: field.ident.as_ref()?.to_string(),
                                type_name: quote::quote!(#(field.ty)).to_string(),
                                documentation: None, // TODO: Extract field docs
                                visibility: self.parse_visibility(&field.vis),
                            })
                        }).collect()
                    },
                    _ => Vec::new(),
                };

                (
                    item_struct.ident.to_string(),
                    ItemKind::Struct { fields },
                    self.parse_visibility(&item_struct.vis),
                    item_struct.attrs.clone(),
                )
            },
            syn::Item::Enum(item_enum) => {
                let variants = item_enum.variants.iter().map(|variant| {
                    VariantInfo {
                        name: variant.ident.to_string(),
                        fields: Vec::new(), // TODO: Parse variant fields
                        documentation: None, // TODO: Extract variant docs
                    }
                }).collect();

                (
                    item_enum.ident.to_string(),
                    ItemKind::Enum { variants },
                    self.parse_visibility(&item_enum.vis),
                    item_enum.attrs.clone(),
                )
            },
            syn::Item::Fn(item_fn) => {
                let signature = FunctionSignature {
                    parameters: item_fn.sig.inputs.iter().filter_map(|arg| {
                        if let syn::FnArg::Typed(pat_type) = arg {
                            Some(ParameterInfo {
                                name: quote::quote!(#(pat_type.pat)).to_string(),
                                type_name: quote::quote!(#(pat_type.ty)).to_string(),
                                is_mutable: false, // TODO: Determine mutability
                            })
                        } else {
                            None
                        }
                    }).collect(),
                    return_type: match &item_fn.sig.output {
                        syn::ReturnType::Type(_, ty) => Some(quote::quote!(#ty).to_string()),
                        _ => None,
                    },
                    is_async: item_fn.sig.asyncness.is_some(),
                    is_unsafe: item_fn.sig.unsafety.is_some(),
                    generics: Vec::new(), // TODO: Parse generics
                };

                (
                    item_fn.sig.ident.to_string(),
                    ItemKind::Function { signature },
                    self.parse_visibility(&item_fn.vis),
                    item_fn.attrs.clone(),
                )
            },
            _ => return None, // TODO: Handle other item types
        };

        // Extract documentation from attributes
        let documentation = self.extract_documentation(&attrs);

        Some(ItemAnalysis {
            name,
            kind,
            visibility,
            documentation,
            attributes: attrs.iter()
                .map(|attr| quote::quote!(#attr).to_string())
                .collect(),
            location: SourceLocation {
                file: file_path.to_path_buf(),
                line: 0, // TODO: Get actual line number
                column: 0,
            },
            complexity: ComplexityMetrics {
                cyclomatic_complexity: 1, // TODO: Calculate actual complexity
                lines_of_code: 10, // TODO: Count actual lines
                cognitive_complexity: 1, // TODO: Calculate cognitive complexity
            },
        })
    }

    fn parse_visibility(&self, vis: &syn::Visibility) -> Visibility {
        match vis {
            syn::Visibility::Public(_) => Visibility::Public,
            syn::Visibility::Restricted(restricted) => {
                if restricted.path.is_ident("crate") {
                    Visibility::PublicCrate
                } else if restricted.path.is_ident("super") {
                    Visibility::PublicSuper
                } else {
                    Visibility::Private
                }
            },
            syn::Visibility::Inherited => Visibility::Private,
        }
    }

    fn extract_documentation(&self, attrs: &[syn::Attribute]) -> Option<String> {
        let mut docs = Vec::new();
        for attr in attrs {
            if attr.path().is_ident("doc") {
                if let syn::Meta::NameValue(meta) = &attr.meta {
                    if let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Str(lit_str), .. }) = &meta.value {
                        docs.push(lit_str.value());
                    }
                }
            }
        }
        if docs.is_empty() {
            None
        } else {
            Some(docs.join("\n"))
        }
    }

    async fn build_cross_references(
        &self,
        _crates: &HashMap<String, CrateAnalysis>
    ) -> Result<CrossReferenceMap> {
        // TODO: Build actual cross-references by analyzing usage patterns
        Ok(CrossReferenceMap {
            type_usages: HashMap::new(),
            function_calls: HashMap::new(),
            module_imports: HashMap::new(),
        })
    }

    fn calculate_statistics(&self, crates: &HashMap<String, CrateAnalysis>) -> WorkspaceStatistics {
        let mut total_modules = 0;
        let mut total_items = 0;
        let mut documented_items = 0;
        let mut lines_of_code = 0;

        for crate_analysis in crates.values() {
            total_modules += crate_analysis.modules.len();
            
            for module in crate_analysis.modules.values() {
                total_items += module.items.len();
                
                for item in &module.items {
                    if item.documentation.is_some() {
                        documented_items += 1;
                    }
                    lines_of_code += item.complexity.lines_of_code;
                }
            }
        }

        let documentation_coverage = if total_items > 0 {
            (documented_items as f64) / (total_items as f64) * 100.0
        } else {
            0.0
        };

        WorkspaceStatistics {
            total_crates: crates.len(),
            total_modules,
            total_items,
            documented_items,
            lines_of_code,
            documentation_coverage,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_workspace_analyzer_creation() {
        let config = DocConfig::default();
        let analyzer = WorkspaceAnalyzer::new(&config);
        // Just test that we can create an analyzer
        assert_eq!(analyzer.config.workspace_root, PathBuf::from("."));
    }
}