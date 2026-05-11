# Leptos Router Reference (v0.8.x)

## Setup

```toml
[dependencies]
leptos = { version = "0.8", features = ["csr"] }
leptos_router = { version = "0.8", features = ["csr"] }
```

## Core Components

| Component | Purpose |
|-----------|---------|
| `<Router>` | Wraps the app, provides routing context |
| `<Routes>` | Defines the route tree |
| `<Route>` | Single route definition |
| `<ParentRoute>` | Nested route with shared layout |
| `<A>` | Navigation link (prevents full page reload) |
| `<Form>` | Progressive enhancement form |
| `<Redirect>` | Redirect to another route |

## Route Definition

```rust
#[component]
pub fn App() -> impl IntoView {
    view! {
        <Router>
            <Routes>
                <Route path="/" view=HomePage/>
                <Route path="/about" view=AboutPage/>
                <ParentRoute path="/users" view=UsersLayout>
                    <Route path="/" view=UsersList/>
                    <Route path=":id" view=UserDetail/>
                </ParentRoute>
                <Route path="/*any" view=NotFound/>
            </Routes>
        </Router>
    }
}
```

Key points:
- Routes are matched top-to-bottom; order matters.
- `/*any` is a catch-all for 404 pages.
- `<ParentRoute>` renders its `view` as a layout, with child routes rendered via `<Outlet/>`.

## ParentRoute with Outlet

```rust
#[component]
fn UsersLayout() -> impl IntoView {
    view! {
        <nav>
            <A href="/users">"Users"</A>
        </nav>
        <main>
            <Outlet/>
        </main>
    }
}
```

## Route Params

```rust
use leptos_router::Params;

#[derive(Params, Clone, Debug)]
struct UserParams {
    id: String,
}

#[component]
fn UserDetail() -> impl IntoView {
    let params = use_params::<UserParams>();
    view! {
        <p>"User ID: " {move || params.with(|p| p.as_ref().map(|p| p.id.clone()))}</p>
    }
}
```

Multiple params:

```rust
#[derive(Params, Clone, Debug)]
struct PostParams {
    user_id: String,
    post_id: String,
}

// Route: path="/users/:user_id/posts/:post_id"
```

## Query Params

```rust
use leptos_router::use_query_map;

#[component]
fn ItemsPage() -> impl IntoView {
    let query = use_query_map();
    let page = move || {
        query.with(|q| {
            q.get("page")
                .and_then(|p| p.parse::<i32>().ok())
                .unwrap_or(1)
        })
    };
    let filter = move || {
        query.with(|q| q.get("filter").cloned().unwrap_or_default())
    };

    view! {
        <p>"Page: " {page} ", Filter: " {filter}</p>
    }
}
```

## Navigation

### use_navigate

```rust
use leptos_router::use_navigate;

#[component]
fn MyComponent() -> impl IntoView {
    let navigate = use_navigate();

    let go_home = move |_| {
        navigate("/", NavigateOptions::default());
    };

    let go_with_replace = move |_| {
        navigate("/dashboard", NavigateOptions {
            replace: true,
            ..Default::default()
        });
    };

    view! {
        <button on:click=go_home>"Home"</button>
        <button on:click=go_with_replace>"Dashboard (replace)"</button>
    }
}
```

### A Component

```rust
view! {
    <A href="/about">"About"</A>
    <A href="/users/42" attr:class="nav-link">"User 42"</A>
    <A href="/external" exact>"Exact match only"</A>
}
```

## Route Guards

Protect routes with conditional access:

```rust
#[component]
fn App() -> impl IntoView {
    let is_authenticated = create_server_signal::<bool>("is_authenticated")
        .unwrap_orignal();

    view! {
        <Router>
            <Routes>
                <Route path="/" view=HomePage/>
                <Route path="/admin" view=AdminPage
                    condition=move || is_authenticated.get()
                    redirect_path=|| "/login".to_string()
                />
                <Route path="/login" view=LoginPage/>
            </Routes>
        </Router>
    }
}
```

Custom guard pattern with `<A>`:

```rust
#[component]
fn ProtectedLink() -> impl IntoView {
    let navigate = use_navigate();
    let is_auth = expect_context::<AuthState>();

    let handle_click = move |ev: ev::MouseEvent| {
        ev.prevent_default();
        if is_auth.is_logged_in() {
            navigate("/dashboard", NavigateOptions::default());
        } else {
            navigate("/login", NavigateOptions::default());
        }
    };

    view! {
        <a href="/dashboard" on:click=handle_click>"Dashboard"</a>
    }
}
```

## Form with Progressive Enhancement

