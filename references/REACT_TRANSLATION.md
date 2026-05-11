# React to Leptos Translation Guide

Complete reference for translating React patterns to Leptos (v0.8.x).

---

## Mapping Table

| React | Leptos | Notes |
|-------|--------|-------|
| `useState(init)` | `signal(init)` | Returns `(ReadSignal, WriteSignal)` |
| `const [val, setVal] = useState(0)` | `let (val, set_val) = signal(0);` | Signals are Copy |
| `useEffect(fn, deps)` | `Effect::new(move \|\_ \| ...)` | Auto-tracks signal reads |
| `useMemo(fn, deps)` | `Memo::new(move \|\_ \| ...)` | Cached derived value |
| `useCallback(fn, deps)` | Just use a closure | Signals are Copy, no stale closure |
| `useContext(Context)` | `provide_context(val)` / `use_context::<T>()` | |
| `useRef(init)` | `NodeRef::<T>::new()` | Access DOM elements |
| `useReducer(reducer, init)` | `signal(InitState)` + update methods | |
| Props interface | `#[component]` fn params | |
| `{children}` | `children: Children` prop | |
| `React.memo(Comp)` | `Memo::new` or manual optimization | Fine-grained reactivity usually enough |
| `condition && <Comp/>` | `Show` or `.then(\|\| view!{...})` | |
| `list.map(item => <Comp key={item.id}/>)` | `<For each=.. key=.. let:item>` | |
| `<form onSubmit={fn}>` | `on:submit=fn` or `<ActionForm>` | |
| `<input onChange={fn}>` | `on:input=fn` | |
| `<input value={val}>` | `prop:value=val` or `bind:value` | |
| `<ErrorBoundary>` | `<ErrorBoundary fallback=\|\_ \| ...>` | |
| `<Suspense fallback={...}>` | `<Suspense fallback=\|\_ \| ...>` | |
| `useNavigate()` | `use_navigate()` | From `leptos_router` |
| `useParams()` | `use_params::<Params>()` | From `leptos_router` |
| `useLocation()` | `use_location()` | From `leptos_router` |
| `useSearchParams()` | `use_query_map()` | From `leptos_router` |
| `createContext()` | `provide_context()` + `use_context()` | |
| `forwardRef` | `node_ref` prop or `NodeRef` | |
| `React.lazy()` | `#[lazy]` or `LazyRoute` | |
| `startTransition` | `Transition` component | |
| `import()` (dynamic) | `Lazy` or `LazyRoute` | Code splitting |
| `useId()` | `use_id()` | Unique ID generation |
| `useSyncExternalStore` | Custom signal bridge | Wrap external state in signals |
| `useDeferredValue(val)` | `Memo::new` with throttle | |
| `useTransition()` | `Transition` component | |
| `className={...}` | `class=...` | |
| `htmlFor={...}` | `for=...` | |
| `tabIndex={n}` | `tabindex=n` | Lowercase in Leptos RSX |
| `dangerouslySetInnerHTML` | `inner_html=...` | |

---

## Key Differences

1. **No virtual DOM** - Leptos uses fine-grained reactivity. Only the exact DOM nodes that depend on changed signals update.
2. **Signals are Copy** - No stale closure problem. Read/write signals can be moved into closures freely.
3. **RSX uses string literals** - Static text uses `"double quotes"` not `{braces}`: `view! { <p>"Hello"</p> }` not `view! { <p>{"Hello"}</p> }`.
4. **Class binding** - Use `class:active=signal` syntax, not `className={clsx({active})}`.
5. **Event handlers** - Receive typed DOM events (`web_sys::Event`), not React synthetic events.
6. **No hook rules** - No "top level only" restriction. Signals/effects can be created inside branches, loops, etc.
7. **Read-write signal segregation** - `ReadSignal` vs `WriteSignal` prevents accidental writes during render.

---

## Translation Example 1: Counter

### React

```tsx
import { useState } from "react";

function Counter() {
  const [count, setCount] = useState(0);

  return (
    <div>
      <p>Count: {count}</p>
      <button onClick={() => setCount(c => c + 1)}>Increment</button>
      <button onClick={() => setCount(0)}>Reset</button>
    </div>
  );
}
```

