/// Input Handling Demo - Comprehensive Input Processing Example
/// 
/// This example demonstrates input handling techniques for CS2 tool enhancements:
/// - Keyboard input detection and state management
/// - Mouse input processing and coordinate handling
/// - Hotkey system implementation
/// - Input state persistence and debouncing
/// - Performance optimization for input processing

use std::collections::{HashMap, VecDeque};
use std::time::{Duration, Instant};

use anyhow::Result;
use imgui::{Ui, Key, MouseButton, Condition};
use overlay::UnicodeTextRenderer;
use utils_state::StateRegistry;

/// Comprehensive demonstration of input handling techniques
pub struct InputHandlingDemo {
    enabled: bool,
    input_state: InputState,
    hotkeys: HashMap<HotkeyDefinition, HotkeyAction>,
    display_mode: InputDisplayMode,
    demo_position: [f32; 2],
    demo_scale: f32,
    demo_color_index: usize,
    input_history: VecDeque<InputEvent>,
    max_history_size: usize,
}

#[derive(Debug, Clone)]
struct InputState {
    pressed_keys: HashMap<Key, KeyState>,
    mouse_position: [f32; 2],
    mouse_buttons: HashMap<MouseButton, ButtonState>,
    modifier_keys: ModifierKeys,
    frame_count: u64,
}

#[derive(Debug, Clone)]
struct KeyState {
    pressed: bool,
    press_time: Instant,
    press_count: u32,
}

#[derive(Debug, Clone)]
struct ButtonState {
    pressed: bool,
    press_position: [f32; 2],
    drag_delta: [f32; 2],
}

#[derive(Debug, Clone)]
struct ModifierKeys {
    ctrl: bool,
    shift: bool,
    alt: bool,
}

#[derive(Debug, Clone, Hash, Eq, PartialEq)]
struct HotkeyDefinition {
    key: Key,
    ctrl: bool,
    shift: bool,
    alt: bool,
}

#[derive(Debug, Clone)]
enum HotkeyAction {
    ToggleDemo,
    ResetPosition,
    ChangeDisplayMode,
    ScaleUp,
    ScaleDown,
    CycleColor,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum InputDisplayMode {
    Combined,
    KeyboardOnly,
    MouseOnly,
    HotkeyTester,
}

#[derive(Debug, Clone)]
struct InputEvent {
    timestamp: Instant,
    event_type: InputEventType,
    description: String,
}

#[derive(Debug, Clone)]
enum InputEventType {
    KeyPress,
    KeyRelease,
    MousePress,
    MouseRelease,
    Hotkey,
}

impl InputHandlingDemo {
    pub fn new() -> Self {
        let mut demo = Self {
            enabled: true,
            input_state: InputState::new(),
            hotkeys: HashMap::new(),
            display_mode: InputDisplayMode::Combined,
            demo_position: [100.0, 100.0],
            demo_scale: 1.0,
            demo_color_index: 0,
            input_history: VecDeque::new(),
            max_history_size: 20,
        };
        
        demo.setup_default_hotkeys();
        demo
    }
    
    /// Main update function - processes all input and updates state
    pub fn update(&mut self, ui: &Ui) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        
        self.update_input_state(ui);
        self.process_hotkeys(ui);
        Ok(())
    }
    
