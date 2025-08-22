# Valthrun-CS2 Boilerplate Examples

This directory contains complete, working examples demonstrating how to use the Valthrun-CS2 boilerplate framework. Each example is a standalone implementation showcasing different aspects of the enhancement system.

## Examples Overview

### 🎯 **basic_player_counter.rs**
A simple enhancement that counts and displays players in the game. Perfect for understanding:
- Basic enhancement structure
- Game state access patterns
- Simple overlay rendering
- Settings integration

### 🎨 **overlay_rendering_examples.rs**
Comprehensive demonstration of ImGui overlay rendering techniques:
- Text rendering with custom colors and fonts
- Shape drawing (rectangles, circles, lines)
- Window creation and management
- Draw list operations for advanced graphics

### 📊 **entity_iteration_demo.rs**
Shows how to safely iterate through game entities and access their data:
- Entity list traversal
- Type-safe entity access
- Memory reading patterns
- Error handling for invalid entities

### ⌨️ **input_handling_demo.rs**
Demonstrates input handling and user interaction:
- Keyboard input detection
- Mouse input processing
- Input state management
- Hotkey implementation

## How to Use These Examples

### Method 1: Copy to Your Project
1. Copy the example file to `controller/src/enhancements/`
2. Add the module to `controller/src/enhancements/mod.rs`
3. Register it in your main application
4. Build and run

### Method 2: Study and Adapt
1. Open the example file
2. Read the implementation and comments
3. Adapt the patterns to your own enhancement
4. Use the techniques in your custom code

## Integration Example

To add an example to your application:

```rust
// In controller/src/enhancements/mod.rs
pub mod basic_player_counter;
pub use basic_player_counter::*;

// In controller/src/main.rs
enhancements: vec![
    Rc::new(RefCell::new(ExampleEnhancement::new())),
    Rc::new(RefCell::new(BasicPlayerCounter::new())), // Add this line
    Rc::new(RefCell::new(TemplateEnhancement::new())),
],
```

## Building and Testing

All examples are designed to compile successfully with the current boilerplate:

```bash
# Test compilation
cargo check --workspace

# Build examples (they integrate with controller)
cargo build -p controller

# Run with examples
cargo run -p controller
```

## Learning Path

We recommend studying the examples in this order:

1. **basic_player_counter.rs** - Start here to understand the basics
2. **entity_iteration_demo.rs** - Learn game state access patterns  
3. **overlay_rendering_examples.rs** - Master overlay rendering
4. **input_handling_demo.rs** - Add user interaction

Each example builds upon concepts from the previous ones, providing a structured learning experience.

## Contributing Examples

When adding new examples:

1. Ensure they compile successfully
2. Include comprehensive comments explaining each feature
3. Follow the existing code style and patterns
4. Update this README with a description
5. Test with the main application

## Common Patterns

All examples demonstrate these important patterns:

- **Rate limiting**: Avoid excessive processing by limiting update frequency
- **Error handling**: Proper use of `anyhow::Result` for safe operations
- **Memory safety**: Safe access to game memory through the provided APIs
- **Performance**: Efficient rendering and state management
- **Modularity**: Clean separation of concerns and reusable code

## Support

If you have questions about these examples:

1. Check the main documentation in `docs/`
2. Look at the inline comments in each example
3. Study the `ExampleEnhancement` and `TemplateEnhancement` in the controller
4. Join the Discord community for help

Happy coding! 🚀