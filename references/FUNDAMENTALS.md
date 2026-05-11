# Leptos 0.8.x Fundamentals Reference

## Component Creation

### `#[component]` Macro

The `#[component]` macro generates prop structs, handles optional props, and enables RSX shorthand. It is the standard way to create components.

```rust
use leptos::*;
use leptos_router::A;

#[derive(Clone, Debug)]
pub enum ButtonVariant {
    Primary,
    Secondary,
    Danger,
}

#[component]
pub fn Button(
    #[prop(into)] label: String,
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional, default = false)] disabled: bool,
    #[prop(optional)] on_click: Option<Callback<ev::MouseEvent>>,
    #[prop(optional, into)] class: Option<Attribute>,
    children: Children,
) -> impl IntoView {
    let base_class = match variant {
        ButtonVariant::Primary => "bg-blue-600 text-white hover:bg-blue-700",
        ButtonVariant::Secondary => "bg-gray-200 text-gray-800 hover:bg-gray-300",
        ButtonVariant::Danger => "bg-red-600 text-white hover:bg-red-700",
    };

    let disabled_class = disabled.then_some("opacity-50 cursor-not-allowed");

    view! {
        <button
            class={format!(
                "px-4 py-2 rounded font-medium transition-colors {} {}",
                base_class,
                class.unwrap_or(Attribute::from("")),
            )}
            disabled=disabled
            on:click=move |e| {
                if let Some(cb) = &on_click {
                    cb.call(e);
                }
            }
        >
            {children()}
        </button>
    }
}
```

**Usage:**

```rust
view! {
    <Button
        label="Save".to_string()
        variant=ButtonVariant::Primary
        on_click=Callback::new(|_| save_data())
        class="mt-4"
    >
        <span class="ml-1">"→"</span>
    </Button>
}
```

### Props Reference

| Attribute | Behavior |
|---|---|
| `#[prop(into)]` | Accepts types that implement `Into<T>` (e.g., `&str` → `String`) |
| `#[prop(optional)]` | Prop becomes `Option<T>`, defaults to `None` |
| `#[prop(optional, default = expr)]` | Prop defaults to `expr` if not provided |
| `children` | Always last, captures child nodes as `Children` |
| `#[prop(attrs)]` | Forwards arbitrary HTML attributes to the root element |

### `#[prop(attrs)]` for Attribute Forwarding

```rust
#[component]
pub fn Wrapper(
    children: Children,
    #[prop(attrs)] attrs: Vec<(&'static str, Attribute)>,
) -> impl IntoView {
    view! {
        <div {..attrs}>
            {children()}
        </div>
    }
}
```

Usage: `<Wrapper class="flex" id="main" data-testid="wrapper">...</Wrapper>`

### Plain Function Components (no macro)

```rust
pub fn greeting(name: String) -> impl IntoView {
    view! {
        <p>"Hello, "{name}"!"</p>
    }
}
```

Plain functions do **not** support `children`, `#[prop(optional)]`, or `#[prop(attrs)]`. Use them for simple, leaf-level components.

---

## View Macro (RSX)

### RSX Syntax vs JSX

```
JSX:    <div className="foo">{variable}</div>
RSX:    <div class="foo">{variable}</div>
```

Key differences:
- Strings are `"quoted"`, not `{braced}`
- Dynamic values use `{braces}`
- Class → `class` (not `className`)
- Event handlers: `on:click` (not `onClick`)
- Boolean attributes: `disabled=true`

### HTML Elements

```rust
view! {
    <div class="container">
        <h1>"Title"</h1>
        <p>"A paragraph."</p>
        <button on:click=handle_click>"Click me"</button>
        <input type="text" prop:value=input_signal on:input=handle_input />
        <form on:submit=handle_submit>
            <label for="email">"Email"</label>
            <input id="email" type="email" name="email" />
            <button type="submit">"Submit"</button>
        </form>
        <a href="/about" target="_blank">"Link"</a>
        <img src="photo.jpg" alt="A photo" />
        <ul>
            <li>"Item 1"</li>
            <li>"Item 2"</li>
        </ul>
        <textarea prop:value=text rows=4></textarea>
        <select prop:value=selected>
            <option value="a">"Option A"</option>
            <option value="b">"Option B"</option>
        </select>
    </div>
}
```

### Custom Components

```rust
view! {
    <MyComponent name="Alice".to_string() count=count_signal on:click=handler />
    <Button variant=ButtonVariant::Primary on_click=cb>"Save"</Button>
}
```