### Leptos

```rust
use leptos::*;

#[component]
pub fn Counter() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div>
            <p>"Count: " {move || count.get()}</p>
            <button on:click=move |_| set_count.update(|c| *c += 1)>"Increment"</button>
            <button on:click=move |_| set_count.set(0)>"Reset"</button>
        </div>
    }
}
```

---

## Translation Example 2: TodoList

### React

```tsx
import { useState, useEffect } from "react";

type Filter = "all" | "active" | "completed";

interface Todo {
  id: number;
  text: string;
  done: boolean;
}

function TodoList() {
  const [todos, setTodos] = useState<Todo[]>(() => {
    const saved = localStorage.getItem("todos");
    return saved ? JSON.parse(saved) : [];
  });
  const [input, setInput] = useState("");
  const [filter, setFilter] = useState<Filter>("all");

  useEffect(() => {
    localStorage.setItem("todos", JSON.stringify(todos));
  }, [todos]);

  const addTodo = () => {
    if (!input.trim()) return;
    setTodos(prev => [...prev, { id: Date.now(), text: input.trim(), done: false }]);
    setInput("");
  };

  const toggle = (id: number) => {
    setTodos(prev => prev.map(t => t.id === id ? { ...t, done: !t.done } : t));
  };

  const remove = (id: number) => {
    setTodos(prev => prev.filter(t => t.id !== id));
  };

  const filtered = todos.filter(t => {
    if (filter === "active") return !t.done;
    if (filter === "completed") return t.done;
    return true;
  });

  return (
    <div>
      <h1>Todo List</h1>
      <form onSubmit={e => { e.preventDefault(); addTodo(); }}>
        <input value={input} onChange={e => setInput(e.target.value)} placeholder="Add todo" />
        <button type="submit">Add</button>
      </form>
      <div>
        {(["all", "active", "completed"] as Filter[]).map(f => (
          <button key={f} onClick={() => setFilter(f)} style={{ fontWeight: filter === f ? "bold" : "normal" }}>
            {f}
          </button>
        ))}
      </div>
      <ul>
        {filtered.map(todo => (
          <li key={todo.id}>
            <input type="checkbox" checked={todo.done} onChange={() => toggle(todo.id)} />
            <span style={{ textDecoration: todo.done ? "line-through" : "none" }}>{todo.text}</span>
            <button onClick={() => remove(todo.id)}>Delete</button>
          </li>
        ))}
      </ul>
    </div>
  );
}
```

### Leptos

```rust
use leptos::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Todo {
    pub id: u64,
    pub text: String,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Filter {
    All,
    Active,
    Completed,
}

#[component]
pub fn TodoList() -> impl IntoView {
    let (todos, set_todos) = signal::<Vec<Todo>>(load_todos());
    let (input, set_input) = signal(String::new());
    let (filter, set_filter) = signal(Filter::All);

    Effect::new(move |_| {
        if let Ok(json) = serde_json::to_string(&todos.get()) {
            if let Err(e) = leptos::window().local_storage().unwrap().unwrap()
                .set_item("todos", &json)
            {
                log::error!("Failed to save todos: {}", e);
            }
        }
    });

    let add_todo = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let text = input.get().trim().to_string();
        if text.is_empty() {
            return;
        }
        let id = js_sys::Date::now() as u64;
        set_todos.update(|t| t.push(Todo { id, text, done: false }));
        set_input.set(String::new());
    };

    let toggle = move |id: u64| {
        set_todos.update(|t| {
            if let Some(todo) = t.iter_mut().find(|t| t.id == id) {
                todo.done = !todo.done;
            }
        });
    };

    let remove = move |id: u64| {
        set_todos.update(|t| t.retain(|t| t.id != id));
    };

    let filtered = Memo::new(move |_| {
        let f = filter.get();
        match f {
            Filter::All => todos.get(),
            Filter::Active => todos.get().into_iter().filter(|t| !t.done).collect(),
            Filter::Completed => todos.get().into_iter().filter(|t| t.done).collect(),
        }
    });

    let filters = vec![
        (Filter::All, "all"),
        (Filter::Active, "active"),
        (Filter::Completed, "completed"),
    ];

    view! {
        <div class="todo-list">
            <h1>"Todo List"</h1>

            <form on:submit=add_todo>
                <input
                    type="text"
                    prop:value=input
                    on:input=move |ev| set_input.set(event_target_value(&ev))
                    placeholder="Add todo"
                />
                <button type="submit">"Add"</button>
            </form>

            <div class="filters">
                <For
                    each=move || filters.clone()
                    key=|f| f.1.to_string()
                    let:(f, label)
                >
                    <button
                        on:click=move |_| set_filter.set(f.clone())
                        style:font-weight=move || if filter.get() == f { "bold" } else { "normal" }
                    >
                        {label}
                    </button>
                </For>
            </div>

            <ul>
                <For
                    each=move || filtered.get()
                    key=|todo| todo.id
                    let:todo
                >
                    <li>
                        <input
                            type="checkbox"
                            prop:checked=todo.done
                            on:change=move |_| toggle(todo.id)
                        />
                        <span
                            style:text-decoration=move || if todo.done { "line-through" } else { "none" }
                        >
                            {todo.text.clone()}
                        </span>
                        <button on:click=move |_| remove(todo.id)>"Delete"</button>
                    </li>
                </For>
            </ul>
        </div>
    }
}

fn load_todos() -> Vec<Todo> {
    leptos::window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|storage| storage.get_item("todos").ok().flatten())
        .and_then(|json| serde_json::from_str(&json).ok())
        .unwrap_or_default()
}
```

