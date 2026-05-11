---
name: leptos-coder
description: Creates, translates, and manages Leptos (Rust) web components and applications. Use when building UI components with Leptos, converting React/Vue/Svelte/HTML/JSX to Leptos, ingesting HTML pages into Leptos components, translating JavaScript logic to Rust, processing design specs (Figma, AST, JSON, Markdown) into Leptos code, or writing tests for Leptos components. Supports builder pattern, signals, resources, actions, routing, SSR, and full-stack development.
metadata:
  version: "1.0"
  leptos-version: "0.8.x"
---

# Leptos Coder

Full-stack skill for creating, translating, and testing [Leptos](https://leptos.dev/) components and applications in Rust.

## Mandatory Rules

1. **Builder Pattern**: Every component MUST use builder pattern. See [references/BUILDER_PATTERN.md](references/BUILDER_PATTERN.md).
2. **Zero Warnings**: `cargo check` must produce zero warnings. Fix all clippy lints.
3. **TDD**: Use the `tdd` skill. Every component needs unit tests + component tests.
4. **Validation Commands** (run after EVERY code change):
   ```bash
   cargo test
   cargo check
   cargo clippy -- -D warnings
   ```
5. **Images**: Use `https://placehold.co/{width}x{height}/{bg}/{fg}?text={label}` unless a specific image is provided.
6. **No comments**: Do not add comments to code unless explicitly requested.

## Workflow Checklist

- [ ] Analyze requirements / input source (description, HTML, React, design spec, AST)
- [ ] Load relevant reference files (see "When to Load References" below)
- [ ] Design component structure (props, signals, events, slots)
- [ ] Create DTO trait + struct for complex data (if applicable)
- [ ] Implement component with builder pattern
- [ ] Implement tests (unit + component)
- [ ] Run `cargo test && cargo check && cargo clippy -- -D warnings`
- [ ] Fix any errors/warnings until all pass

## When to Load References

Load the reference file when the task matches:

| Task | Reference File |
|------|---------------|
| Creating any component | [references/FUNDAMENTALS.md](references/FUNDAMENTALS.md) |
| Working with signals, memos, effects | [references/REACTIVITY.md](references/REACTIVITY.md) |
| Building a component with builder pattern | [references/BUILDER_PATTERN.md](references/BUILDER_PATTERN.md) |
| Translating React/JSX/Vue/Svelte to Leptos | [references/REACT_TRANSLATION.md](references/REACT_TRANSLATION.md) |
| Ingesting HTML pages into components | [references/HTML_INGESTION.md](references/HTML_INGESTION.md) |
| Processing Figma/Adobe XD/AST specs | [references/DESIGN_SPEC_INGESTION.md](references/DESIGN_SPEC_INGESTION.md) |
| Outputting component AST documentation | [references/COMPONENT_AST_OUTPUT.md](references/COMPONENT_AST_OUTPUT.md) |
| Writing tests | [references/TESTING.md](references/TESTING.md) |
| Working with router, nested routes, params | [references/ROUTING.md](references/ROUTING.md) |
| Working with async data, resources, actions | [references/ASYNC.md](references/ASYNC.md) |
| Styling (CSS, Tailwind, scoped) | [references/STYLING.md](references/STYLING.md) |
| SSR, hydration, cargo-leptos, islands | [references/SSR_DEPLOYMENT.md](references/SSR_DEPLOYMENT.md) |
| Finding libraries and tools | [references/ECOSYSTEM.md](references/ECOSYSTEM.md) |

Use templates from `assets/`:
- [assets/component_template.rs](assets/component_template.rs) - Builder pattern component skeleton
- [assets/dto_trait_template.rs](assets/dto_trait_template.rs) - DTO trait + struct for data conversion
- [assets/test_template.rs](assets/test_template.rs) - Test skeleton for components

Run validation: `scripts/validate.sh`

## Component Builder Pattern (Quick Reference)

Every component MUST follow this structure:

```rust
#[derive(Clone)]
pub struct MyComponentProps {
    pub title: String,
    pub on_click: Option<Callback<MouseEvent>>,
    pub class: Option<String>,
    pub style: Option<String>,
}

impl MyComponentProps {
    pub fn builder() -> MyComponentPropsBuilder {
        MyComponentPropsBuilder::default()
    }
}

#[derive(Default)]
pub struct MyComponentPropsBuilder {
    title: Option<String>,
    on_click: Option<Callback<MouseEvent>>,
    class: Option<String>,
    style: Option<String>,
}

impl MyComponentPropsBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }
    pub fn on_click(mut self, f: impl Fn(MouseEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(Box::new(f)));
        self
    }
    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }
    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = Some(style.into());
        self
    }
    pub fn build(self) -> MyComponentProps {
        MyComponentProps {
            title: self.title.unwrap_or_default(),
            on_click: self.on_click,
            class: self.class,
            style: self.style,
        }
    }
}

pub fn MyComponent(props: MyComponentProps) -> impl IntoView {
    div()
        .attr("class", props.class)
        .attr("style", props.style)
        .child(h1().child(props.title))
}
```

For reactive props (bound to external signals), accept `impl Fn() -> T` closures:

```rust
pub struct ReactiveCardProps {
    pub title: Box<dyn Fn() -> String>,
    pub count: Box<dyn Fn() -> i32>,
}
```

For complex data from APIs, use the DTO pattern in [assets/dto_trait_template.rs](assets/dto_trait_template.rs).

## HTML Ingestion Pipeline (Quick Reference)

When ingesting an HTML page:

1. Parse the full HTML (tags, attributes, hierarchy, CSS, JS)
2. Identify single-occurrence components (header, footer, nav) vs repeated (cards, list items)
3. Extract all CSS inline/styles, preserve exact dimensions and colors
4. Extract all JavaScript (event listeners, fetches, state mutations)
5. Output component AST (see [references/COMPONENT_AST_OUTPUT.md](references/COMPONENT_AST_OUTPUT.md))
6. Generate Leptos code with builder pattern
7. Output associated JS as comments for later Rust translation

**Fidelity rule**: Replicate EXACTLY sizes, texts, styles unless told otherwise. Builder pattern allows overriding at build time without modifying the component core.

## React Translation (Quick Reference)

| React | Leptos |
|-------|--------|
| `useState(init)` | `signal(init)` |
| `useEffect(fn, deps)` | `Effect::new(move \|_\| ...)` |
| `useMemo(fn, deps)` | `Memo::new(move \|_\| ...)` |
| `useCallback(fn, deps)` | Closure (signals are `Copy`) |
| `useContext(Context)` | `use_context::<T>()` |
| `useRef(init)` | `NodeRef::<T>::new()` |
| `useReducer(reducer, init)` | `signal()` + struct with update methods |
| Props | `#[component]` function params |
| `{children}` | `children` prop |
| `condition && <Comp/>` | `Show` or `.then(\|\| ...)` |
| `list.map(item => ...)` | `For` with `key` |
| `<form onSubmit>` | `on:submit` or `<ActionForm>` |
| `<ErrorBoundary>` | `<ErrorBoundary>` |
| `<Suspense>` | `<Suspense>` |

See [references/REACT_TRANSLATION.md](references/REACT_TRANSLATION.md) for detailed examples.

## Gotchas

- Signals store `Send + Sync` types. For `!Send` browser types, use `signal_local()` / `RwSignal::new_local()`.
- Component tests MUST call `tick().await` after DOM mutations to let reactive effects propagate.
- `wasm_bindgen_test` requires `wasm_bindgen_test_configure!(run_in_browser);` at module level.
- Use `NodeRef::<HtmlElement>::new()` for DOM refs, NOT `web_sys` directly in component body.
- In `For` components, the `key` function MUST return a unique, stable key for each item.
- `ReadSignal` / `WriteSignal` are `Copy`. You can move them into closures freely.
- `RwSignal` is also `Copy` but combines read+write. Prefer `signal()` for read-write segregation.
- `Effect::new()` should NOT write to other signals (causes reactivity spaghetti). Use derived signals instead.
- `cargo-leptos` is for SSR. `trunk` is for CSR-only apps.
- Leptos view macro uses RSX (Rust syntax, NOT JSX). Strings are `"quoted"`, not `{braced}`.
- The `class:` directive binds classes reactively: `class:hidden=move || is_hidden.get()`.
- `prop:checked` for checkbox, `prop:value` for input. Use `prop:` not `attr:` for DOM properties.
- When using SSR with `Resource`, the fetcher closure signals are untracked (only source signals are tracked).

## Cargo.toml Dependencies (CSR)

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
wasm-bindgen = "0.2"
web-sys = { version = "0.3", features = ["HtmlElement", "HtmlInputElement", "MouseEvent", "KeyboardEvent", "Event", "Window", "Document", "Storage"] }
js-sys = "0.3"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
wasm-bindgen-test = "0.3"

[dev-dependencies]
wasm-bindgen-test = "0.3"
```