### Text Nodes

```rust
let name = "Alice".to_string();
view! {
    <p>"Hello, "{name}"!"</p>
    <p>{format!("Computed: {}", 42)}</p>
}
```

### Fragments

```rust
view! {
    <>
        <p>"First"</p>
        <p>"Second"</p>
    </>
}
```

### Event Listeners

```rust
let (count, set_count) = signal(0);

view! {
    <div>
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "Increment"
        </button>
        <button on:click=move |_| set_count.set(0)>
            "Reset"
        </button>
        <input
            type="text"
            on:input=move |e| {
                let val = event_target_value(&e);
                log!("Input: {}", val);
            }
        />
        <form on:submit=move |e| {
            e.prevent_default();
            log!("Form submitted");
        }>
            <button type="submit">"Submit"</button>
        </form>
        <div
            on:mouseenter=move |_| log!("entered")
            on:mouseleave=move |_| log!("left")
            on:keydown=move |e: ev::KeyboardEvent| {
                if e.key() == "Enter" {
                    log!("Enter pressed");
                }
            }
        >
            "Hover or focus me"
        </div>
    </div>
}
```

### Dynamic Class

```rust
let (active, set_active) = signal(true);
let (hidden, set_hidden) = signal(false);

view! {
    <button
        class="base-class"
        class:active=active
        class:hidden=move || hidden.get()
        class:disabled=move || !active.get()
        on:click=move |_| set_active.update(|a| *a = !*a)
    >
        "Toggle"
    </button>
}
```

### Style Binding

```rust
let (bg, set_bg) = signal("red".to_string());
let (padding, set_padding) = signal(16u32);

view! {
    <div
        style:background-color=move || bg.get()
        style:padding=move || format!("{}px", padding.get())
        style:border="1px solid black"
    >
        "Styled content"
    </div>
}
```

### Props Binding

```rust
let (checked, set_checked) = signal(false);
let (text, set_text) = signal("".to_string());

view! {
    <div>
        <input
            type="checkbox"
            prop:checked=checked
            on:change=move |e| set_checked.set(event_target_checked(&e))
        />
        <input
            type="text"
            prop:value=move || text.get()
            on:input=move |e| set_text.set(event_target_value(&e))
        />
    </div>
}
```

### Node Refs

```rust
use leptos::html::Input;

let (input_ref, input_ref_setter) = signal(None::<Input>);

view! {
    <div>
        <input node_ref=input_ref_setter type="text" />
        <button on:click=move |_| {
            if let Some(input) = input_ref.get() {
                input.focus().unwrap();
                log!("Value: {}", input.value());
            }
        }>
            "Focus input"
        </button>
    </div>
}
```

### Spread

```rust
let attrs = view! {
    <div class="foo" id="bar" data-x="y"></div>
}
.attrs;
// or manually:
let attrs: Vec<(&'static str, Attribute)> = vec![
    ("class", "foo".into()),
    ("id", "bar".into()),
];

view! {
    <div {..attrs}>
        "Content with spread attributes"
    </div>
}
```

---

## Builder Syntax (No Macros)

Element creation without the `view!` macro uses the builder pattern from `leptos::html`.

### Basic Elements

```rust
use leptos::html::{div, button, p, h1};
use leptos::ev;

// div().child(...)
// button().on(ev::click, handler).child(...)
// p().child(...)
// custom("my-element").child(...)
```

### Full Counter Example

```rust
use leptos::*;
use leptos::html::{div, button, span, h1};
use leptos::ev;

pub fn counter_builder() -> impl IntoView {
    let (count, set_count) = signal(0);

    div()
        .child(
            h1().child("Counter (Builder)")
        )
        .child(
            div()
                .child(
                    button()
                        .on(ev::click, move |_| set_count.update(|n| *n -= 1))
                        .attr("class", "px-3 py-1 bg-red-500 text-white rounded")
                        .child("-")
                )
                .child(
                    span()
                        .attr("class", "mx-4 text-xl")
                        .child(move || count.get().to_string())
                )
                .child(
                    button()
                        .on(ev::click, move |_| set_count.update(|n| *n += 1))
                        .attr("class", "px-3 py-1 bg-green-500 text-white rounded")
                        .child("+")
                )
        )
        .into_any()
}
```

### Builder API Reference

