use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

use crate::analyzer::{WorkspaceAnalysis, CrateAnalysis, ModuleAnalysis, ItemAnalysis, ItemKind};
use crate::DocConfig;

/// Enhanced documentation information specific to CS2 module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CS2Enhancement {
    /// Memory layout diagrams for structs
    pub memory_layouts: HashMap<String, MemoryLayout>,
    /// Entity relationship diagrams
    pub entity_relationships: EntityRelationshipDiagram,
    /// Offset information and explanations
    pub offset_documentation: HashMap<String, OffsetDocumentation>,
    /// Schema evolution tracking
    pub schema_evolution: SchemaEvolution,
    /// Performance characteristics
    pub performance_metrics: HashMap<String, PerformanceInfo>,
}

/// Memory layout information for a struct or type
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryLayout {
    pub type_name: String,
    pub total_size: usize,
    pub alignment: usize,
    pub fields: Vec<FieldLayout>,
    pub diagram: String, // ASCII or mermaid diagram
}

/// Field layout within a struct
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FieldLayout {
    pub name: String,
    pub offset: usize,
    pub size: usize,
    pub alignment: usize,
    pub type_name: String,
}

/// Entity relationship diagram for CS2 game objects
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationshipDiagram {
    pub entities: Vec<EntityInfo>,
    pub relationships: Vec<EntityRelationship>,
    pub diagram: String, // Mermaid diagram
}

/// Information about a CS2 entity
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityInfo {
    pub name: String,
    pub description: String,
    pub properties: Vec<String>,
    pub lifecycle: Vec<String>,
}

/// Relationship between entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EntityRelationship {
    pub from: String,
    pub to: String,
    pub relationship_type: RelationshipType,
    pub description: String,
}

/// Type of relationship between entities
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RelationshipType {
    Owns,
    References,
    Inherits,
    Uses,
    Contains,
}

/// Documentation for memory offsets
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OffsetDocumentation {
    pub offset_name: String,
    pub value: u32,
    pub description: String,
    pub usage_examples: Vec<String>,
    pub update_history: Vec<OffsetUpdate>,
    pub safety_notes: Vec<String>,
}

/// History of offset updates
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OffsetUpdate {
    pub date: String,
    pub old_value: u32,
    pub new_value: u32,
    pub reason: String,
}

/// Schema evolution tracking
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaEvolution {
    pub current_version: String,
    pub changes: Vec<SchemaChange>,
    pub compatibility_matrix: HashMap<String, CompatibilityInfo>,
}

/// Individual schema change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SchemaChange {
    pub version: String,
    pub date: String,
    pub change_type: SchemaChangeType,
    pub affected_items: Vec<String>,
    pub description: String,
}

/// Type of schema change
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum SchemaChangeType {
    Added,
    Modified,
    Removed,
    Deprecated,
}

/// Compatibility information
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompatibilityInfo {
    pub is_compatible: bool,
    pub breaking_changes: Vec<String>,
    pub migration_guide: Option<String>,
}

/// Performance information for functions and types
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceInfo {
    pub time_complexity: String,
    pub space_complexity: String,
    pub typical_performance: String,
    pub performance_notes: Vec<String>,
    pub benchmarks: Option<BenchmarkResults>,
}

/// Benchmark results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BenchmarkResults {
    pub average_time: f64,
    pub min_time: f64,
    pub max_time: f64,
    pub iterations: usize,
}

/// CS2 documentation enhancer
pub struct CS2DocEnhancer<'a> {
    config: &'a DocConfig,
}

impl<'a> CS2DocEnhancer<'a> {
    pub fn new(config: &'a DocConfig) -> Self {
        Self { config }
    }

