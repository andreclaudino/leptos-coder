# AGENTS.md

Conventions and rules for agents working with this skill.

## Mandatory Validation

Run these commands after EVERY code change. All must pass before proceeding:

```bash
cargo test
cargo check
cargo clippy -- -D warnings
```

For Leptos SSR projects, also run:

```bash
cargo leptos watch test
```

## Code Rules

1. **Builder Pattern**: Every component MUST use a Props struct + Builder struct + `build()` method. No exceptions.
2. **Zero Warnings**: `cargo check` and `cargo clippy -- -D warnings` must produce zero warnings.
3. **No Comments**: Do not add comments to code unless explicitly requested by the user.
4. **TDD**: Write tests first (unit tests for business logic, `wasm_bindgen_test` for component tests).
5. **Images**: Use `https://placehold.co/{width}x{height}/{bg}/{fg}?text={label}` for placeholder images.
6. **All content in English**: All code, comments (when requested), and documentation must be in English.

## Project Structure Convention

```
src/
├── lib.rs              # Components, DTOs, re-exports
├── main.rs             # mount_to_body() entry point
└── components/
    ├── mod.rs
    ├── button.rs       # ButtonProps + ButtonPropsBuilder + button()
    ├── card.rs         # CardProps + CardPropsBuilder + card()
    └── ...
tests/
├── builder_test.rs     # Unit tests for builder logic
├── component_test.rs   # wasm_bindgen_test for components
└── business_test.rs    # Unit tests for DTO/business logic
```

## Component Convention

Every component follows this pattern:

```rust
#[derive(Clone, Debug)]
pub struct ComponentNameProps { /* fields */ }

impl ComponentNameProps {
    pub fn builder() -> ComponentNamePropsBuilder { /* ... */ }
}

#[derive(Default)]
pub struct ComponentNamePropsBuilder { /* option fields */ }

impl ComponentNamePropsBuilder {
    // Each field gets a builder method with impl Into<X>
    pub fn field_name(mut self, value: impl Into<X>) -> Self { /* ... */ }
    pub fn build(self) -> ComponentNameProps { /* ... */ }
}

pub fn component_name(props: ComponentNameProps) -> impl IntoView {
    // Use element builder syntax: div(), .child(), .on(), .attr()
}
```

## DTO Convention

For components that receive data from APIs:

```rust
pub trait IntoComponentData {
    fn into_component_data(&self) -> ComponentData;
}

#[derive(Clone, Debug)]
pub struct ComponentData { /* normalized fields */ }

// Implement for each API response type
impl IntoComponentData for ApiResponse { /* ... */ }
```

## Where to Find Things

| Need | Location |
|------|----------|
| Component creation patterns | `references/FUNDAMENTALS.md` |
| Signal/Memo/Effect API | `references/REACTIVITY.md` |
| Builder pattern spec | `references/BUILDER_PATTERN.md` |
| React-to-Leptos mapping | `references/REACT_TRANSLATION.md` |
| HTML ingestion pipeline | `references/HTML_INGESTION.md` |
| Design spec ingestion | `references/DESIGN_SPEC_INGESTION.md` |
| AST output format | `references/COMPONENT_AST_OUTPUT.md` |
| Testing patterns | `references/TESTING.md` |
| Router usage | `references/ROUTING.md` |
| Async patterns | `references/ASYNC.md` |
| CSS/Styling | `references/STYLING.md` |
| SSR/Deployment | `references/SSR_DEPLOYMENT.md` |
| Ecosystem libraries | `references/ECOSYSTEM.md` |
| Component skeleton | `assets/component_template.rs` |
| DTO trait skeleton | `assets/dto_trait_template.rs` |
| Validation script | `scripts/validate.sh` |

## Gotchas

- Signals require `Send + Sync` types. Use `signal_local()` for `!Send` browser types.
- Always call `tick().await` in tests after DOM mutations.
- `prop:checked` and `prop:value` for DOM properties, NOT `attr:`.
- Leptos RSX uses `"quoted strings"`, not `{braced expressions}` for static text.
- `ReadSignal`/`WriteSignal`/`RwSignal` are all `Copy` — no stale closure issues.
- Never write to signals inside `Effect::new()`. Use derived signals instead.
