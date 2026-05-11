# Leptos SSR & Deployment Reference (v0.8.x)

## CSR with Trunk

The simplest deployment: compile Rust to WebAssembly, serve static files.

### Setup

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2021"

[dependencies]
leptos = { version = "0.8", features = ["csr"] }

[dev-dependencies]
wasm-bindgen-test = "0.3"
```

### Development

```bash
trunk serve --open
```

### Production Build

```bash
trunk build --release
```

Output goes to `dist/`. Deploy to any static host (Netlify, Vercel, GitHub Pages, S3, etc.).

### Trunk Configuration (Trunk.toml)

```toml
[build]
target = "index.html"
release = false

[watch]
ignore = ["dist"]

[serve]
address = "127.0.0.1"
port = 8080
```

## SSR with cargo-leptos

Server-side rendering with hydration. Requires a server (Axum, Actix, or custom).

### Project Structure (Workspace)

```
my-app/
├── Cargo.toml              # workspace root
├── frontend/               # shared UI code (lib)
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs          # re-exports
│       ├── components/
│       ├── pages/
│       └── app.rs
├── server/                 # server binary
│   ├── Cargo.toml
│   └── src/
│       └── main.rs
└── assets/                 # static assets (CSS, images, etc.)
    ├── style.css
    └── icons/
```

### Workspace Cargo.toml

```toml
[workspace]
resolver = "2"
members = ["frontend", "server"]
```

### Frontend Cargo.toml

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2021"
lib = true

[dependencies]
leptos = { version = "0.8", features = ["ssr", "serde"] }
leptos_router = { version = "0.8", features = ["ssr"] }
serde = { version = "1", features = ["derive"] }
wasm-bindgen = "0.2"

[features]
default = ["hydrate"]
csr = ["leptos/csr", "leptos_router/csr"]
ssr = ["leptos/ssr", "leptos_router/ssr"]
hydrate = ["leptos/hydrate", "leptos_router/hydrate"]

[package.metadata.leptos]
# The name used by wasm-bindgen/generated JS
# Must match the lib name
lib-package = "my-app"
lib-features = ["hydrate"]
lib-profile-release = "wasm-release"

[profile.wasm-release]
inherits = "release"
opt-level = "z"
lto = true
codegen-units = 1
```

### Server Cargo.toml

```toml
[package]
name = "my-app-server"
version = "0.1.0"
edition = "2021"

[dependencies]
my-app = { path = "../frontend", features = ["ssr"] }
axum = { version = "0.7", features = ["macros"] }
leptos_axum = "0.8"
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
tower = "0.4"
tower-http = { version = "0.5", features = ["fs", "cors"] }
sqlx = { version = "0.7", features = ["runtime-tokio", "postgres"] }

[package.metadata.leptos]
bin-package = "my-app-server"
bin-features = ["ssr"]
bin-target = "main"
assets-dir = "assets"
```

### Server main.rs

```rust
use axum::{routing::get, Router};
use leptos_axum::{generate_route_list, LeptosRoutes};
use my_app::app::App;

#[tokio::main]
async fn main() {
    let conf = get_configuration(None).await.unwrap();
    let addr = conf.leptos_options.site_addr;
    let leptos_options = conf.leptos_options;
    let routes = generate_route_list(App);

    let app = Router::new()
        .route("/api/*fn_name", get(leptos_axum::handle_server_fns))
        .leptos_routes_with_handler(routes, get(leptos_axum::render_app_async))
        .with_leptos_options(leptos_options)
        .fallback(leptos_axum::file_and_error_handler)
        .layer(tower_http::cors::CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

### Frontend lib.rs

```rust
pub mod app;
pub mod components;
pub mod pages;

// Server function modules
#[cfg(feature = "ssr")]
pub mod server;