    /// Enhance the CS2 module with specialized documentation
    pub async fn enhance(&self, analysis: &WorkspaceAnalysis) -> Result<CS2Enhancement> {
        log::info!("Enhancing CS2 module documentation");

        let cs2_crate = analysis.crates.get("cs2")
            .context("CS2 crate not found in workspace")?;

        let memory_layouts = self.generate_memory_layouts(cs2_crate).await?;
        let entity_relationships = self.generate_entity_relationships(cs2_crate).await?;
        let offset_documentation = self.generate_offset_documentation(cs2_crate).await?;
        let schema_evolution = self.generate_schema_evolution(cs2_crate).await?;
        let performance_metrics = self.generate_performance_metrics(cs2_crate).await?;

        Ok(CS2Enhancement {
            memory_layouts,
            entity_relationships,
            offset_documentation,
            schema_evolution,
            performance_metrics,
        })
    }

    async fn generate_memory_layouts(&self, cs2_crate: &CrateAnalysis) -> Result<HashMap<String, MemoryLayout>> {
        let mut layouts = HashMap::new();

        // Focus on key CS2 structures
        let key_structures = [
            "EntityList", "EntityIdentity", "EntityController",
            "StateCS2Memory", "StateLocalPlayerController", "StateBomb", "StateMap",
            "SchemaClass", "SchemaField", "SchemaScope"
        ];

        for module in cs2_crate.modules.values() {
            for item in &module.items {
                if let ItemKind::Struct { fields } = &item.kind {
                    if key_structures.contains(&item.name.as_str()) {
                        let layout = self.create_memory_layout(&item.name, fields)?;
                        layouts.insert(item.name.clone(), layout);
                    }
                }
            }
        }

        Ok(layouts)
    }

    fn create_memory_layout(&self, type_name: &str, fields: &[crate::analyzer::FieldInfo]) -> Result<MemoryLayout> {
        let mut field_layouts = Vec::new();
        let mut current_offset = 0;

        for field in fields {
            // Simplified size calculation - in real implementation, we'd need to analyze types
            let field_size = self.estimate_field_size(&field.type_name);
            let field_alignment = self.estimate_alignment(&field.type_name);
            
            // Align the offset
            current_offset = self.align_offset(current_offset, field_alignment);
            
            field_layouts.push(FieldLayout {
                name: field.name.clone(),
                offset: current_offset,
                size: field_size,
                alignment: field_alignment,
                type_name: field.type_name.clone(),
            });
            
            current_offset += field_size;
        }

        let total_size = current_offset;
        let alignment = field_layouts.iter()
            .map(|f| f.alignment)
            .max()
            .unwrap_or(1);

        let diagram = self.create_memory_diagram(type_name, &field_layouts, total_size);

        Ok(MemoryLayout {
            type_name: type_name.to_string(),
            total_size,
            alignment,
            fields: field_layouts,
            diagram,
        })
    }

