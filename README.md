# leptos-coder

An [Agent Skill](https://agentskills.io/) for creating, translating, and testing [Leptos](https://leptos.dev/) (Rust) web components and applications.

## Features

- **Builder Pattern Components** — Every component uses a Props struct + Builder struct with `impl Into<X>` methods, allowing all HTML attributes to be configured at build time
- **React/Vue/Svelte Translation** — Comprehensive mapping table and step-by-step examples for converting React components to Leptos (hooks, state, props, events, forms)
- **HTML Ingestion** — 7-step pipeline to decompose HTML pages into reusable Leptos components with exact CSS/JS fidelity
- **Design Spec Ingestion** — Parse JSON (Figma), AST, Markdown, and CSS specifications into Leptos components
- **AST Output** — Document every ingested component with structured property, style, event, and JavaScript translation maps
- **TDD Integration** — Test patterns using `wasm_bindgen_test`, unit tests for business logic, and snapshot tests for rendering
- **Progressive Disclosure** — Core instructions in `SKILL.md` (~200 lines), detailed references loaded on demand (~9,400 lines total)

## Directory Structure

```
leptos-coder/
├── SKILL.md                          # Core instructions (loaded on skill activation)
├── README.md                         # This file
├── AGENTS.md                         # Agent conventions and validation rules
├── references/
│   ├── FUNDAMENTALS.md               # Components, view macro, builder syntax, control flow, slots
│   ├── REACTIVITY.md                 # Signals, memos, effects, derived signals
│   ├── BUILDER_PATTERN.md            # Props/Builder/DTO patterns with complete examples
│   ├── REACT_TRANSLATION.md          # React-to-Leptos mapping + 4 translation examples
│   ├── HTML_INGESTION.md             # HTML ingestion pipeline with product card example
│   ├── DESIGN_SPEC_INGESTION.md      # JSON/AST/Markdown design spec ingestion
│   ├── COMPONENT_AST_OUTPUT.md       # AST format for component documentation
│   ├── TESTING.md                    # wasm_bindgen_test patterns, unit tests, TDD
│   ├── ROUTING.md                    # Router, nested routes, params, guards
│   ├── ASYNC.md                      # Resources, Actions, Suspense, server functions
│   ├── STYLING.md                    # CSS classes, Tailwind, scoped CSS
│   ├── SSR_DEPLOYMENT.md             # CSR/SSR, cargo-leptos, islands, deployment
│   └── ECOSYSTEM.md                  # Curated library reference (Thaw, leptos-use, etc.)
├── assets/
│   ├── component_template.rs         # Builder pattern component skeleton
│   └── dto_trait_template.rs         # DTO trait + struct for API data conversion
└── scripts/
    └── validate.sh                   # cargo test + check + clippy validation
```

## Installation

Copy this skill into your project's `.agents/skills/` directory:

```bash
# Option 1: Clone directly
git clone https://github.com/andreclaudino/leptos-coder.git .agents/skills/leptos-coder

# Option 2: Copy manually
cp -r leptos-coder/ .agents/skills/leptos-coder/
```

The skill follows the [Agent Skills specification](https://agentskills.io/specification). Compatible with Claude Code, GitHub Copilot, and any agent that supports the Agent Skills format.

## Quick Start

Once installed, ask your agent to create a Leptos component:

```
Create a Card component in Leptos with title, description, image, and a click handler.
Use the builder pattern.
```

The skill will activate automatically and guide the agent through:
1. Loading the relevant references (`BUILDER_PATTERN.md`, `FUNDAMENTALS.md`)
2. Creating the Props struct + Builder
3. Implementing the component with element builder syntax
4. Writing tests
5. Validating with `cargo test && cargo check && cargo clippy`

## Reference Guide

| Task | Load This Reference |
|------|-------------------|
| Creating any component | `references/FUNDAMENTALS.md` |
| Working with signals, memos, effects | `references/REACTIVITY.md` |
| Building a builder pattern component | `references/BUILDER_PATTERN.md` |
| Translating React/JSX to Leptos | `references/REACT_TRANSLATION.md` |
| Ingesting HTML pages | `references/HTML_INGESTION.md` |
| Processing Figma/AST specs | `references/DESIGN_SPEC_INGESTION.md` |
| Outputting component AST docs | `references/COMPONENT_AST_OUTPUT.md` |
| Writing tests | `references/TESTING.md` |
| Working with router, routes, params | `references/ROUTING.md` |
| Working with async data, resources | `references/ASYNC.md` |
| Styling (CSS, Tailwind) | `references/STYLING.md` |
| SSR, hydration, deployment | `references/SSR_DEPLOYMENT.md` |
| Finding libraries and tools | `references/ECOSYSTEM.md` |

## Validation

Three test projects were created and validated against this skill:

| Test Project | `cargo check` | `cargo test` | What It Tests |
|---|:---:|:---:|---|
| Builder Pattern Component | 0 warnings | 4/4 passed | Props struct + Builder + element builder syntax |
| React Translation | 0 warnings | 10/10 passed | useState/useEffect/useMemo -> signal/Effect/Memo |
| HTML Ingestion | 0 warnings | 5/5 passed | HTML -> Component decomposition + DTO pattern |

## Compatibility

- **Leptos**: 0.8.x
- **Rust**: stable or nightly
- **Rendering modes**: CSR (Trunk), SSR (cargo-leptos), Islands
- **Agent platforms**: Claude Code, GitHub Copilot, OpenAI Codex, any Agent Skills-compatible agent

## License

MIT
