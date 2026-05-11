# Leptos 0.8.x Reactivity System

## 1. Signal Primitives

### `signal(initial)` — Segregated Read/Write

Returns a `(ReadSignal, WriteSignal)` pair. Use when you want to restrict write access to a specific scope.

```rust
use leptos::*;

fn component() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <p>{count}</p>
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "+1"
        </button>
    }
}
```

Pass read access to children, keep write access private:

```rust
#[component]
fn CounterDisplay(#[prop(into)] count: ReadSignal<i32>) -> impl IntoView {
    view! { <p>"Value: " {count}</p> }
}

fn parent() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <CounterDisplay count=count/>
        <button on:click=move |_| set_count.update(|n| *n += 1)>"+1"</button>
    }
}
```

### `RwSignal::new(initial)` — Combined Read + Write

Single value that can both read and write. It is `Copy`, so it clones cheaply (just an Arc-like pointer).

```rust
use leptos::*;

fn component() -> impl IntoView {
    let count = RwSignal::new(0);

    view! {
        <p>{count}</p>
        <button on:click=move |_| count.update(|n| *n += 1)>"+1"</button>
    }
}
```

### `signal_local()` / `RwSignal::new_local()` — Non-Send Signals

For types that are `!Send` (e.g., browser-specific types like `web_sys::HtmlCanvasElement`, closures). These signals are **not** available on the server during SSR.

```rust
use leptos::*;
use web_sys::HtmlCanvasElement;

fn component() -> impl IntoView {
    let (canvas, set_canvas) = signal_local::<Option<HtmlCanvasElement>>(None);

    view! {
        <canvas
            node_ref=leptos::html::canvas
            on:mount=move |ev| {
                let el = ev.target()
                    .and_then(|t| t.dyn_into::<HtmlCanvasElement>().ok());
                set_canvas.set(el);
            }
        />
    }
}
```

---

## 2. Reading Signals

### `.get()` — Clone + Track

The most common way to read a signal. Clones the inner value and subscribes the current reactive scope to changes.

```rust
let (name, _) = signal(String::from("Leptos"));
let current: String = name.get();
```

When used inside a view or derived signal, the expression re-runs when `name` changes:

```rust
view! {
    <p>{name}</p>
}
```

### `.read()` — Guard + Track (No Clone)

Returns a `SignalReadGuard<T>` that derefs to `&T`. Avoids cloning but holds a lock on the signal. The guard subscribes the current scope.

```rust
let (data, _) = signal(vec![1, 2, 3]);
{
    let guard = data.read();
    let first = guard[0];
}
```

Best for when you need a temporary reference without paying clone cost. Do **not** hold the guard across `.await` points or long-lived scopes.

### `.with(|val| ...)` — Callback + Track

Calls a closure with a reference to the value. Tracks the signal in the current reactive scope.

```rust
let (data, _) = signal(vec![1, 2, 3]);
let sum: i32 = data.with(|d| d.iter().sum());
```

### `.with_untracked(|val| ...)` — Callback, No Tracking

Reads the value without subscribing. Use this inside effects or memos when you want to read a signal **without** triggering re-runs when it changes.

```rust
let (count, set_count) = signal(0);

Effect::new(move |_| {
    let current = count.with_untracked(|c| *c);
    log!("current count (untracked): {current}");
});
```

---

## 3. Writing Signals

### `.set(new_value)` — Replace

Replaces the inner value entirely.

```rust
let (_, set_name) = signal(String::new());
set_name.set(String::from("Alice"));
```

### `.update(|val| ...)` — Mutate In Place

Calls a closure with `&mut T`, avoiding a full clone-on-write.

```rust
let (_, set_items) = signal(vec![1, 2, 3]);
set_items.update(|items| items.push(4));
```

### `.write()` — Mutable Write Guard

Returns a `SignalWriteGuard<T>` that derefs to `&mut T`. Useful for complex mutations.

```rust
let state = RwSignal::new(vec![0; 100]);
{
    let mut guard = state.write();
    guard[42] = 99;
    guard.sort();
}
```

---

## 4. Derived Signals

### Simple Closure

A closure that calls `.get()` on signals is automatically a derived signal. It re-executes every time any tracked signal inside it changes.

```rust
fn component() -> impl IntoView {
    let (count, set_count) = signal(1);

    let doubled = move || count.get() * 2;
    let is_even = move || count.get() % 2 == 0;

    view! {
        <p>"Count: " {count} ", Doubled: " {doubled} ", Even: " {is_even}</p>
        <button on:click=move |_| set_count.update(|n| *n += 1)>"+"</button>
    }
}
```

### `Memo::new(move |_| ...)` — Cached Derived Signal

Memoizes the result. Only recomputes when dependencies change, and only notifies dependents if the **output** actually changed.