    fn estimate_field_size(&self, type_name: &str) -> usize {
        // Clean up the type name by removing references and mutability
        let clean_type = type_name
            .trim_start_matches("&mut ")
            .trim_start_matches("& ");

        // Handle primitive types
        match clean_type {
            "u8" | "i8" | "bool" => return 1,
            "u16" | "i16" => return 2,
            "u32" | "i32" | "f32" => return 4,
            "u64" | "i64" | "f64" | "usize" | "isize" => return 8,
            _ => {}
        }

        // Handle complex types with pattern matching
        if clean_type.starts_with("*mut ") || clean_type.starts_with("*const ") {
            8 // Pointer size on 64-bit
        } else if clean_type.starts_with("&mut ") || clean_type.starts_with("& ") {
            8 // Reference size on 64-bit
        } else if clean_type.starts_with("Vec<") {
            24 // Vec has 3 pointers (ptr, len, cap)
        } else if clean_type.starts_with("String") {
            24 // String has 3 fields (ptr, len, cap)
        } else if clean_type.starts_with("Option<") {
            let inner_type = clean_type.trim_start_matches("Option<").trim_end_matches(">");
            // Option<T> is usually size_of::<T>() + discriminant, but discriminant might be optimized away
            self.estimate_field_size(inner_type).max(1) + 1
        } else if clean_type.starts_with("Result<") {
            // Similar to Option, but for Result<T, E>
            let types: Vec<&str> = clean_type.split(',').collect();
            if types.len() >= 2 {
                let t_size = self.estimate_field_size(types[0].trim_start_matches("Result<"));
                let e_size = self.estimate_field_size(types[1].trim_end_matches(">"));
                t_size.max(e_size) + 1 // discriminant size
            } else {
                16 // Default for complex Result types
            }
        } else if clean_type.starts_with("Box<") {
            8 // Box is just a pointer
        } else if clean_type.starts_with("Arc<") || clean_type.starts_with("Rc<") {
            8 // Smart pointers are single pointer
        } else if clean_type.starts_with("HashMap<") || clean_type.starts_with("BTreeMap<") {
            48 // Maps have multiple internal pointers
        } else if clean_type.starts_with("HashSet<") || clean_type.starts_with("BTreeSet<") {
            48 // Sets similar to maps
        } else if clean_type.starts_with("[") && clean_type.contains(";") {
            // Arrays like [T; N] - extract size from the N
            if let Some(semicolon_pos) = clean_type.find(';') {
                let size_str = &clean_type[semicolon_pos + 1..clean_type.len() - 1];
                if let Ok(array_size) = size_str.trim().parse::<usize>() {
                    let element_type = &clean_type[1..semicolon_pos];
                    let element_size = self.estimate_field_size(element_type.trim());
                    return element_size * array_size;
                }
            }
            0 // Fallback for malformed array types
        } else if clean_type.starts_with("std::collections::") {
            48 // Most collections are around this size
        } else if clean_type.contains("::") {
            // For custom types, we can't know the exact size, but we can make educated guesses
            if clean_type.contains("Handle") || clean_type.contains("Ptr") {
                8 // Usually pointers
            } else if clean_type.contains("Id") || clean_type.contains("Index") {
                4 // Usually indices/IDs
            } else if clean_type.contains("Vec") {
                24 // Vector-like
            } else if clean_type.contains("String") {
                24 // String-like
            } else {
                8 // Default for unknown custom types
            }
        } else {
            8 // Default assumption for unknown types
        }
    }

    fn estimate_alignment(&self, type_name: &str) -> usize {
        match type_name {
            "u8" | "i8" | "bool" => 1,
            "u16" | "i16" => 2,
            "u32" | "i32" | "f32" => 4,
            "u64" | "i64" | "f64" | "usize" | "isize" => 8,
            s if s.starts_with("*") => 8,
            s if s.starts_with("&") => 8,
            _ => 8, // Default alignment
        }
    }

    fn align_offset(&self, offset: usize, alignment: usize) -> usize {
        (offset + alignment - 1) & !(alignment - 1)
    }

    fn create_memory_diagram(&self, type_name: &str, fields: &[FieldLayout], total_size: usize) -> String {
        let mut diagram = format!("```text\n{} (size: {} bytes)\n", type_name, total_size);
        diagram.push_str("┌─────────────────────────────────────┐\n");
        
        for field in fields {
            diagram.push_str(&format!(
                "│ +{:04x}: {:20} │ {} ({})\n",
                field.offset,
                field.name,
                field.type_name,
                field.size
            ));
        }
        
        diagram.push_str("└─────────────────────────────────────┘\n```");
        diagram
    }

