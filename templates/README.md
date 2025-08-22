# Valthrun-CS2 Boilerplate Templates

This directory contains ready-to-use templates for creating new components in the Valthrun-CS2 boilerplate. These templates provide a solid foundation with proper structure, documentation, and best practices already implemented.

## Available Templates

### 🚀 **enhancement_template.rs**
A complete, standalone enhancement template that you can copy and modify for your own features. Includes:
- Full Enhancement trait implementation
- Comprehensive TODO comments and guidance
- Settings integration examples
- Input handling patterns
- Overlay rendering examples
- Debug window implementation
- Error handling best practices
- Performance optimization techniques

### ⚙️ **settings_template.rs**
Template for creating custom settings structures that integrate with the application configuration system. Features:
- Serializable settings structure
- Default value implementations
- Validation patterns
- Type-safe configuration options
- Integration with CustomSettings
- Documentation examples

## How to Use Templates

### Method 1: Copy and Rename
1. Copy the template file to your target location
2. Rename the file to match your feature name
3. Replace all placeholder names and TODO comments
4. Implement your specific functionality
5. Add to your application as needed

### Method 2: Use as Reference
1. Open the template file alongside your new file
2. Copy relevant sections as needed
3. Adapt the patterns to your specific use case
4. Maintain the same structure and best practices

## Integration Examples

### Adding a New Enhancement

```rust
// 1. Copy templates/enhancement_template.rs to controller/src/enhancements/my_feature.rs
// 2. Rename MyEnhancementTemplate to MyFeature
// 3. Add to controller/src/enhancements/mod.rs:

pub mod my_feature;
pub use my_feature::*;

// 4. Register in main application (controller/src/main.rs):
enhancements: vec![
    Rc::new(RefCell::new(ExampleEnhancement::new())),
    Rc::new(RefCell::new(MyFeature::new())), // Add this line
    Rc::new(RefCell::new(TemplateEnhancement::new())),
],
```

### Adding Custom Settings

```rust
// 1. Copy templates/settings_template.rs content to controller/src/settings/config.rs
// 2. Add to CustomSettings struct:

#[derive(Default, Deserialize, Serialize)]
pub struct CustomSettings {
    // Existing settings...
    
    #[serde(default)]
    pub my_feature_settings: MyFeatureSettings, // Add this
}
```

## Template Structure

All templates follow these principles:

### 📋 **Comprehensive Documentation**
- Detailed rustdoc comments explaining purpose and usage
- Inline TODO comments guiding implementation
- Examples showing common patterns
- Performance and safety considerations

### 🏗️ **Proper Architecture**
- Clean separation of concerns
- Consistent error handling with `anyhow::Result`
- Rate limiting and performance optimization
- Memory safety patterns

### 🔧 **Integration Ready**
- Compatible with existing framework components
- Proper trait implementations
- Settings integration
- Input handling support

### 🎨 **User Interface**
- ImGui-based settings panels
- Debug window implementations
- Overlay rendering examples
- Input feedback patterns

## Best Practices

When using these templates:

### ✅ **Do:**
- Read all TODO comments carefully
- Maintain the existing error handling patterns
- Follow the established naming conventions
- Test your implementation thoroughly
- Add appropriate documentation

### ❌ **Don't:**
- Remove safety checks or error handling
- Ignore performance considerations
- Skip the settings integration
- Forget to update module exports
- Leave TODO comments in production code

## Template Customization

### Common Modifications:

1. **Change Update Frequency**
   ```rust
   // In your enhancement:
   self.update_interval = Duration::from_millis(100); // 10 FPS
   ```

2. **Add Custom Input Handling**
   ```rust
   // In update() method:
   if ctx.input.is_key_pressed(imgui::Key::F5, false) {
       self.my_custom_action();
   }
   ```

3. **Customize Overlay Rendering**
   ```rust
   // In render() method:
   let draw_list = ui.get_window_draw_list();
   draw_list.add_text([100.0, 100.0], [1.0, 1.0, 1.0, 1.0], "My Text");
   ```

4. **Add Settings Validation**
   ```rust
   // In settings structure:
   pub fn validate(&self) -> Result<()> {
       if self.my_value < 0.0 {
           anyhow::bail!("Value must be positive");
       }
       Ok(())
   }
   ```

## Testing Your Templates

Before using a template in production:

1. **Compilation Check**
   ```bash
   cargo check -p controller
   ```

2. **Integration Test**
   ```bash
   cargo build --release
   ```

3. **Runtime Verification**
   - Test with the main application
   - Verify settings save/load correctly
   - Check input handling works as expected
   - Ensure overlay renders properly

## Contributing New Templates

When creating new templates:

1. Follow the existing template structure
2. Include comprehensive TODO guidance
3. Add usage examples and documentation
4. Test with the main application
5. Update this README with template description
6. Ensure compilation success

## Support

If you encounter issues with templates:

1. Check the comprehensive examples in `examples/`
2. Review the main documentation in `docs/`
3. Look at existing implementations in `controller/src/enhancements/`
4. Join the Discord community for help

Remember: These templates are designed to save you time while maintaining code quality and best practices. Take advantage of the guidance they provide! 🚀