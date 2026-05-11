# Leptos Styling Reference (v0.8.x)

## Class Binding

### Static Classes

```rust
view! {
    <p class="text-blue-500 font-bold">"Hello"</p>
    <div class="flex items-center gap-4 p-4">"Content"</div>
}
```

### Conditional Classes

Single conditional class with `class:name` syntax:

```rust
let (is_active, set_active) = signal(true);
let (items, set_items) = signal(vec![1, 2, 3]);

view! {
    <p class:hidden=move || items.get().is_empty()>"No items"</p>
    <button class:active=move || is_active.get()>"Active"</button>
    <div class:bg-red-500=move || has_error.get() class:bg-green-500=move || is_success.get()>
        "Status indicator"
    </div>
}
```

### Multiple Conditional Classes

Combine static and conditional classes:

```rust
let (is_selected, set_selected) = signal(false);
let (is_new, set_new) = signal(true);

view! {
    <div
        class="card"
        class=("selected", move || is_selected.get())
        class:highlighted=move || is_new.get()
        class:disabled=move || !is_selected.get()
    >
        "Card content"
    </div>
}
```

### Class with Signal String

```rust
let (theme_class, set_theme) = signal("dark-theme".to_string());

view! {
    <div class=move || theme_class.get()>"Themed content"</div>
}
```

## Style Binding

### Individual Style Properties

```rust
let (show, set_show) = signal(true);
let (bg_color, set_bg_color) = signal("blue".to_string());

view! {
    <div
        style:display=move || if show.get() { "block" } else { "none" }
        style:background-color=move || bg_color.get()
        style:font-size="16px"
        style:padding="1rem"
        style:margin-top=move || if show.get() { "0" } else { "-1rem" }
    >
        "Styled content"
    </div>
}
```

### Dynamic Style Object

```rust
let (width, set_width) = signal(100u32);
let (color, set_color) = signal("#333".to_string());

let style = move || {
    format!(
        "width: {}px; color: {}; transition: width 0.3s ease;",
        width.get(),
        color.get(),
    )
};

view! {
    <div style=move || style()>"Dynamic style"</div>
}
```

## Inline Styles via Builder

For imperative style construction:

```rust
use leptos::html;

let el = html::div()
    .attr("class", "my-class")
    .attr("style", "color: red; font-size: 16px;")
    .child("Styled div");
```

## Tailwind CSS

### CSR with Trunk

Install Tailwind:

```bash
npm install -D tailwindcss @tailwindcss/cli
npx tailwindcss init
```

`tailwind.config.js`:

```js
module.exports = {
  content: ["./src/**/*.rs", "./style/*.css"],
  theme: { extend: {} },
  plugins: [],
};
```

`style/input.css`:

```css
@import "tailwindcss";
```

`Cargo.toml`:

```toml
[package.metadata.leptos]
style-file = "style/output.css"
```

Build:

```bash
npx @tailwindcss/cli -i style/input.css -o style/output.css --watch
trunk serve
```

### SSR with cargo-leptos

`Cargo.toml`:

```toml
[package.metadata.leptos]
style-file = "style/output.css"
tailwind-input = "style/input.css"
tailwind-config = "tailwind.config.js"
```

cargo-leptos handles Tailwind compilation automatically.

### Using Tailwind Classes in Components

```rust
#[component]
fn Button(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] disabled: bool,
    children: Children,
) -> impl IntoView {
    let base = "px-4 py-2 rounded font-medium transition-colors";
    let variant_class = match variant {
        ButtonVariant::Primary => "bg-blue-500 text-white hover:bg-blue-600",
        ButtonVariant::Secondary => "bg-gray-200 text-gray-800 hover:bg-gray-300",
        ButtonVariant::Danger => "bg-red-500 text-white hover:bg-red-600",
    };

    view! {
        <button
            class=format!("{} {}", base, variant_class)
            class:opacity-50=disabled
            class:cursor-not-allowed=disabled
            disabled=disabled
        >
            {children}
        </button>
    }
}
```

## Stylance (Scoped CSS)

Scoped CSS modules that prevent class name collisions.

### Setup

```toml
[dependencies]
stylance = "0.7"
```

Create `src/components/card.scss`:

```scss
.card {
    padding: 1rem;
    border-radius: 0.5rem;
    background: white;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

.title {
    font-size: 1.25rem;
    font-weight: bold;
    margin-bottom: 0.5rem;
}
```

### Usage

```rust
use stylance::css;

#[css(class = "card, title")]
pub struct Card;

#[component]
fn MyCard(title: String, children: Children) -> impl IntoView {
    view! {
        <div class=Card::card>
            <h3 class=Card::title>{title}</h3>
            {children}
        </div>
    }
}
```

Stylance generates unique class names at compile time, preventing style leaks.

## CSS Modules (Manual Approach)

Use unique prefixed class names or hash-based class names:

```rust
fn class_name(component: &str, name: &str) -> String {
    format!("{}__{}", component, name)
}

#[component]
fn MyComponent() -> impl IntoView {
    let btn = class_name("my-component", "btn");
    let btn_active = class_name("my-component", "btn--active");
    let (active, set_active) = signal(false);

    view! {
        <button
            class=btn.clone()
            class=btn_active.clone()
            class:active=move || active.get()
            on:click=move |_| set_active.update(|a| *a = !*a)
        >
            "Click me"
        </button>
    }
}
```