---

## Translation Example 3: Data Fetching

### React (SWR-style)

```tsx
import useSWR from "swr";

function UserList() {
  const [page, setPage] = useState(1);
  const { data, error, isLoading } = useSWR(
    `/api/users?page=${page}`,
    (url) => fetch(url).then(r => r.json())
  );

  if (isLoading) return <p>Loading...</p>;
  if (error) return <p>Error: {error.message}</p>;

  return (
    <div>
      <ul>
        {data.users.map((user: any) => (
          <li key={user.id}>{user.name}</li>
        ))}
      </ul>
      <button onClick={() => setPage(p => p - 1)} disabled={page <= 1}>Prev</button>
      <span>Page {page}</span>
      <button onClick={() => setPage(p => p + 1)}>Next</button>
    </div>
  );
}
```

### Leptos (Resource pattern)

```rust
use leptos::*;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
pub struct User {
    pub id: u64,
    pub name: String,
}

#[derive(Clone, Debug, Deserialize)]
pub struct UsersResponse {
    pub users: Vec<User>,
    pub total_pages: u32,
}

async fn fetch_users(page: u32) -> Result<UsersResponse, String> {
    let resp = reqwest::get(format!("https://api.example.com/users?page={page}"))
        .await
        .map_err(|e| e.to_string())?;

    if !resp.status().is_success() {
        return Err(format!("HTTP {}", resp.status()));
    }

    resp.json::<UsersResponse>().await.map_err(|e| e.to_string())
}

#[component]
pub fn UserList() -> impl IntoView {
    let (page, set_page) = signal(1u32);

    let users = Resource::new(move || page.get(), |page| async move {
        fetch_users(page).await
    });

    view! {
        <Transition fallback=move || view! { <p>"Loading..."</p> }>
            {move || users.get().map(|result| {
                match result {
                    Ok(data) => view! {
                        <div>
                            <ul>
                                <For
                                    each=move || data.users.clone()
                                    key=|user| user.id
                                    let:user
                                >
                                    <li>{user.name}</li>
                                </For>
                            </ul>

                            <div class="pagination">
                                <button
                                    on:click=move |_| set_page.update(|p| *p = p.saturating_sub(1))
                                    disabled=move || page.get() <= 1
                                >
                                    "Prev"
                                </button>
                                <span>"Page " {move || page.get()}</span>
                                <button on:click=move |_| set_page.update(|p| *p += 1)>
                                    "Next"
                                </button>
                            </div>
                        </div>
                    }.into_any(),
                    Err(e) => view! { <p class="error">"Error: " {e}</p> }.into_any(),
                }
            })}
        </Transition>
    }
}
```