    async fn generate_entity_relationships(&self, _cs2_crate: &CrateAnalysis) -> Result<EntityRelationshipDiagram> {
        // Predefined entity information based on CS2 knowledge
        let entities = vec![
            EntityInfo {
                name: "EntityList".to_string(),
                description: "Central entity management system".to_string(),
                properties: vec![
                    "entity_ptr_table".to_string(),
                    "entity_count".to_string(),
                    "max_entities".to_string(),
                ],
                lifecycle: vec![
                    "Initialize on game start".to_string(),
                    "Update each frame".to_string(),
                    "Cleanup on shutdown".to_string(),
                ],
            },
            EntityInfo {
                name: "Player".to_string(),
                description: "Represents a player entity in the game".to_string(),
                properties: vec![
                    "position".to_string(),
                    "health".to_string(),
                    "team".to_string(),
                    "weapons".to_string(),
                ],
                lifecycle: vec![
                    "Spawn when player joins".to_string(),
                    "Update position and state".to_string(),
                    "Despawn when player leaves".to_string(),
                ],
            },
            EntityInfo {
                name: "Weapon".to_string(),
                description: "Weapon entity carried by players".to_string(),
                properties: vec![
                    "weapon_type".to_string(),
                    "ammo_count".to_string(),
                    "owner".to_string(),
                ],
                lifecycle: vec![
                    "Create when spawned or purchased".to_string(),
                    "Update ammo and state".to_string(),
                    "Destroy when dropped or round ends".to_string(),
                ],
            },
        ];

        let relationships = vec![
            EntityRelationship {
                from: "EntityList".to_string(),
                to: "Player".to_string(),
                relationship_type: RelationshipType::Contains,
                description: "EntityList manages all player entities".to_string(),
            },
            EntityRelationship {
                from: "Player".to_string(),
                to: "Weapon".to_string(),
                relationship_type: RelationshipType::Owns,
                description: "Players can own weapons".to_string(),
            },
        ];

        let diagram = self.create_entity_diagram(&entities, &relationships);

        Ok(EntityRelationshipDiagram {
            entities,
            relationships,
            diagram,
        })
    }

    fn create_entity_diagram(&self, entities: &[EntityInfo], relationships: &[EntityRelationship]) -> String {
        let mut diagram = "```mermaid\ngraph TD\n".to_string();
        
        // Add entity nodes
        for entity in entities {
            diagram.push_str(&format!("    {}[{}]\n", entity.name, entity.name));
        }
        
        // Add relationships
        for rel in relationships {
            let arrow = match rel.relationship_type {
                RelationshipType::Owns => "-->",
                RelationshipType::Contains => "o--",
                RelationshipType::References => "-.->",
                RelationshipType::Inherits => "===>",
                RelationshipType::Uses => "-.->",
            };
            diagram.push_str(&format!("    {} {} {}[\"{}\"]\n", 
                rel.from, arrow, rel.to, rel.description));
        }
        
        diagram.push_str("```\n");
        diagram
    }

    async fn generate_offset_documentation(&self, cs2_crate: &CrateAnalysis) -> Result<HashMap<String, OffsetDocumentation>> {
        let mut offset_docs = HashMap::new();

        // Look for offset constants in the CS2 crate
        if let Some(offsets_module) = cs2_crate.modules.get("offsets") {
            for item in &offsets_module.items {
                if let ItemKind::Constant { type_name } = &item.kind {
                    if type_name == "u32" || type_name == "usize" {
                        let doc = OffsetDocumentation {
                            offset_name: item.name.clone(),
                            value: 0, // TODO: Extract actual value from source
                            description: item.documentation.clone()
                                .unwrap_or_else(|| format!("Memory offset for {}", item.name)),
                            usage_examples: vec![
                                format!("let ptr = base_address + {};", item.name),
                                format!("unsafe {{ *(ptr as *const T) }}")
                            ],
                            update_history: vec![
                                OffsetUpdate {
                                    date: "2024-01-01".to_string(),
                                    old_value: 0,
                                    new_value: 0,
                                    reason: "Initial value".to_string(),
                                }
                            ],
                            safety_notes: vec![
                                "Always validate pointer before dereferencing".to_string(),
                                "This offset may change with game updates".to_string(),
                            ],
                        };
                        offset_docs.insert(item.name.clone(), doc);
                    }
                }
            }
        }

        Ok(offset_docs)
    }

    async fn generate_schema_evolution(&self, _cs2_crate: &CrateAnalysis) -> Result<SchemaEvolution> {
        // TODO: In a real implementation, this would track actual schema changes
        Ok(SchemaEvolution {
            current_version: "1.0.0".to_string(),
            changes: vec![
                SchemaChange {
                    version: "1.0.0".to_string(),
                    date: "2024-01-01".to_string(),
                    change_type: SchemaChangeType::Added,
                    affected_items: vec!["EntityList".to_string(), "Player".to_string()],
                    description: "Initial schema definitions".to_string(),
                }
            ],
            compatibility_matrix: HashMap::new(),
        })
    }

