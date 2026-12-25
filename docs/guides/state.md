# State Management Guide

Revue provides reactive state primitives inspired by Vue.js and SolidJS.

## Signals

Signals are reactive values that automatically track dependencies.

### Creating Signals

```rust
use revue::prelude::*;

// Create a signal with initial value
let count = signal(0);

// Read the value
let current = count.get();  // 0

// Set a new value
count.set(5);

// Update with a function
count.update(|v| *v += 1);
```

### Signals are Thread-Safe

Signals use `Arc<RwLock<T>>` internally, making them safe to share across threads:

```rust
let count = signal(0);
let count_clone = count.clone();

std::thread::spawn(move || {
    count_clone.set(42);
});
```

Computed values and effects track their signals on the thread that created
them. A set on another thread reaches them there: the app applies it on its
next frame, `flush()` applies it at once, and reading a computed value
applies it first. `subscribe` callbacks run on the thread that sets the
signal.

## Computed Values

Computed values derive from other signals and automatically update:

```rust
let count = signal(0);
let doubled = computed({
    let count = count.clone(); // signals are cheap handles: clone one per closure
    move || count.get() * 2
});

count.set(5);
assert_eq!(doubled.get(), 10);
```

Computed values are lazy - they only recalculate when accessed. A computed
value is itself a dependency: an effect or another computed that reads it
follows its inputs, through any number of steps.

## Effects

Effects run side effects when dependencies change:

```rust
let count = signal(0);

// Keep the handle: an effect stops when it is dropped
let _logger = effect({
    let count = count.clone();
    move || println!("Count changed to: {}", count.get())
});

count.set(1); // Prints: "Count changed to: 1"
count.set(2); // Prints: "Count changed to: 2"
```

An effect runs once when created, then after every change to what it read.

## Batching

`batch` groups changes so that what reacts to them runs once, after all of
them:

```rust
use revue::reactive::batch;

let first = signal("Ada".to_string());
let last = signal("Lovelace".to_string());
let _greeting = effect({
    let (first, last) = (first.clone(), last.clone());
    move || println!("{} {}", first.get(), last.get())
});

batch(|| {
    first.set("Alan".to_string());
    last.set("Turing".to_string());
}); // Prints "Alan Turing" once - never "Alan Lovelace"
```

Inside a batch, values change at once: reading a signal, or a computed value
derived from it, gives the new value. Effects and `Signal::subscribe`
callbacks wait until the outermost batch ends and then run once each.
`flush()` (also in `revue::reactive`) runs them early without ending the batch. `SignalVec` diff
subscribers are not deferred, since each diff describes its own change.

## Async State

For asynchronous operations:

```rust
// Load data asynchronously (pass a closure returning AsyncResult<T>)
let (data, reload) = use_async(|| {
    fetch_data()
});

// Nothing runs until the trigger is called; call it again to reload
reload();

// Check state
match data.get() {
    AsyncState::Idle => {},
    AsyncState::Loading => show_spinner(),
    AsyncState::Ready(value) => show_data(value),
    AsyncState::Error(e) => show_error(e),
}
```

### Polling

`use_async_poll` hands the result over only when you ask for it. It does not repeat
by itself; call `start()` again for a new run:

```rust
let (stats, start, poll) = use_async_poll(|| {
    fetch_system_stats()
});

start();

// In the event handler, on `Event::Tick`: true once the result is in `stats`
let done = poll();
```

### Immediate Execution

Start loading immediately:

```rust
let data = use_async_immediate(|| {
    fetch_important_data()
});
```

## State Patterns

### Form State

```rust
use revue::patterns::form::FormState;

let form = FormState::new()
    .field("username", |f| f.required().min_length(3))
    .field("email", |f| f.email().required())
    .field("age", |f| f.number().min(0.0).max(150.0))
    .build();

// Validate and submit
if form.submit() {
    let values = form.values();
    submit(values);
}
```

### Search State

```rust
use revue::patterns::{SearchMode, SearchState};

let mut search = SearchState::new()
    .mode(SearchMode::Fuzzy);

search.set_query("hello");
let results = search.filter(&items, |i| i.name.clone());
```

### Navigation State

```rust
use revue::patterns::NavigationState;

let mut nav = NavigationState::new("/home");

nav.push("/settings");
nav.back();  // Returns to /home
```

## Best Practices

### 1. Keep State Minimal

```rust
// Good: Store only what you need
struct App {
    items: Signal<Vec<Item>>,
    selected: Signal<usize>,
}

// Bad: Duplicate derived data
struct App {
    items: Signal<Vec<Item>>,
    selected: Signal<usize>,
    selected_item: Signal<Option<Item>>, // Derived!
}
```

### 2. Use Computed for Derived Values

```rust
let items = signal(vec![...]);
let selected_idx = signal(0);

// Derive selected item
let selected_item = computed(move || {
    items.get().get(selected_idx.get()).cloned()
});
```

### 3. Avoid Signal in Loops

```rust
// Bad: Creates many signals
for item in items {
    let sig = signal(item);
}

// Good: One signal for collection
let items = signal(vec![...]);
```

### 4. Use Effects Sparingly

Effects are for side effects (logging, persistence), not rendering. An
effect runs only while its handle is alive, so keep it (`let _logger = ...`, or
a field of your view); dropping it stops the effect:

```rust
// Good: Logging side effect
let _logger = effect(move || {
    log::info!("Selection changed: {}", selected.get());
});

// Bad: Don't use effects for rendering logic
let _render = effect(move || {
    // This should be in render()
});
```

## Stores

For application-wide state management with actions and getters, see the [Store Guide](store.md). Stores build on Signals to provide a Pinia-inspired pattern for organizing related state into singleton containers.

## Example: Todo App State

```rust
struct TodoApp {
    todos: Signal<Vec<Todo>>,
    input: Signal<String>,
    filter: Signal<Filter>,
}

impl TodoApp {
    fn new() -> Self {
        Self {
            todos: signal(vec![]),
            input: signal(String::new()),
            filter: signal(Filter::All),
        }
    }

    fn filtered_todos(&self) -> Vec<Todo> {
        let todos = self.todos.get();
        let filter = self.filter.get();

        todos.into_iter().filter(|t| match filter {
            Filter::All => true,
            Filter::Active => !t.completed,
            Filter::Completed => t.completed,
        }).collect()
    }

    fn add_todo(&self) {
        let text = self.input.get();
        if !text.is_empty() {
            self.todos.update(|todos| {
                todos.push(Todo::new(text.clone()));
            });
            self.input.set(String::new());
        }
    }

    fn toggle(&self, id: usize) {
        self.todos.update(|todos| {
            if let Some(todo) = todos.get_mut(id) {
                todo.completed = !todo.completed;
            }
        });
    }
}
```