---

## Translation Example 4: Form with Validation

### React

```tsx
import { useState } from "react";

function LoginForm({ onSubmit }: { onSubmit: (data: { email: string; password: string }) => void }) {
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [submitting, setSubmitting] = useState(false);

  const validate = () => {
    const errs: Record<string, string> = {};
    if (!email.includes("@")) errs.email = "Invalid email";
    if (password.length < 8) errs.password = "Password must be at least 8 characters";
    return errs;
  };

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    const errs = validate();
    setErrors(errs);
    if (Object.keys(errs).length > 0) return;

    setSubmitting(true);
    try {
      await onSubmit({ email, password });
    } finally {
      setSubmitting(false);
    }
  };

  return (
    <form onSubmit={handleSubmit}>
      <div>
        <label>Email</label>
        <input value={email} onChange={e => setEmail(e.target.value)} />
        {errors.email && <span className="error">{errors.email}</span>}
      </div>
      <div>
        <label>Password</label>
        <input type="password" value={password} onChange={e => setPassword(e.target.value)} />
        {errors.password && <span className="error">{errors.password}</span>}
      </div>
      <button disabled={submitting}>{submitting ? "Logging in..." : "Login"}</button>
    </form>
  );
}
```

### Leptos (using ActionForm + server action)

```rust
use leptos::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoginRequest {
    pub email: String,
    pub password: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LoginResponse {
    pub success: bool,
    pub error: Option<String>,
}

async fn login_action(req: LoginRequest) -> LoginResponse {
    let client = reqwest::Client::new();
    match client
        .post("https://api.example.com/login")
        .json(&req)
        .send()
        .await
    {
        Ok(resp) if resp.status().is_success() => {
            resp.json::<LoginResponse>().await.unwrap_or(LoginResponse {
                success: false,
                error: Some("Invalid response".to_string()),
            })
        }
        Ok(resp) => LoginResponse {
            success: false,
            error: Some(format!("HTTP {}", resp.status())),
        },
        Err(e) => LoginResponse {
            success: false,
            error: Some(e.to_string()),
        },
    }
}

#[component]
pub fn LoginForm() -> impl IntoView {
    let login = create_server_action::<LoginRequest, LoginResponse, _>(login_action);

    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());

    let email_error = Memo::new(move |_| {
        let val = email.get();
        if val.is_empty() {
            return None;
        }
        if !val.contains('@') {
            Some("Invalid email".to_string())
        } else {
            None
        }
    });

    let password_error = Memo::new(move |_| {
        let val = password.get();
        if val.is_empty() {
            return None;
        }
        if val.len() < 8 {
            Some("Password must be at least 8 characters".to_string())
        } else {
            None
        }
    });

    let has_errors = Memo::new(move |_| {
        email_error.get().is_some() || password_error.get().is_some()
    });

    let server_error = move || {
        login.value().get().and_then(|val| {
            val.ok().and_then(|resp| {
                if resp.success { None } else { resp.error }
            })
        })
    };

    view! {
        <ActionForm action=login class="login-form">
            <div class="form-field">
                <label for="email">"Email"</label>
                <input
                    id="email"
                    type="email"
                    name="email"
                    prop:value=email
                    on:input=move |ev| set_email.set(event_target_value(&ev))
                    class:invalid=move || email_error.get().is_some()
                />
                {move || email_error.get().map(|e| view! { <span class="error">{e}</span> })}
            </div>

            <div class="form-field">
                <label for="password">"Password"</label>
                <input
                    id="password"
                    type="password"
                    name="password"
                    prop:value=password
                    on:input=move |ev| set_password.set(event_target_value(&ev))
                    class:invalid=move || password_error.get().is_some()
                />
                {move || password_error.get().map(|e| view! { <span class="error">{e}</span> })}
            </div>

            {move || server_error().map(|e| view! { <div class="error-banner">{e}</div> })}

            <button
                type="submit"
                disabled=move || has_errors.get() || login.pending().get()
            >
                {move || if login.pending().get() { "Logging in..." } else { "Login" }}
            </button>
        </ActionForm>
    }
}
```

