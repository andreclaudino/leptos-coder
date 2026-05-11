# Leptos Ecosystem Reference

## UI Component Libraries

### Thaw
https://github.com/thaw-ui/thaw

Full-featured component library with a clean API. Includes buttons, inputs, modals, tables, menus, and more. Supports both light and dark themes.

```toml
thaw = "0.4"
```

### Leptodon
https://github.com/openanalytics/leptodon

Flowbite-inspired component library. Provides accessible, well-styled components following the Flowbite design system.

```toml
leptodon = "0.1"
```

### Rust shadcn/ui
https://shadcn-ui.rustforweb.org

A port of the popular shadcn/ui React library. Copy-paste components into your project, full control over styling.

### Rust/UI
https://github.com/rust-ui/ui

shadcn/ui inspired components built with Tailwind CSS. Designed for Leptos with full TypeScript-like developer experience.

### leptix
https://github.com/leptix/leptix

Accessible, unstyled headless components. Similar to Radix UI for React. Full control over visual styling.

```toml
leptix_primitives = "0.1"
```

---

## Styling

### Stylance
https://github.com/basro/stylance-rs

Scoped CSS modules with compile-time class name mangling. Write CSS/SCSS files, import as typed Rust structs.

```toml
stylance = "0.7"
```

```rust
use stylance::css;

#[css(class = "card, title, body")]
pub struct Card;
```

### Tailwind Fuse
https://github.com/gaucho-labs/tailwind-fuse

Tailwind class fusion utility inspired by cva (class-variance-authority) from shadcn/ui. Create variant-based component styles.

```toml
tailwind_fuse = "0.3"
```

### turf
https://github.com/myFavShrimp/turf

Compile-time SCSS. Write SCSS, get compiled CSS at build time with no runtime dependency.

```toml
turf = "0.4"
```

---

## State Management

### leptos-use
https://leptos-use.rs/

Collection of reactive primitives inspired by react-use and vue-use. Includes browser APIs, utilities, and state helpers.

```toml
leptos-use = "0.15"
```

Key features:
- `use_window_size`, `use_media_query`, `use_cookie`
- `use_debounce`, `use_throttle`, `use_interval`
- `use_local_storage`, `use_session_storage`
- `use_WebSocket`, `use_fetch`

### leptos-tracked
https://docs.rs/leptos-tracked/

Compose signals with fewer closures. Reduces boilerplate in signal-driven components.

### leptos-tea
https://github.com/jquesada2016/leptos-tea

The Elm Architecture (TEA) pattern for Leptos. Model-update-view pattern with message dispatching.

---

## Data

### leptos-struct-table
https://github.com/Synphonyte/leptos-struct-table

Generate tables from struct definitions. Supports sorting, pagination, row selection, and custom rendering.

```toml
leptos_struct_table = "0.14"
```

```rust
#[derive(TableRow, Clone)]
#[table(sortable)]
pub struct User {
    #[table(key)]
    pub id: u32,
    #[table(sortable)]
    pub name: String,
    pub email: String,
}
```

### leptos-fetch
https://github.com/zakstucke/leptos-fetch

Async cache for data fetching. Similar to SWR or React Query. Built-in cache invalidation, deduplication, and error handling.

---

## Icons

### Rust Lucide
https://lucide.rustforweb.org/

Lucide icon toolkit for Leptos. Tree-shakeable icons with consistent API.

```toml
lucide-leptos = "0.1"
```

```rust
use lucide_leptos::{Heart, Settings, Trash2};

view! {
    <Heart class="w-4 h-4"/>
    <Settings class="w-6 h-6"/>
}
```

### phosphor-leptos
https://github.com/SorenHolstHansen/phosphor-leptos

Phosphor icons for Leptos. Flexible icon family with multiple weights (thin, light, regular, bold, fill).

### lepticons
https://github.com/eugener/lepticons

Lucide icons with animation support. Spin, pulse, and bounce presets.

---

## Charts & Visualization

### leptos-chartistry
https://github.com/feral-dot-io/leptos-chartistry

Extensible charting library. Supports line, bar, area, and scatter charts with responsive design and animations.

```toml
leptos_chartistry = "0.1"
```

---

## Maps

### leptos-leaflet
https://github.com/headless-studio/leptos-leaflet

Leaflet map integration for Leptos. Add interactive maps with markers, popups, and tile layers.

```toml
leptos-leaflet = "0.12"
```

### leptos_maplibre
https://github.com/triesap/leptos_maplibre

MapLibre GL integration for Leptos. WebGL-powered maps with vector tiles and 3D terrain.

---

## i18n (Internationalization)

### leptos_i18n
https://github.com/Baptistemontan/leptos_i18n

Compile-time translation library. Generate typed translation keys from YAML/JSON files. Supports plurals, interpolation, and context.

```toml
leptos_i18n = "0.4"
```

```rust
use leptos_i18n::t;

view! {
    <p>{t!(i18n, hello_world)}</p>
    <p>{t!(i18n, greet_user, name = "Alice")}</p>
}
```

### leptos-fluent
https://github.com/mondeja/leptos-fluent

Fluent-based internationalization. Uses Mozilla's Fluent translation system with `.ftl` files.

```toml
leptos-fluent = "0.1"
```

---

## Real-time

### leptos_server_signal
https://github.com/tqwewe/leptos_server_signal

Server signals via WebSocket. Push state changes from server to client in real-time.

### leptos_sse
https://github.com/messense/leptos_sse

Server signals via Server-Sent Events (SSE). Lightweight real-time updates with automatic reconnection.

---

## Tools

### cargo-leptos
https://github.com/leptos-rs/cargo-leptos

Build system for Leptos SSR projects. Handles WASM compilation, CSS processing, Tailwind, and asset bundling.

```bash
cargo install cargo-leptos
cargo leptos watch    # Development
cargo leptos build    # Production
```

### leptosfmt
https://github.com/bram209/leptosfmt

Formatter for Leptos `view!` macros. Opinionated formatting for HTML-like templates in Rust.

```bash
cargo install leptosfmt
leptosfmt src/**/*.rs
```

### trunk
https://trunkrs.dev/

Build tool for WASM applications. Compiles Rust to WASM, bundles assets, serves locally with hot reload.

```bash
cargo install trunk
trunk serve          # Dev server with hot reload
trunk build --release  # Production build
```

---

## Starter Templates

### start-trunk
https://github.com/leptos-rs/start-trunk

CSR template using Trunk. Minimal setup for client-side rendering.

```bash
cargo leptos new --start-trunk my-app
```

### start-axum
https://github.com/leptos-rs/start-axum

SSR template using Axum. Full server-side rendering with hydration.

```bash
cargo leptos new --start-axum my-app
```

### start-axum-workspace
https://github.com/leptos-rs/start-axum-workspace

SSR template with Cargo workspace layout. Separates frontend and server into workspace members.

```bash
cargo leptos new --start-axum-workspace my-app
```

---

## Quick Start Checklist

| Need | Library |
|------|---------|
| Component library | Thaw or leptix |
| Styling | Stylance + Tailwind |
| Browser utilities | leptos-use |
| Data tables | leptos-struct-table |
| Icons | Rust Lucide |
| Charts | leptos-chartistry |
| Maps | leptos-leaflet |
| i18n | leptos_i18n |
| SSR build | cargo-leptos |
| CSR build | trunk |
| Formatting | leptosfmt |