    async fn generate_performance_metrics(&self, cs2_crate: &CrateAnalysis) -> Result<HashMap<String, PerformanceInfo>> {
        let mut metrics = HashMap::new();

        // Add performance information for key functions
        for module in cs2_crate.modules.values() {
            for item in &module.items {
                if let ItemKind::Function { .. } = &item.kind {
                    if self.is_performance_critical(&item.name) {
                        metrics.insert(item.name.clone(), PerformanceInfo {
                            time_complexity: self.estimate_time_complexity(&item.name),
                            space_complexity: self.estimate_space_complexity(&item.name),
                            typical_performance: self.estimate_typical_performance(&item.name),
                            performance_notes: self.get_performance_notes(&item.name),
                            benchmarks: None, // TODO: Add actual benchmark results
                        });
                    }
                }
            }
        }

        Ok(metrics)
    }

    fn is_performance_critical(&self, function_name: &str) -> bool {
        // Functions that are likely to be called frequently
        matches!(function_name, 
            "get_entity" | "entity_count" | "iterate_entities" | 
            "read_memory" | "get_player_position" | "update_state"
        )
    }

    fn estimate_time_complexity(&self, function_name: &str) -> String {
        match function_name {
            "get_entity" => "O(1)".to_string(),
            "entity_count" => "O(1)".to_string(),
            "iterate_entities" => "O(n)".to_string(),
            _ => "O(1)".to_string(),
        }
    }

    fn estimate_space_complexity(&self, function_name: &str) -> String {
        match function_name {
            "iterate_entities" => "O(n)".to_string(),
            _ => "O(1)".to_string(),
        }
    }

    fn estimate_typical_performance(&self, function_name: &str) -> String {
        match function_name {
            "get_entity" => "~10ns (single pointer dereference)".to_string(),
            "read_memory" => "~100ns (kernel call overhead)".to_string(),
            "iterate_entities" => "~1ms for 64 entities".to_string(),
            _ => "< 1μs".to_string(),
        }
    }

    fn get_performance_notes(&self, function_name: &str) -> Vec<String> {
        match function_name {
            "get_entity" => vec![
                "Direct array access with bounds checking".to_string(),
                "Performance scales with entity validation complexity".to_string(),
            ],
            "read_memory" => vec![
                "Kernel driver call - has syscall overhead".to_string(),
                "Batch reads when possible to reduce calls".to_string(),
            ],
            "iterate_entities" => vec![
                "Linear iteration over active entities".to_string(),
                "Consider filtering early to reduce processing".to_string(),
            ],
            _ => vec!["General purpose function".to_string()],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::analyzer::{CrateAnalysis, ModuleAnalysis};
    use std::collections::HashMap;

    #[tokio::test]
    async fn test_cs2_enhancer_creation() {
        let config = DocConfig::default();
        let enhancer = CS2DocEnhancer::new(&config);
        assert_eq!(enhancer.config.workspace_root, PathBuf::from("."));
    }

    #[test]
    fn test_memory_layout_field_size_estimation() {
        let config = DocConfig::default();
        let enhancer = CS2DocEnhancer::new(&config);
        
        assert_eq!(enhancer.estimate_field_size("u32"), 4);
        assert_eq!(enhancer.estimate_field_size("u64"), 8);
        assert_eq!(enhancer.estimate_field_size("*const u8"), 8);
        assert_eq!(enhancer.estimate_field_size("Vec<u32>"), 24);
    }

    #[test]
    fn test_performance_metrics() {
        let config = DocConfig::default();
        let enhancer = CS2DocEnhancer::new(&config);
        
        assert!(enhancer.is_performance_critical("get_entity"));
        assert!(!enhancer.is_performance_critical("some_random_function"));
        
        assert_eq!(enhancer.estimate_time_complexity("get_entity"), "O(1)");
        assert_eq!(enhancer.estimate_time_complexity("iterate_entities"), "O(n)");
    }
}