| Method | Purpose |
|---|---|
| `.child(view)` | Add a single child |
| `.child((a, b))` | Add multiple children as a tuple |
| `.attr("name", "value")` | Set an HTML attribute |
| `.id("foo")` | Set the `id` attribute |
| `.class("bar")` | Add a CSS class |
| `.style("color: red")` | Add inline style |
| `.on(event, handler)` | Attach an event listener |
| `.prop("checked", true)` | Set a DOM property |
| `.node_ref(signal_setter)` | Bind a node reference |

---

## Control Flow

### Show

Conditionally render one of two views.

```rust
let (logged_in, set_logged_in) = signal(false);
let (username, _) = signal("Alice".to_string());

view! {
    <div>
        <button on:click=move |_| set_logged_in.update(|v| *v = !*v)>
            "Toggle login"
        </button>
        <Show
            when=move || logged_in.get()
            fallback=move || view! { <p>"Please log in."</p> }
        >
            <p>"Welcome back, "{move || username.get()}"!"</p>
        </Show>
    </div>
}
```

### For

Render a list with keyed items for efficient updates.

```rust
#[derive(Clone, PartialEq)]
struct Todo {
    id: u32,
    text: String,
    completed: bool,
}

let (todos, set_todos) = signal(vec![
    Todo { id: 1, text: "Learn Leptos".into(), completed: false },
    Todo { id: 2, text: "Build an app".into(), completed: false },
    Todo { id: 3, text: "Ship it".into(), completed: true },
]);

view! {
    <ul>
        <For
            each=move || todos.get()
            key=|todo| todo.id
            let:todo
        >
            <li class:completed=todo.completed>
                {&todo.text}
            </li>
        </For>
    </ul>
}
```

### Either

Manual branching — useful when `<Show>` is not flexible enough.

```rust
use leptos::Either;

let (tab, set_tab) = signal(0u32);

view! {
    <div>
        <button on:click=move |_| set_tab.set(0)>"Tab A"</button>
        <button on:click=move |_| set_tab.set(1)>"Tab B"</button>
        {
            move || match tab.get() {
                0 => Either::Left(view! { <p>"Content for Tab A"</p> }),
                _ => Either::Right(view! { <p>"Content for Tab B"</p> }),
            }
        }
    </div>
}
```

### Suspense

Wait for async resources to load before rendering children.

```rust
let data = create_resource(|| (), |_| async move {
    fetch_data().await
});

view! {
    <Suspense fallback=move || view! { <p>"Loading..."</p> }>
        {move || data.get().map(|d| view! { <pre>{format!("{:#?}", d)}</pre> })}
    </Suspense>
}
```

### ErrorBoundary

Catch errors from child components.

```rust
view! {
    <ErrorBoundary
        fallback=|errors| view! {
            <div class="error">
                <h2>"Something went wrong"</h2>
                <ul>
                    {errors.into_iter()
                        .map(|e| view! { <li>{e.to_string()}</li> })
                        .collect_view()}
                </ul>
            </div>
        }
    >
        <FallibleComponent />
    </ErrorBoundary>
}
```

### Transition

Like `Suspense` but keeps the old content visible until new content is ready.

```rust
view! {
    <Transition fallback=move || view! { <p>"Loading new content..."</p> }>
        {move || data.get().map(|d| view! { <div>{d}</div> })}
    </Transition>
}
```

---

## Slots

Slots enable flexible composition by letting parents inject content into named regions of a child component.

### Defining Slots

```rust
use leptos::*;

#[component]
pub fn Card(
    #[prop(optional, into)] title: Option<String>,
    header: Children,
    #[prop(optional)] footer: Option<Children>,
    children: Children,
) -> impl IntoView {
    view! {
        <div class="card rounded-lg shadow-lg overflow-hidden">
            <div class="card-header bg-gray-100 p-4 border-b">
                {header()}
            </div>
            <div class="card-body p-4">
                {children()}
            </div>
            {
                footer.map(|f| view! {
                    <div class="card-footer bg-gray-50 p-4 border-t">
                        {f()}
                    </div>
                })
            }
        </div>
    }
}
```

### Using Slots

```rust
view! {
    <Card title="User Profile".to_string()>
        <h2 slot:header>"Alice Johnson"</h2>
        <p>"Email: alice@example.com"</p>
        <p>"Role: Admin"</p>
        <button slot:footer>"Edit Profile"</button>
    </Card>
}
```

### Named Slots with `#[slot]` on Struct

For more complex components with typed slots:

```rust
#[derive(Debug, Clone)]
pub struct ModalProps {
    pub open: ReadSignal<bool>,
    pub on_close: Callback<()>,
}

#[derive(Debug, Clone)]
pub struct ModalHeaderSlot {
    pub children: Children,
}

#[derive(Debug, Clone)]
pub struct ModalBodySlot {
    pub children: Children,
}

#[component]
pub fn Modal(
    props: ModalProps,
    #[slot] header: ModalHeaderSlot,
    #[slot] body: ModalBodySlot,
) -> impl IntoView {
    let show = move || props.open.get();
    view! {
        <Show when=show>
            <div class="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
                <div class="bg-white rounded-lg shadow-xl max-w-md w-full">
                    <div class="p-4 border-b">{header.children()}</div>
                    <div class="p-4">{body.children()}</div>
                    <div class="p-4 border-t flex justify-end">
                        <button on:click=move |_| props.on_close.call(())>"Close"</button>
                    </div>
                </div>
            </div>
        </Show>
    }
}
```

---

## Parent-Child Communication

### Pattern 1: WriteSignal as Prop

Pass a write signal directly to a child so it can update parent state.

```rust
use leptos::*;

#[component]
fn Parent() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div>
            <p>"Count: "{count}</p>
            <ChildViaSignal set_count />
        </div>
    }
}

#[component]
fn ChildViaSignal(set_count: WriteSignal<i32>) -> impl IntoView {
    view! {
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            "Increment from child"
        </button>
    }
}
```

### Pattern 2: Closure as Prop

Pass a callback that the child invokes.

```rust
use leptos::*;

#[component]
fn Parent() -> impl IntoView {
    let (count, set_count) = signal(0);
    let increment = Callback::new(move |_| set_count.update(|n| *n += 1));

    view! {
        <div>
            <p>"Count: "{count}</p>
            <ChildViaClosure on_increment=increment />
        </div>
    }
}

#[component]
fn ChildViaClosure(on_increment: Callback<()>) -> impl IntoView {
    view! {
        <button on:click=move |_| on_increment.call(())>
            "Increment from child"
        </button>
    }
}
```

### Pattern 3: Event Listener on Child Element

The child emits a DOM event; the parent listens via `on:event` on the child's root element.

```rust
use leptos::*;

#[component]
fn Parent() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div>
            <p>"Count: "{count}</p>
            <ChildViaEvent on:my_increment=move |_| {
                set_count.update(|n| *n += 1);
            } />
        </div>
    }
}

#[component]
fn ChildViaEvent() -> impl IntoView {
    let dispatch = create_server_action::<IncrementAction>();

    view! {
        <div>
            <button on:click=move |_| {
                dispatch.dispatch(IncrementAction {});
            }>
                "Increment from child"
            </button>
        </div>
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct IncrementAction;
```

**Alternative using `leptos::html::CustomEvent`:**

```rust
#[component]
fn ChildViaEvent() -> impl IntoView {
    let element_ref = create_node_ref::<html::Div>();

    view! {
        <div node_ref=element_ref>
            <button on:click=move |_| {
                if let Some(el) = element_ref.get() {
                    let event = web_sys::CustomEvent::new("my_increment").unwrap();
                    el.as_ref().dispatch_event(&event).unwrap();
                }
            }>
                "Increment from child"
            </button>
        </div>
    }
}
```

### Pattern 4: Context (provide_context / use_context)

Share state across the component tree without prop drilling.

```rust
use leptos::*;
use std::sync::Arc;
use tokio::sync::Mutex;

#[derive(Clone)]
struct AppState {
    count: RwSignal<i32>,
}

#[component]
fn App() -> impl IntoView {
    let count = RwSignal::new(0);
    provide_context(AppState { count });

    view! {
        <Parent />
    }
}

#[component]
fn Parent() -> impl IntoView {
    let state = use_context::<AppState>().expect("AppState not provided");

    view! {
        <div>
            <p>"Parent count: "{state.count}</p>
            <Child />
        </div>
    }
}

#[component]
fn Child() -> impl IntoView {
    let state = use_context::<AppState>().expect("AppState not provided");

    view! {
        <div>
            <p>"Child count: "{state.count}</p>
            <button on:click=move |_| state.count.update(|n| *n += 1)>
                "Increment via context"
            </button>
        </div>
    }
}
```

### When to Use Which Pattern

| Pattern | Best For |
|---|---|
| WriteSignal | Simple parent→child state updates |
| Closure | Complex callbacks with arguments |
| Event listener | DOM-native event patterns, SSR compatibility |
| Context | Deep component trees, global/shared state |
