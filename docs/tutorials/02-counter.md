# Building a Counter App

In this tutorial, you'll build an interactive counter application that demonstrates state management and event handling in Revue.

## What You'll Learn

- Managing application state
- Handling keyboard events
- Using reactive signals
- Styling with borders and colors

## The Basic Counter

Let's start with a simple counter using basic state:

```rust
use revue::prelude::*;

struct Counter {
    count: i32,
}

impl Counter {
    fn new() -> Self {
        Self { count: 0 }
    }

    fn increment(&mut self) {
        self.count += 1;
    }

    fn decrement(&mut self) {
        self.count = self.count.saturating_sub(1);
    }
}

impl View for Counter {
    fn render(&self, ctx: &mut RenderContext) {
        vstack()
            .child(Text::new("Counter App").bold())
            .child(Text::new(format!("Count: {}", self.count)))
            .child(Text::muted("[+] Increment  [-] Decrement  [q] Quit"))
            .render(ctx);
    }
}

fn main() -> Result<()> {
    let mut app = App::builder().build();
    let counter = Counter::new();

    // The handler gets every event (keys, mouse, resize), the view and the
    // app. It returns whether to redraw; only `app.quit()` ends the app.
    app.run(counter, |event, counter, app| {
        let Event::Key(key) = event else {
            return false;
        };
        match key.key {
            Key::Char('q') | Key::Escape => {
                app.quit();
                false
            }
            Key::Char('+') | Key::Char('=') => {
                counter.increment();
                true
            }
            Key::Char('-') => {
                counter.decrement();
                true
            }
            _ => false,
        }
    })
}
```

## Adding Style

Let's make the counter look better with borders and colors:

```rust
impl View for Counter {
    fn render(&self, ctx: &mut RenderContext) {
        let count_display = Text::new(format!("{}", self.count))
            .fg(Color::CYAN);

        let content = vstack()
            .gap(1)
            .child(Text::new("Counter").bold())
            .child(count_display)
            .child(
                hstack().gap(2)
                    .child(Button::new("-"))
                    .child(Button::new("+"))
            );

        Border::rounded()
            .child(content)
            .title(" Counter App ")
            .render(ctx);
    }
}
```

## Using Reactive Signals

For more complex apps, use reactive signals. Values derived from a
signal follow it by themselves; the handler still returns `true` to redraw:

```rust
use revue::prelude::*;

// A Signal by itself is not a View, so wrap it in a view type that can render it.
struct ReactiveCounter {
    count: Signal<i32>,
    display: Computed<String>,
}

impl View for ReactiveCounter {
    fn render(&self, ctx: &mut RenderContext) {
        vstack()
            .child(Text::new(self.display.get()).bold())
            .child(Text::muted("[+/-] Change  [r] Reset  [q] Quit"))
            .render(ctx);
    }
}

fn main() -> Result<()> {
    let mut app = App::builder().build();

    // Create a reactive signal
    let count = signal(0i32);

    // Create a computed value that automatically updates
    let display = computed({
        let count = count.clone();
        move || format!("Count: {}", count.get())
    });

    // Create an effect for side effects. It runs while `_milestones` is
    // alive, here until `main` returns.
    let _milestones = effect({
        let count = count.clone();
        move || {
            let value = count.get();
            if value % 10 == 0 && value > 0 {
                announce(format!("Milestone: {}", value));
            }
        }
    });

    // Wrap the signal in a view so it can be passed to the runtime.
    let view = ReactiveCounter { count, display };

    app.run(view, |event, view, app| {
        let Event::Key(key) = event else {
            return false;
        };
        match key.key {
            Key::Char('q') | Key::Escape => {
                app.quit();
                false
            }
            Key::Char('+') | Key::Char('=') | Key::Up => {
                view.count.set(view.count.get() + 1);
                true
            }
            Key::Char('-') | Key::Down => {
                view.count.set((view.count.get() - 1).max(0));
                true
            }
            Key::Char('r') => {
                view.count.set(0); // Reset
                true
            }
            _ => false,
        }
    })
}
```

## Adding Multiple Counters

Extend the app to manage multiple counters:

```rust
struct MultiCounter {
    counters: Vec<i32>,
    selected: usize,
}

impl MultiCounter {
    fn new(count: usize) -> Self {
        Self {
            counters: vec![0; count],
            selected: 0,
        }
    }

    fn increment(&mut self) {
        self.counters[self.selected] += 1;
    }

    fn decrement(&mut self) {
        let val = &mut self.counters[self.selected];
        *val = val.saturating_sub(1);
    }

    fn next(&mut self) {
        self.selected = (self.selected + 1) % self.counters.len();
    }

    fn prev(&mut self) {
        self.selected = self.selected.checked_sub(1)
            .unwrap_or(self.counters.len() - 1);
    }
}

impl View for MultiCounter {
    fn render(&self, ctx: &mut RenderContext) {
        let mut row = hstack().gap(3);

        for (i, count) in self.counters.iter().enumerate() {
            let is_selected = i == self.selected;
            let counter_view = vstack()
                .child(Text::new(format!("Counter {}", i + 1)))
                .child(Text::new(format!("{}", count)).bold());

            let bordered = if is_selected {
                Border::rounded().child(counter_view).fg(Color::CYAN)
            } else {
                Border::rounded().child(counter_view)
            };

            row = row.child(bordered);
        }

        vstack()
            .child(Text::new("Multi-Counter").bold())
            .child(row)
            .child(Text::muted("[←/→] Select  [+/-] Change  [q] Quit"))
            .render(ctx);
    }
}
```

## Adding Animation

Make the counter more dynamic with animations:

```rust
use revue::prelude::*;

struct AnimatedCounter {
    count: i32,
    animation: Tween,
}

impl AnimatedCounter {
    fn new() -> Self {
        Self {
            count: 0,
            // Tween::new(from, to, duration) — Tween is not generic.
            animation: Tween::new(0.0, 1.0, std::time::Duration::from_millis(300)),
        }
    }

    fn increment(&mut self) {
        self.count += 1;
        // Tween has no `animate_to`; restart the tween to replay the animation.
        self.animation = Tween::new(0.0, 1.0, std::time::Duration::from_millis(300));
    }
}

impl View for AnimatedCounter {
    fn render(&self, ctx: &mut RenderContext) {
        // Note: `Tween::value(&mut self)` advances the animation and requires `&mut self`,
        // so sample it in your update/event handler and store the result rather than
        // calling it here inside `render(&self)`.
        vstack()
            .child(Text::new(format!("{}", self.count)).fg(Color::CYAN))
            .render(ctx);
    }
}
```

## Complete Example

`examples/counter.rs` is a fuller version of the reactive counter: a
`Signal<i32>` with two `Computed` values, a key list, and `q` to quit through
`app.run` and `app.quit()` as above. Run it with:

```bash
cargo run --example counter
```

### `run_with_handler`

`app.run_with_handler(view, |key_event, view| ..)` is a shorter form of `run`
that hands the handler only key events and the view. Its handler has no `app`,
so it cannot quit the app: returning `false` only skips the redraw, and only
Ctrl+C (or a termination signal) ends it. Use `app.run` when a key such as `q`
should quit.

## Exercises

1. **Step Counter**: Add a configurable step amount (increment by 1, 5, or 10)
2. **Counter History**: Track and display the last 5 values
3. **Target Counter**: Set a target value and show progress toward it
4. **Timer Counter**: Auto-increment the counter every second

## Next Steps

- [Todo App Tutorial](./03-todo.md) - Build a more complex application
- [State Management Guide](../guides/state.md) - Deep dive into reactive state