## Global Styles

### Stylesheet Component

```rust
view! {
    <Stylesheet id="app" href="/style/output.css"/>
}
```

### Inlining CSS

```rust
view! {
    <style>
        "
        .global-class {
            color: red;
        }
        "
    </style>
}
```

### Using `<link>` directly

```rust
view! {
    <link rel="stylesheet" href="/style/output.css"/>
}
```

## Theme / CSS Custom Properties

Define CSS variables and use them reactively:

```css
:root {
    --primary: #3b82f6;
    --bg: #ffffff;
    --text: #1f2937;
}

.dark {
    --primary: #60a5fa;
    --bg: #1f2937;
    --text: #f9fafb;
}
```

```rust
let (dark_mode, set_dark_mode) = signal(false);

view! {
    <div class:dark=move || dark_mode.get()>
        <button
            style:background-color="var(--primary)"
            style:color="var(--text)"
        >
            "Themed button"
        </button>
    </div>
}
```

## Complete Example

```rust
use leptos::*;

#[derive(Clone, Default)]
enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Danger,
}

impl ButtonVariant {
    fn class(&self) -> &'static str {
        match self {
            Self::Primary => "bg-blue-600 text-white hover:bg-blue-700 shadow-sm",
            Self::Secondary => "bg-gray-100 text-gray-700 hover:bg-gray-200 border border-gray-300",
            Self::Danger => "bg-red-600 text-white hover:bg-red-700 shadow-sm",
        }
    }
}

#[component]
fn StyledButton(
    #[prop(optional)] variant: ButtonVariant,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] size: usize,
    on_click: Callback<ev::MouseEvent>,
    children: Children,
) -> impl IntoView {
    let size_class = match size {
        s if s < 14 => "text-sm px-3 py-1.5",
        s if s < 18 => "text-base px-4 py-2",
        _ => "text-lg px-6 py-3",
    };

    view! {
        <button
            class=format!(
                "inline-flex items-center justify-center rounded-md font-medium transition-colors focus:outline-none focus:ring-2 focus:ring-offset-2 {} {}",
                variant.class(),
                size_class
            )}
            class:opacity-50=disabled
            class:cursor-not-allowed=disabled
            class:focus:ring-blue-500=matches!(variant, ButtonVariant::Primary)
            disabled=disabled
            on:click=on_click
        >
            {children}
        </button>
    }
}

#[component]
fn Card(
    title: String,
    #[prop(optional)] highlighted: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <div
            class="rounded-lg border bg-white p-6 shadow-sm transition-all duration-200"
            class:border-yellow-400=highlighted
            class:shadow-yellow-100=highlighted
            class:hover:shadow-md=true
        >
            <h3 class="text-lg font-semibold text-gray-900 mb-3">{title}</h3>
            <div class="text-gray-600">{children}</div>
        </div>
    }
}

#[component]
fn ThemedApp() -> impl IntoView {
    let (count, set_count) = signal(0);
    let (is_dark, set_dark) = signal(false);
    let (selected_card, set_selected_card) = signal(0usize);

    let toggle_dark = Callback::new(move |_| set_dark.update(|d| *d = !*d));
    let increment = Callback::new(move |_| set_count.update(|c| *c += 1));
    let decrement = Callback::new(move |_| set_count.update(|c| *c -= 1));

    view! {
        <div
            class="min-h-screen transition-colors duration-300"
            class:bg-gray-50=move || !is_dark.get()
            class:bg-gray-900=move || is_dark.get()
            class:text-gray-900=move || !is_dark.get()
            class:text-gray-100=move || is_dark.get()
        >
            <Stylesheet id="app" href="/style/output.css"/>

            <header class="flex items-center justify-between p-6">
                <h1 class="text-2xl font-bold">"Themed App"</h1>
                <StyledButton variant=ButtonVariant::Secondary on_click=toggle_dark>
                    {move || if is_dark.get() { "Light Mode" } else { "Dark Mode" }}
                </StyledButton>
            </header>

            <main class="max-w-4xl mx-auto p-6 space-y-6">
                <div class="flex items-center gap-4">
                    <StyledButton variant=ButtonVariant::Primary on_click=decrement disabled=move || count.get() <= 0>
                        "-"
                    </StyledButton>
                    <span
                        class="text-4xl font-mono font-bold tabular-nums"
                        style:color=move || if count.get() > 10 { "#22c55e" } else { "#3b82f6" }
                    >
                        {count}
                    </span>
                    <StyledButton variant=ButtonVariant::Primary on_click=increment>
                        "+"
                    </StyledButton>
                </div>

                <div class="grid grid-cols-1 md:grid-cols-3 gap-4">
                    {(0..3).map(|i| {
                        let is_selected = move || selected_card.get() == i;
                        let select = Callback::new(move |_| set_selected_card.set(i));
                        view! {
                            <Card
                                title=format!("Card {}", i + 1)
                                highlighted=is_selected
                            >
                                <p>"This is card " {i + 1}</p>
                                <StyledButton
                                    variant=if is_selected() { ButtonVariant::Danger } else { ButtonVariant::Secondary }
                                    on_click=select
                                >
                                    {move || if is_selected() { "Deselect" } else { "Select" }}
                                </StyledButton>
                            </Card>
                        }
                    }).collect_view()}
                </div>
            </main>
        </div>
    }
}
```
