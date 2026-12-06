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