    /// Main rendering function
    pub fn render(&mut self, ui: &Ui, _states: &StateRegistry, _unicode_text: &UnicodeTextRenderer) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }
        
        self.render_control_window(ui);
        
        match self.display_mode {
            InputDisplayMode::Combined => self.render_combined_window(ui),
            InputDisplayMode::KeyboardOnly => self.render_keyboard_window(ui),
            InputDisplayMode::MouseOnly => self.render_mouse_window(ui),
            InputDisplayMode::HotkeyTester => self.render_hotkey_tester_window(ui),
        }
        
        self.render_interactive_elements(ui);
        Ok(())
    }
    
    /// Update input state tracking
    fn update_input_state(&mut self, ui: &Ui) {
        let io = ui.io();
        
        // Update mouse state
        self.input_state.mouse_position = io.mouse_pos;
        
        // Update modifier keys
        self.input_state.modifier_keys = ModifierKeys {
            ctrl: io.key_ctrl,
            shift: io.key_shift,
            alt: io.key_alt,
        };
        
        // Check important keys
        let keys_to_check = [
            Key::F1, Key::F2, Key::F3, Key::F4, Key::Space,
            Key::W, Key::A, Key::S, Key::D, Key::Tab, Key::Enter,
        ];
        
        for &key in &keys_to_check {
            self.check_key_state(ui, key);
        }
        
        // Check mouse buttons
        self.check_mouse_button_state(ui, MouseButton::Left);
        self.check_mouse_button_state(ui, MouseButton::Right);
        
        self.input_state.frame_count += 1;
    }
    
    /// Check individual key state and track changes
    fn check_key_state(&mut self, ui: &Ui, key: Key) {
        let was_just_pressed = ui.is_key_pressed(key, false);
        let was_just_released = ui.is_key_released(key);
        
        let key_state = self.input_state.pressed_keys.entry(key).or_insert_with(|| KeyState {
            pressed: false,
            press_time: Instant::now(),
            press_count: 0,
        });
        
        if was_just_pressed && !key_state.pressed {
            key_state.pressed = true;
            key_state.press_time = Instant::now();
            key_state.press_count += 1;
            
            self.add_input_event(InputEventType::KeyPress, format!("Key pressed: {:?}", key));
        }
        
        if was_just_released && key_state.pressed {
            key_state.pressed = false;
            let hold_duration = key_state.press_time.elapsed();
            self.add_input_event(InputEventType::KeyRelease, 
                               format!("Key released: {:?} (held {:.2}s)", key, hold_duration.as_secs_f32()));
        }
    }
    
    /// Check mouse button state
    fn check_mouse_button_state(&mut self, ui: &Ui, button: MouseButton) {
        let was_just_pressed = ui.is_mouse_clicked(button);
        let was_just_released = ui.is_mouse_released(button);
        
        let button_state = self.input_state.mouse_buttons.entry(button).or_insert_with(|| ButtonState {
            pressed: false,
            press_position: [0.0, 0.0],
            drag_delta: [0.0, 0.0],
        });
        
        if was_just_pressed {
            button_state.pressed = true;
            button_state.press_position = self.input_state.mouse_position;
            self.add_input_event(InputEventType::MousePress, 
                               format!("Mouse {:?} pressed at ({:.0}, {:.0})", 
                                      button, button_state.press_position[0], button_state.press_position[1]));
        }
        
        if was_just_released {
            button_state.pressed = false;
            self.add_input_event(InputEventType::MouseRelease, format!("Mouse {:?} released", button));
        }
    }
    
    /// Process registered hotkeys
    fn process_hotkeys(&mut self, ui: &Ui) {
        for (hotkey_def, action) in self.hotkeys.clone().iter() {
            if self.is_hotkey_pressed(ui, hotkey_def) {
                self.execute_hotkey_action(action.clone());
                self.add_input_event(InputEventType::Hotkey, format!("Hotkey: {:?}", action));
            }
        }
    }
    
    /// Check if a specific hotkey combination is pressed
    fn is_hotkey_pressed(&self, ui: &Ui, hotkey: &HotkeyDefinition) -> bool {
        let modifiers_match = 
            self.input_state.modifier_keys.ctrl == hotkey.ctrl &&
            self.input_state.modifier_keys.shift == hotkey.shift &&
            self.input_state.modifier_keys.alt == hotkey.alt;
        
        modifiers_match && ui.is_key_pressed(hotkey.key, false)
    }
    
    /// Execute a hotkey action
    fn execute_hotkey_action(&mut self, action: HotkeyAction) {
        match action {
            HotkeyAction::ToggleDemo => self.enabled = !self.enabled,
            HotkeyAction::ResetPosition => {
                self.demo_position = [100.0, 100.0];
                self.demo_scale = 1.0;
            },
            HotkeyAction::ChangeDisplayMode => {
                self.display_mode = match self.display_mode {
                    InputDisplayMode::Combined => InputDisplayMode::KeyboardOnly,
                    InputDisplayMode::KeyboardOnly => InputDisplayMode::MouseOnly,
                    InputDisplayMode::MouseOnly => InputDisplayMode::HotkeyTester,
                    InputDisplayMode::HotkeyTester => InputDisplayMode::Combined,
                };
            },
            HotkeyAction::ScaleUp => self.demo_scale = (self.demo_scale * 1.2).min(3.0),
            HotkeyAction::ScaleDown => self.demo_scale = (self.demo_scale / 1.2).max(0.3),
            HotkeyAction::CycleColor => self.demo_color_index = (self.demo_color_index + 1) % 6,
        }
    }
    
    /// Add an input event to the history
    fn add_input_event(&mut self, event_type: InputEventType, description: String) {
        let event = InputEvent {
            timestamp: Instant::now(),
            event_type,
            description,
        };
        
        self.input_history.push_back(event);
        while self.input_history.len() > self.max_history_size {
            self.input_history.pop_front();
        }
    }
    
    /// Setup default hotkey bindings
    fn setup_default_hotkeys(&mut self) {
        self.hotkeys.insert(
            HotkeyDefinition { key: Key::F1, ctrl: false, shift: false, alt: false },
            HotkeyAction::ToggleDemo,
        );
        self.hotkeys.insert(
            HotkeyDefinition { key: Key::R, ctrl: true, shift: false, alt: false },
            HotkeyAction::ResetPosition,
        );
        self.hotkeys.insert(
            HotkeyDefinition { key: Key::Tab, ctrl: false, shift: false, alt: false },
            HotkeyAction::ChangeDisplayMode,
        );
        self.hotkeys.insert(
            HotkeyDefinition { key: Key::Equal, ctrl: false, shift: false, alt: false },
            HotkeyAction::ScaleUp,
        );
        self.hotkeys.insert(
            HotkeyDefinition { key: Key::Minus, ctrl: false, shift: false, alt: false },
            HotkeyAction::ScaleDown,
        );
        self.hotkeys.insert(
            HotkeyDefinition { key: Key::Space, ctrl: false, shift: false, alt: false },
            HotkeyAction::CycleColor,
        );
    }
    
    /// Render the main control window
    fn render_control_window(&mut self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Input Handling Demo")
            .size([280.0, 200.0], Condition::FirstUseEver)
            .position([10.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("⌨️ Input Processing Demo");
            ui.separator();
            
            // Display mode selection
            if ui.radio_button("Combined", self.display_mode == InputDisplayMode::Combined) {
                self.display_mode = InputDisplayMode::Combined;
            }
            if ui.radio_button("Keyboard Only", self.display_mode == InputDisplayMode::KeyboardOnly) {
                self.display_mode = InputDisplayMode::KeyboardOnly;
            }
            if ui.radio_button("Mouse Only", self.display_mode == InputDisplayMode::MouseOnly) {
                self.display_mode = InputDisplayMode::MouseOnly;
            }
            if ui.radio_button("Hotkey Tester", self.display_mode == InputDisplayMode::HotkeyTester) {
                self.display_mode = InputDisplayMode::HotkeyTester;
            }
            
            ui.separator();
            ui.checkbox("Enabled", &mut self.enabled);
            ui.text(&format!("Frame: {}", self.input_state.frame_count));
        }
    }
    
    /// Render combined input information
    fn render_combined_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Combined Input")
            .size([400.0, 350.0], Condition::FirstUseEver)
            .position([300.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("🎮 Combined Input State");
            ui.separator();
            
            // Quick overview
            let pressed_keys = self.input_state.pressed_keys.values().filter(|s| s.pressed).count();
            let pressed_buttons = self.input_state.mouse_buttons.values().filter(|s| s.pressed).count();
            
            ui.text(&format!("Active Keys: {}", pressed_keys));
            ui.text(&format!("Active Mouse Buttons: {}", pressed_buttons));
            ui.text(&format!("Mouse: ({:.0}, {:.0})", 
                           self.input_state.mouse_position[0], 
                           self.input_state.mouse_position[1]));
            
            ui.separator();
            ui.text("Modifiers:");
            ui.text_colored(if self.input_state.modifier_keys.ctrl { [0.0, 1.0, 0.0, 1.0] } else { [0.5, 0.5, 0.5, 1.0] }, "Ctrl");
            ui.same_line();
            ui.text_colored(if self.input_state.modifier_keys.shift { [0.0, 1.0, 0.0, 1.0] } else { [0.5, 0.5, 0.5, 1.0] }, "Shift");
            ui.same_line();
            ui.text_colored(if self.input_state.modifier_keys.alt { [0.0, 1.0, 0.0, 1.0] } else { [0.5, 0.5, 0.5, 1.0] }, "Alt");
            
            ui.separator();
            ui.text("Recent Events:");
            for event in self.input_history.iter().rev().take(5) {
                let age = event.timestamp.elapsed().as_secs_f32();
                let color = if age < 1.0 { [1.0, 1.0, 1.0, 1.0] } else { [0.7, 0.7, 0.7, 1.0] };
                ui.text_colored(color, &format!("{:.1}s: {}", age, event.description));
            }
        }
    }
    
    /// Render keyboard-specific information
    fn render_keyboard_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Keyboard Input")
            .size([350.0, 250.0], Condition::FirstUseEver)
            .position([300.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("⌨️ Keyboard State");
            ui.separator();
            
            ui.text("Currently Pressed:");
            let mut any_pressed = false;
            for (key, state) in &self.input_state.pressed_keys {
                if state.pressed {
                    let hold_time = state.press_time.elapsed().as_secs_f32();
                    ui.bullet_text(&format!("{:?} ({:.1}s)", key, hold_time));
                    any_pressed = true;
                }
            }
            
            if !any_pressed {
                ui.text_colored([0.7, 0.7, 0.7, 1.0], "No keys pressed");
            }
            
            ui.separator();
            ui.text("Press Statistics:");
            for (key, state) in &self.input_state.pressed_keys {
                if state.press_count > 0 {
                    ui.text(&format!("{:?}: {}", key, state.press_count));
                }
            }
        }
    }
    
    /// Render mouse-specific information
    fn render_mouse_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Mouse Input")
            .size([350.0, 200.0], Condition::FirstUseEver)
            .position([300.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("🖱️ Mouse State");
            ui.separator();
            
            ui.text(&format!("Position: ({:.0}, {:.0})", 
                           self.input_state.mouse_position[0], 
                           self.input_state.mouse_position[1]));
            
            ui.separator();
            ui.text("Mouse Buttons:");
            for (button, state) in &self.input_state.mouse_buttons {
                let color = if state.pressed { [0.0, 1.0, 0.0, 1.0] } else { [0.7, 0.7, 0.7, 1.0] };
                ui.text_colored(color, &format!("{:?}", button));
            }
        }
    }
    
    /// Render hotkey tester
    fn render_hotkey_tester_window(&self, ui: &Ui) {
        if let Some(_window) = ui
            .window("Hotkey Tester")
            .size([400.0, 300.0], Condition::FirstUseEver)
            .position([300.0, 10.0], Condition::FirstUseEver)
            .begin()
        {
            ui.text("🔥 Hotkey Tester");
            ui.separator();
            
            for (hotkey_def, action) in &self.hotkeys {
                let mut combo_text = String::new();
                if hotkey_def.ctrl { combo_text.push_str("Ctrl+"); }
                if hotkey_def.shift { combo_text.push_str("Shift+"); }
                if hotkey_def.alt { combo_text.push_str("Alt+"); }
                combo_text.push_str(&format!("{:?}", hotkey_def.key));
                
                ui.text(&format!("{}: {:?}", combo_text, action));
            }
            
            ui.separator();
            ui.text("Instructions:");
            ui.bullet_text("F1: Toggle demo");
            ui.bullet_text("Ctrl+R: Reset position");
            ui.bullet_text("Tab: Change display mode");
            ui.bullet_text("+/-: Scale up/down");
            ui.bullet_text("Space: Cycle color");
        }
    }
    
    /// Render interactive demo elements
    fn render_interactive_elements(&self, ui: &Ui) {
        let draw_list = ui.get_window_draw_list();
        
        let colors = [
            [1.0, 0.0, 0.0, 0.8], [0.0, 1.0, 0.0, 0.8], [0.0, 0.0, 1.0, 0.8],
            [1.0, 1.0, 0.0, 0.8], [1.0, 0.0, 1.0, 0.8], [0.0, 1.0, 1.0, 0.8],
        ];
        
        let color = colors[self.demo_color_index % colors.len()];
        let size = 40.0 * self.demo_scale;
        
        // Draw interactive rectangle
        draw_list
            .add_rect_filled(
                self.demo_position,
                [self.demo_position[0] + size, self.demo_position[1] + size],
                color,
            )
            .build();
        
        // Draw border
        draw_list
            .add_rect(
                self.demo_position,
                [self.demo_position[0] + size, self.demo_position[1] + size],
                [1.0, 1.0, 1.0, 1.0],
            )
            .thickness(2.0)
            .build();
    }
}

impl InputState {
    fn new() -> Self {
        Self {
            pressed_keys: HashMap::new(),
            mouse_position: [0.0, 0.0],
            mouse_buttons: HashMap::new(),
            modifier_keys: ModifierKeys { ctrl: false, shift: false, alt: false },
            frame_count: 0,
        }
    }
}

impl Default for InputHandlingDemo {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_input_handling_demo_creation() {
        let demo = InputHandlingDemo::new();
        assert!(demo.enabled);
        assert_eq!(demo.display_mode, InputDisplayMode::Combined);
    }

    #[test]
    fn test_hotkey_definition_equality() {
        let hotkey1 = HotkeyDefinition { key: Key::F1, ctrl: true, shift: false, alt: false };
        let hotkey2 = HotkeyDefinition { key: Key::F1, ctrl: true, shift: false, alt: false };
        assert_eq!(hotkey1, hotkey2);
    }
}