### Leptos (simpler client-side only validation without ActionForm)

```rust
#[component]
pub fn SimpleLoginForm() -> impl IntoView {
    let (email, set_email) = signal(String::new());
    let (password, set_password) = signal(String::new());
    let (errors, set_errors) = signal(Vec::<String>::new());
    let (submitting, set_submitting) = signal(false);

    let on_submit = move |ev: leptos::ev::SubmitEvent| {
        ev.prevent_default();
        let mut errs = Vec::new();

        let em = email.get();
        let pw = password.get();

        if !em.contains('@') {
            errs.push("Invalid email".to_string());
        }
        if pw.len() < 8 {
            errs.push("Password must be at least 8 characters".to_string());
        }

        if !errs.is_empty() {
            set_errors.set(errs);
            return;
        }

        set_errors.set(Vec::new());
        set_submitting.set(true);

        spawn_local(async move {
            let result = login_action(LoginRequest { email: em, password: pw }).await;
            match result {
                LoginResponse { success: true, .. } => {
                    log::info!("Login successful");
                    leptos::window().location().set_href("/dashboard").ok();
                }
                LoginResponse { error: Some(e), .. } => {
                    set_errors.set(vec![e]);
                }
                _ => {
                    set_errors.set(vec!["Unknown error".to_string()]);
                }
            }
            set_submitting.set(false);
        });
    };

    view! {
        <form on:submit=on_submit class="login-form">
            <div>
                <label for="email">"Email"</label>
                <input
                    id="email"
                    type="email"
                    prop:value=email
                    on:input=move |ev| set_email.set(event_target_value(&ev))
                />
            </div>
            <div>
                <label for="password">"Password"</label>
                <input
                    id="password"
                    type="password"
                    prop:value=password
                    on:input=move |ev| set_password.set(event_target_value(&ev))
                />
            </div>

            {move || errors.get().iter().map(|e| view! {
                <span class="error">{e.clone()}</span>
            }).collect::<Vec<_>>()}

            <button type="submit" disabled=move || submitting.get()>
                {move || if submitting.get() { "Logging in..." } else { "Login" }}
            </button>
        </form>
    }
}
```

---

## Common Pitfalls

### 1. Forgetting `.get()` on signals
```rust
// WRONG - will not reactively track
let val = count;

// CORRECT
let val = count.get();
// or in a reactive context:
view! { <p>{move || count.get()}</p> }
```

### 2. Using `class` instead of `className`
Leptos RSX uses standard HTML attribute names (lowercase), not React's camelCase:
```rust
// Leptos
view! { <div class="foo" tabindex=0> ... </div> }

// React
<div className="foo" tabIndex={0}> ... </div>
```

### 3. Event handler type mismatch
```rust
// WRONG
on:click=|ev: web_sys::MouseEvent| { ... }

// CORRECT (use leptos event types in RSX)
on:click=|ev: leptos::ev::MouseEvent| { ... }
// or let inference work:
on:click=|ev| { let _ = ev; ... }
```

### 4. `For` requires stable keys
```rust
// WRONG - index-based keys cause issues
<For each=move || list.get().into_iter().enumerate() key=|(i, _)| i let:item>

// CORRECT - use unique stable identifier
<For each=move || list.get() key=|item| item.id let:item>
```

### 5. String literals vs expressions in RSX
```rust
// Static text: use string literal
view! { <p>"Hello world"</p> }

// Dynamic value: use braces
view! { <p>{move || name.get()}</p> }

// Mixing: both work
view! { <p>"Hello, " {move || name.get()} "!"</p> }
```

### 6. `Show` vs conditional rendering
```rust
// Prefer Show for visibility toggling
view! {
    <Show when=move || is_visible.get() fallback=|| view! { <p>"Hidden"</p> }>
        <p>"Visible content"</p>
    </Show>
}

// Use .then() for optional rendering
view! {
    {some_value.get().map(|v| view! { <span>{v}</span> })}
}

// Use .then() with a closure for one-time setup
view! {
    {data.get().and_then(|d| d.optional_field).map(|field| {
        view! { <div>{field}</div> }
    })}
}
```
