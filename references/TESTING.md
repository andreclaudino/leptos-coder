# Testing Leptos Components

This reference covers testing Leptos components. It integrates with the `tdd` skill.

## Testing Philosophy

1. Test business logic separately (plain Rust `#[test]`)
2. Test component rendering with `wasm_bindgen_test`
3. Test reactive behavior (signals, effects, events)
4. Test data binding and prop passing
5. Run `cargo test && cargo check && cargo clippy -- -D warnings` after every change

## Test Categories

### 1. Unit Tests (Business Logic)

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_counter_increase() {
        let mut count = Count::new(0, 1);
        count.increase();
        assert_eq!(count.value(), 1);
    }

    #[test]
    fn test_todo_remaining() {
        let todos = Todos(vec![
            Todo::new_with_completed(Uuid::nil(), "A".into(), false),
            Todo::new_with_completed(Uuid::nil(), "B".into(), true),
        ]);
        assert_eq!(todos.remaining(), 1);
        assert_eq!(todos.completed(), 1);
    }
}
```

### 2. Component Tests (wasm_bindgen_test)

Setup:

```rust
#![allow(dead_code)]
use wasm_bindgen_test::*;
wasm_bindgen_test_configure!(run_in_browser);
use leptos::{prelude::*, task::tick, mount::mount_to};
use wasm_bindgen::JsCast;
use web_sys::HtmlElement;
```

Pattern:

```rust
#[wasm_bindgen_test]
async fn test_button_click() {
    let document = document();
    let wrapper = document.create_element("section").unwrap();
    document.body().unwrap().append_child(&wrapper).unwrap();

    let _dispose = mount_to(
        wrapper.clone().unchecked_into(),
        || view! { <MyButton label="Click me".to_string() on_click=Some(cb)/> },
    );

    tick().await;

    let button = wrapper.query_selector("button").unwrap().unwrap();
    button.click();
    tick().await;

    assert!(button.text_content().unwrap().contains("Clicked"));
}
```

Key: ALWAYS call `tick().await` after any DOM mutation or event trigger.

### 3. Reactive Tests

```rust
#[wasm_bindgen_test]
async fn test_signal_updates_view() {
    let wrapper = create_test_wrapper();
    let _dispose = mount_to(wrapper.clone().unchecked_into(), || {
        let (count, set_count) = signal(0);
        view! {
            <div>
                <button on:click=move |_| *set_count.write() += 1>"+"</button>
                <span>{move || count.get().to_string()}</span>
            </div>
        }
    });

    tick().await;
    let span = wrapper.query_selector("span").unwrap().unwrap();
    assert_eq!(span.text_content(), Some("0".to_string()));

    let button = wrapper.query_selector("button").unwrap().unwrap();
    button.click();
    tick().await;
    assert_eq!(span.text_content(), Some("1".to_string()));
}
```

### 4. Snapshot Testing

```rust
#[wasm_bindgen_test]
async fn test_renders_correctly() {
    let wrapper = create_test_wrapper();
    let _dispose = mount_to(wrapper.clone().unchecked_into(), || {
        view! { <MyComponent title="Hello".to_string()/> }
    });
    tick().await;

    assert_eq!(wrapper.inner_html(), {
        let expected = document().create_element("section").unwrap();
        let _d = mount_to(expected.clone().unchecked_into(), || {
            view! { <MyComponent title="Hello".to_string()/> }
        });
        expected.inner_html()
    });
}
```

## Test Utilities

```rust
fn create_test_wrapper() -> web_sys::Element {
    let document = document();
    let wrapper = document.create_element("section").unwrap();
    document.body().unwrap().append_child(&wrapper).unwrap();
    wrapper
}

fn minify(html: &str) -> String {
    html.split_whitespace().collect::<Vec<_>>().join(" ")
}
```

## Cargo.toml Test Dependencies

```toml
[dev-dependencies]
wasm-bindgen-test = "0.3"
```

## Running Tests

```bash
# Unit tests only (fast, no browser needed)
cargo test

# Component tests (needs wasm-pack + browser)
wasm-pack test --firefox --headless