```rust
use leptos::*;

fn component() -> impl IntoView {
    let (min, set_min) = signal(0);
    let (max, set_max) = signal(100);

    let range = Memo::new(move |_| {
        let lo = min.get();
        let hi = max.get();
        if lo > hi { hi..=lo } else { lo..=hi }
    });

    let count = Memo::new(move |_| range.get().count());

    view! {
        <p>"Items in range: " {count}</p>
    }
}
```

### Memo vs Closure: When to Use Which

| Scenario | Use |
|---|---|
| Simple view expression (`count * 2`) | Closure — it's fine, re-runs are cheap |
| Expensive computation | `Memo` — caches until deps change |
| Computation whose result may not change | `Memo` — skips downstream notifications if output is equal |
| Feeding into another derived signal or effect | `Memo` — avoids redundant downstream work |

---

## 5. Effects

### `Effect::new(move |_| ...)` — Side Effects Only

Runs the closure whenever any tracked signal changes. Use for syncing state to the outside world (DOM, localStorage, logging, etc.).

```rust
use leptos::*;

fn component() -> impl IntoView {
    let (name, set_name) = signal(String::from("Leptos"));

    Effect::new(move |_| {
        leptos::logging::log!("name changed to: {}", name.get());
    });

    view! {
        <input
            type="text"
            prop:value=name
            on:input=move |ev| {
                set_name.set(event_target_value(&ev));
            }
        />
    }
}
```

### WARNING: Do NOT Write to Signals Inside Effects

This creates infinite loops or cascading updates:

```rust
let (a, set_a) = signal(0);
let (b, set_b) = signal(0);

Effect::new(move |_| {
    set_b.set(a.get()); // BUG: writes to b, which if tracked elsewhere
});
```

Instead, **derive** the value:

```rust
let (a, set_a) = signal(0);
let b = move || a.get(); // derived signal, no effect needed
```

Use effects only for **external side effects**: logging, storage, DOM mutations outside the view tree, WebSocket sends.

### Effect with localStorage

```rust
use leptos::*;
use leptos::logging::log;

fn persistent_counter() -> impl IntoView {
    let (count, set_count) = signal(0);

    Effect::new(move |_| {
        if let Err(e) = local_storage().set("counter", &count.get().to_string()) {
            log!("failed to persist: {e:?}");
        }
    });

    Effect::new(move |_| {
        if let Ok(Some(stored)) = local_storage().get("counter") {
            if let Ok(val) = stored.parse::<i32>() {
                set_count.set(val);
            }
        }
    });

    view! {
        <p>"Count: " {count}</p>
        <button on:click=move |_| set_count.update(|n| *n += 1)>"+"</button>
    }
}
```

---

## 6. Signal Copy Semantics

All signal types in Leptos are `Copy`. They are cheaply cloneable smart pointers (internally `Arc`-like). This means you can move them into closures without explicit cloning:

```rust
fn component() -> impl IntoView {
    let count = RwSignal::new(0);
    let count2 = count;

    assert_eq!(count.get(), 0);
    count2.set(5);
    assert_eq!(count.get(), 5);

    view! { <p>{count}</p> }
}
```

Signal types that are `Copy`:

- `ReadSignal<T>` — `Copy`
- `WriteSignal<T>` — `Copy`
- `RwSignal<T>` — `Copy`
- `Memo<T>` — `Copy`
- `StoredValue<T>` — `Copy` (but not reactive)

---

## 7. Complete Working Examples

### Counter

```rust
use leptos::*;

#[component]
fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);

    let increment = move |_| set_count.update(|n| *n += 1);
    let decrement = move |_| set_count.update(|n| *n -= 1);
    let reset = move |_| set_count.set(0);

    view! {
        <div>
            <p>"Count: " {count}</p>
            <button on:click=increment>"+"</button>
            <button on:click=decrement>"-"</button>
            <button on:click=reset>"Reset"</button>
        </div>
    }
}
```

### Derived Signals

```rust
use leptos::*;

#[component]
fn PriceCalculator() -> impl IntoView {
    let (price, set_price) = signal(100.0);
    let (tax_rate, set_tax) = signal(0.1);
    let (quantity, set_qty) = signal(1);

    let subtotal = move || price.get() * quantity.get() as f64;
    let tax = move || subtotal() * tax_rate.get();
    let total = move || subtotal() + tax();

    view! {
        <div>
            <label>"Price: "
                <input
                    type="number"
                    prop:value=price
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                            set_price.set(v);
                        }
                    }
                />
            </label>
            <label>"Tax %: "
                <input
                    type="number"
                    prop:value=tax_rate
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<f64>() {
                            set_tax.set(v / 100.0);
                        }
                    }
                />
            </label>
            <label>"Qty: "
                <input
                    type="number"
                    prop:value=quantity
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<i32>() {
                            set_qty.set(v);
                        }
                    }
                />
            </label>
            <p>"Subtotal: $" {move || format!("{:.2}", subtotal())}</p>
            <p>"Tax: $" {move || format!("{:.2}", tax())}</p>
            <p>"Total: $" {move || format!("{:.2}", total())}</p>
        </div>
    }
}
```