// Re-export server functions
pub use server::*;
```

### Frontend app.rs

```rust
use leptos::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <Stylesheet id="leptos" href="/pkg/my-app.css"/>
        <Title text="My App"/>
        <Router>
            <Routes>
                <Route path="/" view=HomePage/>
                <Route path="/about" view=AboutPage/>
                <Route path="/*any" view=NotFound/>
            </Routes>
        </Router>
    }
}
```

## SSR Rendering Modes

### AsyncOutOfOrder (Default)

Streams HTML as each component's async data resolves. Fastest Time-to-First-Byte.

```rust
// In server main.rs
.leptos_routes_with_handler(routes, get(leptos_axum::render_app_async))
```

### Async

Waits for all async resources to resolve, then sends complete HTML.

```rust
.leptos_routes_with_handler(routes, get(leptos_axum::render_app_async_with_context))
```

### InOrder

Renders top-to-bottom, waiting for each section before moving to the next.

```rust
// Set in LeptosOptions or use specific handler
```

## Hydration

After SSR, the browser receives HTML and the WASM bundle hydrates it:
- Event listeners are attached
- Reactive signals take over
- The page becomes interactive

### Common Hydration Pitfalls

1. **Mismatched HTML**: Server and client must produce identical initial HTML
2. **Random values**: Use `create_effect` for random values, not directly in the view
3. **Browser-only APIs**: Guard with `cfg!(feature = "ssr")` or `on_mount`

```rust
// WRONG: produces different HTML on server vs client
view! {
    <p>{format!("Random: {}", rand::random::<u32>())}</p>
}

// CORRECT: defer random values to client
let (rand_val, set_rand_val) = signal(0u32);
on_mount(move || {
    set_rand_val.set(rand::random());
});
view! {
    <p>"Random: " {rand_val}</p>
}
```

### Browser-Only Code

```rust
#[component]
fn BrowserFeature() -> impl IntoView {
    let (window_width, set_width) = signal(0u32);

    on_mount(move || {
        let closure = Closure::wrap(Box::new(move |e: web_sys::Event| {
            let window = web_sys::window().unwrap();
            set_width.set(window.inner_width().unwrap().as_f64().unwrap() as u32);
        }) as Box<dyn Fn(_)>);
        window().add_event_listener_with_callback("resize", closure.as_ref().unchecked_ref()).unwrap();
        closure.forget();
    });

    view! {
        <p>"Window width: " {window_width}</p>
    }
}
```

## Islands Architecture

Hydrate only specific interactive components, leaving the rest as static HTML.

### Setup

```toml
leptos = { version = "0.8", features = ["islands"] }
```

### Usage

```rust
#[component]
pub fn Page() -> impl IntoView {
    view! {
        <html>
            <head>
                <Stylesheet id="leptos" href="/pkg/islands.css"/>
                <Title text="Islands App"/>
            </head>
            <body>
                <header>
                    <h1>"My Islands App"</h1>
                    // Static HTML, no hydration needed
                    <p>"This content is server-rendered only."</p>
                </header>
                <main>
                    // This component IS hydrated
                    <Island>
                        <InteractiveWidget/>
                    </Island>
                </main>
            </body>
        </html>
    }
}

#[island]
fn InteractiveWidget() -> impl IntoView {
    let (count, set_count) = signal(0);
    view! {
        <div>
            <p>"Count: " {count}</p>
            <button on:click=move |_| set_count.update(|n| *n += 1)>"+" </button>
        </div>
    }
}
```

### Islands with Props

```rust
#[island]
fn Counter(
    #[prop(default = 0)] initial: i32,
) -> impl IntoView {
    let (count, set_count) = signal(initial);
    view! {
        <button on:click=move |_| set_count.update(|n| *n += 1)>
            {count}
        </button>
    }
}
```

## Deployment

### CSR (Static Files)

Build and deploy the `dist/` directory to any static host:

```bash
trunk build --release
# Deploy dist/ to:
# - Netlify: drag & drop or CLI
# - Vercel: vercel deploy
# - GitHub Pages: push to gh-pages branch
# - S3 + CloudFront: aws s3 sync dist/ s3://bucket
# - Nginx: serve from /var/www/html
```

Nginx config for SPA:

```nginx
server {
    listen 80;
    root /var/www/dist;
    index index.html;

    location / {
        try_files $uri $uri/ /index.html;
    }

    location /pkg {
        # WASM and JS bundles
        expires 1y;
        add_header Cache-Control "public, immutable";
    }
}
```

### SSR (Docker + Axum)

Dockerfile:

```dockerfile
FROM rust:1.83 AS builder
WORKDIR /app

# Build WASM (requires trunk)
RUN curl -sSL https://github.com/thedodd/trunk/releases/download/v0.19.0/trunk-x86_64-unknown-linux-gnu.tar.gz | tar -xzf -
ENV PATH="/app:$PATH"