# Or with cargo-leptos
cargo leptos watch test
```

## TDD Integration

When using the `tdd` skill:

1. RED: Write failing test first
2. GREEN: Write minimum code to pass
3. REFACTOR: Improve code while keeping tests green
4. VALIDATE: Run `cargo test && cargo check && cargo clippy -- -D warnings`

## Complete Test Example

Below is a complete test file for a `Counter` component that tests initial render, increment/decrement/clear buttons, reactive text updates, and snapshot comparison.

### Counter Component (src/counter.rs)

```rust
use leptos::{prelude::*, component, view, IntoView};

#[derive(Clone, Debug, PartialEq)]
pub struct CounterState {
    pub value: i32,
    pub step: i32,
    pub min: Option<i32>,
    pub max: Option<i32>,
}

impl CounterState {
    pub fn new(value: i32, step: i32) -> Self {
        Self {
            value,
            step,
            min: None,
            max: None,
        }
    }

    pub fn with_bounds(mut self, min: Option<i32>, max: Option<i32>) -> Self {
        self.min = min;
        self.max = max;
        self
    }

    pub fn increment(&self) -> i32 {
        let next = self.value + self.step;
        match self.max {
            Some(max) if next > max => self.value,
            _ => next,
        }
    }

    pub fn decrement(&self) -> i32 {
        let next = self.value - self.step;
        match self.min {
            Some(min) if next < min => self.value,
            _ => next,
        }
    }
}

#[component]
pub fn Counter(
    #[prop(into)]
    initial_value: i32,
    #[prop(into, default = 1)]
    step: i32,
    #[prop(optional)]
    min: Option<i32>,
    #[prop(optional)]
    max: Option<i32>,
    #[prop(optional)]
    class: Option<String>,
) -> impl IntoView {
    let (count, set_count) = signal(initial_value);

    let bounded_state = move || CounterState::new(count.get(), step).with_bounds(min, max);

    let on_increment = move |_| {
        set_count.set(bounded_state().increment());
    };

    let on_decrement = move |_| {
        set_count.set(bounded_state().decrement());
    };

    let on_clear = move |_| {
        set_count.set(0);
    };

    let display_value = move || count.get().to_string();
    let at_min = move || min.is_some() && count.get() <= min.unwrap();
    let at_max = move || max.is_some() && count.get() >= max.unwrap();

    view! {
        <div class={classes!("counter", class)} role="group" aria-label="Counter controls">
            <span class="counter__value" data-testid="counter-value">
                {display_value}
            </span>
            <div class="counter__controls">
                <button
                    class="counter__btn counter__btn--decrement"
                    on:click=on_decrement
                    disabled=at_min
                    aria-label="Decrement"
                    data-testid="btn-decrement"
                >
                    "-"
                </button>
                <button
                    class="counter__btn counter__btn--clear"
                    on:click=on_clear
                    aria-label="Clear"
                    data-testid="btn-clear"
                >
                    "Clear"
                </button>
                <button
                    class="counter__btn counter__btn--increment"
                    on:click=on_increment
                    disabled=at_max
                    aria-label="Increment"
                    data-testid="btn-increment"
                >
                    "+"
                </button>
            </div>
        </div>
    }
}
```

### Test File (src/counter_test.rs)

```rust
#![allow(dead_code)]

use wasm_bindgen_test::*;
wasm_bindgen_test_configure!(run_in_browser);

use leptos::{prelude::*, task::tick, mount::mount_to};
use wasm_bindgen::JsCast;
use web_sys::{HtmlButtonElement, HtmlElement};

use super::counter::{Counter, CounterState};

fn create_test_wrapper() -> web_sys::Element {
    let document = document();
    let wrapper = document.create_element("section").unwrap();
    document.body().unwrap().append_child(&wrapper).unwrap();
    wrapper
}

