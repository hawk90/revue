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