```rust
use leptos_router::{Form, ActionForm};

#[component]
fn CreateItemForm() -> impl IntoView {
    let action = ServerAction::<CreateItem>::new();

    view! {
        <ActionForm action=action class="space-y-4">
            <input type="text" name="title" placeholder="Title"/>
            <input type="text" name="description" placeholder="Description"/>
            <button type="submit">"Create"</button>
        </ActionForm>
    }
}
```

## Redirect

```rust
view! {
    <Router>
        <Routes>
            <Route path="/old-path" view=|| view! { <Redirect path="/new-path"/> }/>
            <Route path="/new-path" view=NewPage/>
        </Routes>
    </Router>
}
```

## Complete Example

```rust
use leptos::*;
use leptos_router::*;

#[derive(Clone, Debug, Params)]
struct UserParams {
    id: String,
}

#[component]
fn App() -> impl IntoView {
    let is_auth = create_rw_signal(false);

    provide_context(is_auth);

    view! {
        <Router>
            <nav class="flex gap-4 p-4">
                <A href="/">"Home"</A>
                <A href="/about">"About"</A>
                <A href="/users">"Users"</A>
                <A href="/settings">"Settings"</A>
                <button on:click=move |_| is_auth.set(true)>"Login"</button>
            </nav>
            <Routes>
                <Route path="/" view=HomePage/>
                <Route path="/about" view=AboutPage/>
                <ParentRoute path="/users" view=UsersLayout>
                    <Route path="/" view=UsersList/>
                    <Route path=":id" view=UserDetail/>
                </ParentRoute>
                <Route path="/settings" view=SettingsPage
                    condition=move || is_auth.get()
                    redirect_path=|| "/".to_string()
                />
                <Route path="/*any" view=NotFound/>
            </Routes>
        </Router>
    }
}

#[component]
fn HomePage() -> impl IntoView {
    view! {
        <h1>"Welcome"</h1>
        <p>"This is the home page."</p>
    }
}

#[component]
fn AboutPage() -> impl IntoView {
    view! {
        <h1>"About"</h1>
        <p>"About this application."</p>
    }
}

#[component]
fn UsersLayout() -> impl IntoView {
    view! {
        <div class="flex">
            <aside class="w-64 p-4 bg-gray-100">
                <h2>"Users Menu"</h2>
                <A href="/users">"All Users"</A>
            </aside>
            <main class="flex-1 p-4">
                <Outlet/>
            </main>
        </div>
    }
}

#[component]
fn UsersList() -> impl IntoView {
    let query = use_query_map();
    let page = move || {
        query.with(|q| q.get("page").and_then(|p| p.parse::<u32>().ok()).unwrap_or(1))
    };

    let users = Resource::new(page, |page| async move {
        fetch_users(page).await
    });

    view! {
        <h2>"Users (Page " {page} ")"</h2>
        <Suspense fallback=move || view! { <p>"Loading users..."</p> }>
            {move || users.get().map(|u| view! {
                <ul>
                    {u.into_iter().map(|user| view! {
                        <li>
                            <A href=format!("/users/{}", user.id)>{&user.name}</A>
                        </li>
                    }).collect_view()}
                </ul>
            })}
        </Suspense>
        <div class="flex gap-2 mt-4">
            <A href=format!("/users?page={}", page() - 1) class:invisible=move || page() <= 1>"Previous"</A>
            <A href=format!("/users?page={}", page() + 1)>"Next"</A>
        </div>
    }
}

#[component]
fn UserDetail() -> impl IntoView {
    let params = use_params::<UserParams>();
    let id = move || params.with(|p| p.as_ref().map(|p| p.id.clone()).unwrap_or_default());

    let user = Resource::new(id, |id| async move {
        fetch_user(&id).await
    });

    view! {
        <Suspense fallback=move || view! { <p>"Loading user..."</p> }>
            {move || user.get().map(|u| view! {
                <div>
                    <h2>{&u.name}</h2>
                    <p>{&u.email}</p>
                    <A href="/users">"Back to users"</A>
                </div>
            })}
        </Suspense>
    }
}

#[component]
fn SettingsPage() -> impl IntoView {
    view! {
        <h1>"Settings"</h1>
        <p>"Protected settings page."</p>
    }
}

#[component]
fn NotFound() -> impl IntoView {
    view! {
        <h1>"404"</h1>
        <p>"Page not found."</p>
        <A href="/">"Go home"</A>
    }
}

// Stub types for the example
#[derive(Clone)]
struct User {
    id: String,
    name: String,
    email: String,
}

async fn fetch_users(_page: u32) -> Vec<User> {
    vec![
        User { id: "1".into(), name: "Alice".into(), email: "alice@example.com".into() },
        User { id: "2".into(), name: "Bob".into(), email: "bob@example.com".into() },
    ]
}

async fn fetch_user(id: &str) -> User {
    User {
        id: id.into(),
        name: format!("User {}", id),
        email: format!("user{}@example.com", id),
    }
}
```