fn minify(html: &str) -> String {
    html.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn query_button(wrapper: &web_sys::Element, test_id: &str) -> HtmlButtonElement {
    let selector = format!("button[data-testid=\"{}\"]", test_id);
    wrapper
        .query_selector(&selector)
        .unwrap()
        .unwrap()
        .unchecked_into()
}

fn query_value(wrapper: &web_sys::Element) -> String {
    let selector = "[data-testid=\"counter-value\"]";
    wrapper
        .query_selector(selector)
        .unwrap()
        .unwrap()
        .text_content()
        .unwrap()
}

fn mount_counter(
    wrapper: &web_sys::Element,
    initial: i32,
    step: i32,
    min: Option<i32>,
    max: Option<i32>,
) {
    let _dispose = mount_to(
        wrapper.clone().unchecked_into(),
        move || {
            view! {
                <Counter
                    initial_value=initial
                    step=step
                    min=min
                    max=max
                />
            }
        },
    );
}

// ---------------------------------------------------------------------------
// Unit Tests (business logic)
// ---------------------------------------------------------------------------
#[cfg(test)]
mod unit {
    use super::super::counter::CounterState;

    #[test]
    fn test_new_counter_state() {
        let state = CounterState::new(5, 1);
        assert_eq!(state.value, 5);
        assert_eq!(state.step, 1);
        assert_eq!(state.min, None);
        assert_eq!(state.max, None);
    }

    #[test]
    fn test_increment_no_bounds() {
        let state = CounterState::new(5, 1);
        assert_eq!(state.increment(), 6);
    }

    #[test]
    fn test_increment_with_custom_step() {
        let state = CounterState::new(5, 3);
        assert_eq!(state.increment(), 8);
    }

    #[test]
    fn test_increment_respects_max() {
        let state = CounterState::new(9, 2).with_bounds(Some(0), Some(10));
        assert_eq!(state.increment(), 10);
    }

    #[test]
    fn test_increment_clamps_at_max() {
        let state = CounterState::new(10, 1).with_bounds(Some(0), Some(10));
        assert_eq!(state.increment(), 10);
    }

    #[test]
    fn test_decrement_no_bounds() {
        let state = CounterState::new(5, 1);
        assert_eq!(state.decrement(), 4);
    }

    #[test]
    fn test_decrement_respects_min() {
        let state = CounterState::new(1, 2).with_bounds(Some(0), Some(100));
        assert_eq!(state.decrement(), 0);
    }

    #[test]
    fn test_decrement_clamps_at_min() {
        let state = CounterState::new(0, 1).with_bounds(Some(0), Some(10));
        assert_eq!(state.decrement(), 0);
    }

    #[test]
    fn test_negative_values_no_bounds() {
        let state = CounterState::new(0, 1);
        assert_eq!(state.decrement(), -1);
    }
}

// ---------------------------------------------------------------------------
// Component Tests (DOM rendering + interaction)
// ---------------------------------------------------------------------------

#[wasm_bindgen_test]
async fn test_initial_render() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 42, 1, None, None);
    tick().await;

    assert_eq!(query_value(&wrapper), "42");

    let increment = query_button(&wrapper, "btn-increment");
    let decrement = query_button(&wrapper, "btn-decrement");
    let clear = query_button(&wrapper, "btn-clear");

    assert!(!increment.disabled());
    assert!(!decrement.disabled());
    assert!(!clear.disabled());
}

#[wasm_bindgen_test]
async fn test_increment_button() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 0, 1, None, None);
    tick().await;

    assert_eq!(query_value(&wrapper), "0");

    let increment = query_button(&wrapper, "btn-increment");
    increment.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "1");

    increment.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "2");
}

#[wasm_bindgen_test]
async fn test_decrement_button() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 5, 1, None, None);
    tick().await;

    assert_eq!(query_value(&wrapper), "5");

    let decrement = query_button(&wrapper, "btn-decrement");
    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "4");

    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "3");
}

#[wasm_bindgen_test]
async fn test_clear_button() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 99, 1, None, None);
    tick().await;

    assert_eq!(query_value(&wrapper), "99");

    let clear = query_button(&wrapper, "btn-clear");
    clear.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "0");
}

#[wasm_bindgen_test]
async fn test_clear_then_increment() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 50, 5, None, None);
    tick().await;

    let clear = query_button(&wrapper, "btn-clear");
    clear.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "0");

    let increment = query_button(&wrapper, "btn-increment");
    increment.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "5");
}

#[wasm_bindgen_test]
async fn test_custom_step() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 10, 5, None, None);
    tick().await;

    assert_eq!(query_value(&wrapper), "10");

    let increment = query_button(&wrapper, "btn-increment");
    increment.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "15");

    let decrement = query_button(&wrapper, "btn-decrement");
    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "10");
}

