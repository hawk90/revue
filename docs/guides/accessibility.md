# Accessibility Guide

Build inclusive terminal applications with Revue's accessibility features.

## Themes

### High Contrast Themes

```rust
use revue::style::{themes, BuiltinTheme};

// High contrast styling is provided as CSS modules
let dark_css = themes::high_contrast_dark::css();
let light_css = themes::high_contrast_light::css();

// The same CSS is also reachable through the BuiltinTheme enum
let dark_css = BuiltinTheme::HighContrastDark.css();

// Apply it to your app
App::builder().css(dark_css).build();
```

Both themes paint the focused widget in the theme's focus color, with the page
background as its text color (`*:focus`), so focus shows on every built-in
widget without extra classes. The pair meets WCAG AAA (7:1). Placeholder text
keeps a fixed gray the themes cannot change yet (#1826).

### Checking Theme Mode

```rust
use revue::utils::is_high_contrast;

if is_high_contrast() {
    // Use simpler visuals
    Border::new()
} else {
    Border::rounded()
}
```

## Reduced Motion

Respect user preferences for reduced motion:

```rust
use revue::prelude::*;

// Check preference
if prefers_reduced_motion() {
    // Skip animations
} else {
    // Animate normally
}

// Set preference programmatically
set_reduced_motion(true);
```

### What stops

With reduced motion on, nothing built in moves:

| Motion | With reduced motion |
|---|---|
| CSS transitions | the property takes its final value |
| Keyframe animations (`KeyframeAnimation`, groups, stagger) | complete at once: fill `Forwards`/`Both` holds the last keyframe, otherwise the frame an iteration starts on |
| `Tween`, `Animation` | the value it would end on (`Animations::pulse` rests at its start) |
| `utils::animation`: `AnimatedValue`, `Spring` | the target |
| `utils::animation::Sequence` | a one-shot one its last step's target; a repeating one (`pulse`, `blink`) its first step's target |
| `widget::Transition` | shown or hidden at once |
| Spinner, AiStream thinking glyph | the first frame |
| Pulsing StatusIndicator, AiStream cursor | always shown |
| Skeleton, animated GradientBox | drawn still |
| AiStream typing | the whole text at once |
| Presentation slide change | the new slide in place |

Motion already running stops on the next frame drawn. The setting is one
process-wide value; changing it does not redraw by itself, so the change
shows on the app's next render. `Timer` and `Ticker` are clocks, not motion,
and keep counting; countdowns and expiring notifications are unaffected.

The style module also has helpers for your own animations:

```rust
use revue::style::{should_skip_animation, effective_duration};

// Returns true if animations should be skipped
if should_skip_animation() { }

// Returns Duration::ZERO when reduced motion is preferred
let duration = effective_duration(Duration::from_millis(300));
```

## Focus Indicators

### Focus Styles

```rust
use revue::widget::FocusStyle;

// Focus ring appearance is described by the FocusStyle enum
// (Solid, Double, Dotted, Bold, Rounded, Ascii). These variants are applied
// when drawing a focus ring (see "Drawing Focus Rings" below), not
// through a per-widget builder method.
let style = FocusStyle::Double;
```

### Drawing Focus Rings

```rust
fn render(&self, ctx: &mut RenderContext) {
    // Apply a default focus ring (Rounded + Cyan) around the full area
    ctx.apply_default_focus(self.is_focused);

    // Or use a specific style — coordinates are relative (0,0 = area top-left)
    if self.is_focused {
        ctx.draw_focus_ring(0, 0, ctx.width(), ctx.height(), Color::CYAN, FocusStyle::Rounded);
    }
}
```

## Announcements

revue does not talk to screen readers. A terminal app has no window of its
own: the terminal emulator owns the accessibility tree, and a screen reader
reads the terminal's text. So what an app wants announced has to be text on
the screen, where the screen reader reads it. revue keeps announcements in a
queue; the app takes them and shows them, in a status line for example.

(`revue::a11y`'s screen reader backend, which sent announcements to
VoiceOver, Narrator or speech-dispatcher, is deprecated since 3.17.0: see
[#937](https://github.com/hawk90/revue/issues/937).)

### Basic Announcements

```rust
use revue::utils::{announce, announce_now};

// Queue a polite announcement (status updates, info)
announce("Item selected");

// Queue an assertive one (errors, alerts)
announce_now("Error: Invalid input");
```

### Widget-Specific Helpers

```rust
use revue::utils::*;

// Button clicked
announce_button_clicked("Submit");

// Checkbox changed
announce_checkbox_changed("Dark mode", true);

// List selection
announce_list_selection("Settings", 2, 10);

// Tab changed
announce_tab_changed("General", 0, 3);

// Success/error
announce_success("File saved");
announce_error("Failed to connect");

// Dialogs
announce_dialog_opened("Confirm deletion");
announce_dialog_closed();
```

### Retrieving Announcements

`take_announcements` empties the queue and returns what was in it, oldest
first. Each `Announcement` has its `message` and `priority`:

```rust
use revue::utils::{has_announcements, take_announcements, Priority};

if has_announcements() {
    for announcement in take_announcements() {
        // Show it where the screen reader reads the terminal's text
        let urgent = announcement.priority == Priority::Assertive;
        self.status_line.set(announcement.message, urgent);
    }
}
```

## Focus Management

### Focus Traps

An open `Modal` holds the app's Tab ring: Tab, Shift+Tab and clicks only give focus to controls in its body, and a modal with none takes focus off what is behind it. A custom overlay gets the same by returning `WidgetMeta` with `.focus_scope(true)` while it is open.

For widgets that track focus with their own `FocusManager`, keep focus within a modal or dialog:

```rust
use revue::event::{FocusTrap, FocusManager};

let mut fm = FocusManager::new();

// Trap focus within a modal identified by its widget id
let mut trap = FocusTrap::new(modal_id)
    .with_children(&[input_id, ok_button_id, cancel_button_id]);

trap.activate(&mut fm);   // Focus is now confined to the modal
render_modal();
trap.deactivate(&mut fm); // Release the trap
```

### Nested Traps

```rust
use revue::event::FocusManager;

let mut fm = FocusManager::new();

// First modal
fm.push_trap(first_modal_id, &first_modal_children);
// Second modal (nested)
fm.push_trap(second_modal_id, &second_modal_children);

// Close second modal
fm.pop_trap();

// Close first modal
fm.pop_trap();
```

### Focus Restoration

`pop_trap` restores the focus that `push_trap` saved.
`release_trap_and_restore` is the pair of `trap_focus`, not of `push_trap`.

```rust
// Save current focus and trap within the modal
fm.push_trap(modal_id, &modal_children);

// ... modal interaction

// Restore focus to the previously focused element
fm.pop_trap();
```

## Keyboard Navigation

### Standard Keys

Support standard navigation patterns:

```rust
fn handle_key(&mut self, key: &Key) -> bool {
    match key {
        // Arrow keys for navigation
        Key::Up | Key::Char('k') => self.move_up(),
        Key::Down | Key::Char('j') => self.move_down(),

        // Tab for focus cycling
        Key::Tab => self.focus_next(),
        Key::BackTab => self.focus_prev(),

        // Enter for activation
        Key::Enter | Key::Char(' ') => self.activate(),

        // Escape for cancel/close
        Key::Escape => self.cancel(),

        _ => return false,
    }
    true
}
```

### Skip Links

For complex layouts:

```rust
fn handle_key(&mut self, event: &KeyEvent) -> bool {
    match event.key {
        // Skip to main content
        Key::Char('m') if event.ctrl => {
            self.focus_main_content();
            true
        }
        // Skip to navigation
        Key::Char('n') if event.ctrl => {
            self.focus_navigation();
            true
        }
        _ => false,
    }
}
```

## Color Accessibility

### Contrast Checking

Pick a readable foreground color for a given background:

```rust
use revue::utils::contrast_color;

// Returns black or white — whichever contrasts better with the input
let fg = contrast_color(bg_color);
text.fg(fg).bg(bg_color)
// Aim for WCAG AA (4.5:1 normal text, 3:1 large text) or
// AAA (7:1 normal text, 4.5:1 large text) contrast.
```

### Color Independence

Don't rely solely on color:

```rust
// Bad: Color only
if error {
    text.fg(Color::RED)
} else {
    text.fg(Color::GREEN)
}

// Good: Color + symbol
if error {
    Text::new(format!("✗ {message}")).fg(Color::RED)
} else {
    Text::new(format!("✓ {message}")).fg(Color::GREEN)
}
```

## Testing Accessibility

### Automated Checks

```rust
#[test]
fn test_focus_management() {
    // `on_key` passes the keys to the view, which moves its own focus
    let mut app = TestApp::new(MyApp::new())
        .on_key(|event, view| view.handle_key(&event.key));
    let mut pilot = Pilot::new(&mut app);

    // Tab moves forward through the focusable elements
    pilot.press_tab();
    pilot.press_tab();
    pilot.assert_contains("> Cancel");

    // Shift+Tab (backtab) moves backward
    pilot.press_backtab();
    pilot.assert_contains("> OK");
}

#[test]
fn test_announcements() {
    // Enter presses the view's "Submit" button, which calls
    // announce_button_clicked("Submit")
    let mut app = TestApp::new(MyApp::new())
        .on_key(|event, view| view.handle_key(&event.key));
    let mut pilot = Pilot::new(&mut app);

    pilot.press_key(Key::Enter);

    let messages: Vec<String> = take_announcements()
        .into_iter()
        .map(|announcement| announcement.message)
        .collect();
    assert!(messages.contains(&"Submit activated".to_string()));
}
```

## Best Practices

### 1. Always Support Keyboard

Every interactive element must be keyboard accessible:

```rust
impl Interactive for MyWidget {
    fn handle_key(&mut self, event: &KeyEvent) -> EventResult {
        match event.key {
            Key::Enter | Key::Char(' ') => {
                self.activate();
                EventResult::Consumed
            }
            _ => EventResult::Ignored,
        }
    }
}
```

### 2. Provide Text Alternatives

```rust
// An icon with its label: `icon()` takes a single char
Button::new("Search").icon('🔍')

// When it is pressed, queue "Search activated" for the app to show
announce_button_clicked("Search");
```

### 3. Maintain Focus Context

```rust
// When showing a dialog, trap focus within it
let mut trap = FocusTrap::new(dialog_id).with_children(&dialog_children);
trap.activate(&mut fm);
show_dialog();

// When hiding, release the trap to restore focus
trap.deactivate(&mut fm);
```

### 4. Test with Screen Readers

Common screen readers:
- **macOS**: VoiceOver (Cmd+F5)
- **Windows**: NVDA (free), JAWS
- **Linux**: Orca

### 5. Document Keyboard Shortcuts

Show available shortcuts:

```rust
// Help text
Text::muted("[↑↓] Navigate  [Enter] Select  [Esc] Cancel")
```