COPY . .
RUN cargo install cargo-leptos --locked
RUN cargo leptos build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y ca-certificates libssl3 && rm -rf /var/lib/apt/lists/*

WORKDIR /app
COPY --from=builder /app/target/release/my-app-server /app/server
COPY --from=builder /app/target/site /app/site

ENV LEPTOS_SITE_ROOT=/app/site
ENV LEPTOS_SITE_ADDR=0.0.0.0:8080

EXPOSE 8080
CMD ["./server"]
```

### SSR with Axum on a VPS

```bash
# Build
cargo leptos build --release

# Run
LEPTOS_SITE_ADDR=0.0.0.0:8080 \
LEPTOS_SITE_ROOT=./target/site \
./target/release/my-app-server
```

### Environment Variables

| Variable | Description |
|----------|-------------|
| `LEPTOS_SITE_ADDR` | Server bind address (e.g., `0.0.0.0:3000`) |
| `LEPTOS_SITE_ROOT` | Path to static assets |
| `LEPTOS_ENV` | `production` or `dev` |
| `DATABASE_URL` | Database connection string |
| `RUST_LOG` | Logging level (e.g., `my_app=debug,tower_http=debug`) |

## Complete Example: SSR Project Structure

```
my-ssr-app/
├── Cargo.toml
├── frontend/
│   ├── Cargo.toml
│   └── src/
│       ├── lib.rs
│       ├── app.rs
│       ├── components/
│       │   ├── mod.rs
│       │   └── header.rs
│       ├── pages/
│       │   ├── mod.rs
│       │   ├── home.rs
│       │   └── about.rs
│       └── server_fn.rs
├── server/
│   ├── Cargo.toml
│   └── src/
│       ├── main.rs
│       ├── db.rs
│       └── auth.rs
├── assets/
│   ├── style.css
│   └── favicon.ico
└── tests/
    └── integration.rs
```

`Cargo.toml` (workspace):

```toml
[workspace]
resolver = "2"
members = ["frontend", "server"]

[workspace.dependencies]
leptos = "0.8"
leptos_router = "0.8"
leptos_axum = "0.8"
serde = "1"
tokio = "1"
axum = "0.7"
```

`frontend/src/app.rs`:

```rust
use crate::pages::{home::HomePage, about::AboutPage};
use leptos::*;
use leptos_router::*;

#[component]
pub fn App() -> impl IntoView {
    provide_meta_context();
    view! {
        <!DOCTYPE html>
        <html lang="en">
            <head>
                <meta charset="utf-8"/>
                <meta name="viewport" content="width=device-width, initial-scale=1"/>
                <Stylesheet id="leptos" href="/pkg/my-ssr-app.css"/>
                <Title text="My SSR App"/>
            </head>
            <body class="bg-white text-gray-900">
                <Router>
                    <nav class="flex gap-4 p-4 border-b">
                        <A href="/" class="font-bold">"Home"</A>
                        <A href="/about">"About"</A>
                    </nav>
                    <main class="max-w-4xl mx-auto p-6">
                        <Routes>
                            <Route path="/" view=HomePage/>
                            <Route path="/about" view=AboutPage/>
                            <Route path="/*any" view=|| view! { <h1>"404"</h1> }/>
                        </Routes>
                    </main>
                </Router>
            </body>
        </html>
    }
}
```

`server/src/main.rs`:

```rust
use axum::Router;
use leptos_axum::{generate_route_list, LeptosRoutes};
use my_ssr_app::app::App;

#[tokio::main]
async fn main() {
    let conf = get_configuration(None).await.unwrap();
    let leptos_options = conf.leptos_options;
    let addr = leptos_options.site_addr;
    let routes = generate_route_list(App);

    let app = Router::new()
        .route("/api/*fn_name", axum::routing::get(leptos_axum::handle_server_fns))
        .route("/api/*fn_name", axum::routing::post(leptos_axum::handle_server_fns))
        .leptos_routes_with_handler(routes, axum::routing::get(leptos_axum::render_app_async))
        .with_leptos_options(leptos_options)
        .fallback(leptos_axum::file_and_error_handler)
        .layer(tower_http::cors::CorsLayer::permissive());

    tracing::info!("listening on http://{}", addr);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app.into_make_service()).await.unwrap();
}
```

### Running Locally

```bash
cargo install cargo-leptos
cargo leptos watch
```

### Building for Production

```bash
cargo leptos build --release
LEPTOS_SITE_ROOT=./target/site ./target/release/my-ssr-app-server
```