#[wasm_bindgen_test]
async fn test_max_bound_disables_increment() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 10, 1, None, Some(10));
    tick().await;

    assert_eq!(query_value(&wrapper), "10");

    let increment = query_button(&wrapper, "btn-increment");
    assert!(increment.disabled());

    increment.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "10");
}

#[wasm_bindgen_test]
async fn test_min_bound_disables_decrement() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 0, 1, Some(0), None);
    tick().await;

    assert_eq!(query_value(&wrapper), "0");

    let decrement = query_button(&wrapper, "btn-decrement");
    assert!(decrement.disabled());

    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "0");
}

#[wasm_bindgen_test]
async fn test_bounds_allow_movement_in_range() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 5, 1, Some(0), Some(10));
    tick().await;

    let increment = query_button(&wrapper, "btn-increment");
    let decrement = query_button(&wrapper, "btn-decrement");

    assert!(!increment.disabled());
    assert!(!decrement.disabled());

    increment.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "6");

    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "5");
}

#[wasm_bindgen_test]
async fn test_clear_respects_bounds() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 8, 1, Some(1), Some(10));
    tick().await;

    let clear = query_button(&wrapper, "btn-clear");
    clear.click();
    tick().await;

    assert_eq!(query_value(&wrapper), "0");

    let decrement = query_button(&wrapper, "btn-decrement");
    assert!(decrement.disabled());
}

#[wasm_bindgen_test]
async fn test_reactive_text_updates_after_multiple_clicks() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 0, 1, None, None);
    tick().await;

    let increment = query_button(&wrapper, "btn-increment");

    for expected in 1..=5 {
        increment.click();
        tick().await;
        assert_eq!(query_value(&wrapper), expected.to_string());
    }
}

#[wasm_bindgen_test]
async fn test_snapshot_matches_expected_render() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 7, 1, None, None);
    tick().await;

    let expected_wrapper = create_test_wrapper();
    mount_counter(&expected_wrapper, 7, 1, None, None);
    tick().await;

    assert_eq!(
        minify(&wrapper.inner_html()),
        minify(&expected_wrapper.inner_html())
    );
}

#[wasm_bindgen_test]
async fn test_snapshot_different_initial_values_differ() {
    let wrapper_a = create_test_wrapper();
    mount_counter(&wrapper_a, 5, 1, None, None);
    tick().await;

    let wrapper_b = create_test_wrapper();
    mount_counter(&wrapper_b, 99, 1, None, None);
    tick().await;

    assert_ne!(
        minify(&wrapper_a.inner_html()),
        minify(&wrapper_b.inner_html())
    );
}

#[wasm_bindgen_test]
async fn test_aria_attributes_present() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 0, 1, None, None);
    tick().await;

    let group = wrapper.query_selector(".counter").unwrap().unwrap();
    assert_eq!(group.get_attribute("role").unwrap(), "group");
    assert_eq!(group.get_attribute("aria-label").unwrap(), "Counter controls");

    let increment = query_button(&wrapper, "btn-increment");
    assert_eq!(increment.get_attribute("aria-label").unwrap(), "Increment");

    let decrement = query_button(&wrapper, "btn-decrement");
    assert_eq!(decrement.get_attribute("aria-label").unwrap(), "Decrement");

    let clear = query_button(&wrapper, "btn-clear");
    assert_eq!(clear.get_attribute("aria-label").unwrap(), "Clear");
}

#[wasm_bindgen_test]
async fn test_negative_counter_no_bounds() {
    let wrapper = create_test_wrapper();
    mount_counter(&wrapper, 0, 1, None, None);
    tick().await;

    let decrement = query_button(&wrapper, "btn-decrement");
    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "-1");

    decrement.click();
    tick().await;
    assert_eq!(query_value(&wrapper), "-2");
}
```

## Test Checklist

Before marking any component as "tested", verify:

- [ ] All business logic has unit tests (`#[test]`)
- [ ] Component renders without panic (`wasm_bindgen_test`)
- [ ] All interactive elements have click/input tests
- [ ] Reactive updates are verified after `tick().await`
- [ ] Boundary conditions are tested (min/max, empty states)
- [ ] Snapshot comparison passes for default render
- [ ] ARIA attributes and accessibility are verified
- [ ] `cargo test && cargo check && cargo clippy -- -D warnings` all pass