### Memo (Cached Fibonacci)

```rust
use leptos::*;

#[component]
fn FibMemo() -> impl IntoView {
    let (n, set_n) = signal(10u32);

    let fib = Memo::new(move |_| {
        let n = n.get();
        let mut a = 0u64;
        let mut b = 1;
        for _ in 0..n {
            let tmp = a + b;
            a = b;
            b = tmp;
        }
        a
    });

    view! {
        <div>
            <label>"n = "
                <input
                    type="number"
                    prop:value=n
                    on:input=move |ev| {
                        if let Ok(v) = event_target_value(&ev).parse::<u32>() {
                            set_n.set(v);
                        }
                    }
                />
            </label>
            <p>"fib(" {n} ") = " {fib}</p>
        </div>
    }
}
```

### Effect with localStorage Persistence

```rust
use leptos::*;
use web_sys::Storage;

fn local_storage() -> Storage {
    web_sys::window()
        .unwrap()
        .local_storage()
        .unwrap()
        .unwrap()
}

#[component]
fn PersistentTodo() -> impl IntoView {
    let initial: Vec<String> = local_storage()
        .get("todos")
        .ok()
        .flatten()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();

    let (todos, set_todos) = signal(initial);
    let (input, set_input) = signal(String::new());

    Effect::new(move |_| {
        let serialized = serde_json::to_string(&todos.get()).unwrap_or_default();
        let _ = local_storage().set("todos", &serialized);
    });

    let add_todo = move |_| {
        let text = input.with(|s| s.trim().to_string());
        if text.is_empty() {
            return;
        }
        set_todos.update(|t| t.push(text));
        set_input.set(String::new());
    };

    let remove_todo = move |idx: usize| {
        set_todos.update(|t| {
            if idx < t.len() {
                t.remove(idx);
            }
        });
    };

    view! {
        <div>
            <input
                type="text"
                prop:value=input
                on:input=move |ev| set_input.set(event_target_value(&ev))
                on:keydown=move |ev| {
                    if ev.key() == "Enter" {
                        add_todo(());
                    }
                }
            />
            <button on:click=add_todo>"Add"</button>
            <ul>
                <For
                    each=move || todos.get().into_iter().enumerate().collect::<Vec<_>>()
                    key=|(idx, _)| *idx
                    let:item
                >
                    <li>
                        {move || item.1.clone()}
                        <button on:click=move |_| remove_todo(item.0)>"x"</button>
                    </li>
                </For>
            </ul>
        </div>
    }
}
```

### Local Signal for Canvas

```rust
use leptos::*;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

#[component]
fn CanvasDrawing() -> impl IntoView {
    let (canvas_el, set_canvas_el) = signal_local::<Option<HtmlCanvasElement>>(None);
    let (ctx, set_ctx) = signal_local::<Option<CanvasRenderingContext2d>>(None);
    let (drawing, set_drawing) = signal_local(false);
    let (color, set_color) = signal_local(String::from("#000000"));

    let on_mount = move |_| {
        let el = canvas_el.get().unwrap();
        let context = el.get_context("2d")
            .unwrap()
            .unwrap()
            .dyn_into::<CanvasRenderingContext2d>()
            .unwrap();
        set_ctx.set(Some(context));
    };

    let start_draw = move |ev: leptos::ev::MouseEvent| {
        set_drawing.set(true);
        let ctx = ctx.get().unwrap();
        let rect = canvas_el.get().unwrap().get_bounding_client_rect();
        ctx.begin_path();
        ctx.move_to(
            (ev.client_x() as f64) - rect.left(),
            (ev.client_y() as f64) - rect.top(),
        );
    };

    let draw = move |ev: leptos::ev::MouseEvent| {
        if !drawing.get() {
            return;
        }
        let ctx = ctx.get().unwrap();
        let rect = canvas_el.get().unwrap().get_bounding_client_rect();
        ctx.line_to(
            (ev.client_x() as f64) - rect.left(),
            (ev.client_y() as f64) - rect.top(),
        );
        ctx.stroke();
    };

    let stop_draw = move |_| {
        set_drawing.set(false);
    };

    view! {
        <div>
            <input
                type="color"
                prop:value=color
                on:input=move |ev| set_color.set(event_target_value(&ev))
            />
            <canvas
                width=500
                height=300
                style="border: 1px solid black;"
                ref=canvas_el
                on:mount=on_mount
                on:mousedown=start_draw
                on:mousemove=draw
                on:mouseup=stop_draw
                on:mouseleave=stop_draw
            />
        </div>
    }
}
```
