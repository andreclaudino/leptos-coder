# Leptos Async Patterns Reference (v0.8.x)

## Resource (Loading Data)

`Resource` is the primary way to load async data. It re-fetches when its source signal changes.

```rust
use leptos::*;

let (page, set_page) = signal(1);

let data = Resource::new(
    move || page.get(),
    |page| fetch_items(page),
);

view! {
    <div>
        <button on:click=move |_| set_page.update(|p| *p += 1)>"Next"</button>
        // Returns Option<T>: None while loading, Some(T) when ready
        {move || data.get().map(|d| view! {
            <ul>
                {d.into_iter().map(|item| view! {
                    <li>{item.title}</li>
                }).collect_view()}
            </ul>
        })}
    </div>
}
```

### Resource with multiple source signals

```rust
let (category, set_category) = signal(String::new());
let (search, set_search) = signal(String::new());

let results = Resource::new(
    move || (category.get(), search.get()),
    |(category, search)| fetch_results(category, search),
);
```

### Resource::new_blocking

For synchronous data that should still behave like a Resource:

```rust
let count = Resource::new_blocking(|| (), |_| {
    42
});
```

### Resource::new_with_options

```rust
let data = Resource::new_with_options(
    move || page.get(),
    |page| fetch_items(page),
    ResourceOptions {
        debounce: Some(std::time::Duration::from_millis(300)),
        ..Default::default()
    },
);
```

## LocalResource (for !Send types)

Use when the fetcher captures types that are not `Send` (e.g., browser APIs, closures).

```rust
use leptos::LocalResource;

let data = LocalResource::new(move || async move {
    // Can access non-Send types like closures, window(), etc.
    let window = web_sys::window().unwrap();
    let storage = window.local_storage().unwrap().unwrap();
    storage.get_item("key").ok().flatten()
});
```

## OnceResource (Load Once)

Fetches data once and never re-fetches, regardless of source changes.

```rust
use leptos::OnceResource;

let config = OnceResource::new(load_config());
```

## Action (Mutations)

`Action` handles form submissions, API calls, and other mutations with built-in state tracking.

```rust
use leptos::*;

#[derive(Clone, Debug)]
struct TodoInput {
    title: String,
}

let submit = Action::new(|input: &TodoInput| {
    let input = input.clone();
    async move {
        create_todo(&input.title).await
    }
});

submit.dispatch(TodoInput {
    title: "Buy groceries".into(),
});
```

### Action State Access

```rust
let pending = submit.pending();    // ReadSignal<bool> - true while in-flight
let value = submit.value();        // RwSignal<Option<Result<Output, Error>>>
let input = submit.input();        // RwSignal<Option<Input>>

view! {
    <button
        on:click=move |_| submit.dispatch(TodoInput { title: "New".into() })
        disabled=move || pending.get()
    >
        {move || if pending.get() { "Saving..." } else { "Submit" }}
    </button>

    {move || value.get().map(|result| match result {
        Ok(_) => view! { <p class="text-green-500">"Saved!"</p> },
        Err(e) => view! { <p class="text-red-500">{e.to_string()}</p> },
    })}
}
```

### Action with version (for cache invalidation)

```rust
let action = Action::new_with_options(
    |input: &TodoInput| { ... },
    ActionOptions {
        // Bump resource version on successful action
        ..Default::default()
    },
);
```

## Suspense

`<Suspense>` shows a fallback while async resources are loading. The children render once all `Resource` reads resolve.

```rust
view! {
    <Suspense fallback=|| view! {
        <div class="animate-pulse">
            <div class="h-4 bg-gray-200 rounded w-3/4"></div>
            <div class="h-4 bg-gray-200 rounded w-1/2 mt-2"></div>
        </div>
    }>
        {move || data.get().map(|d| view! {
            <DataView data=d/>
        })}
    </Suspense>
}
```

### Nested Suspense

Each `<Suspense>` boundary resolves independently:

```rust
view! {
    <Suspense fallback=|| view! { <p>"Loading layout..."</p> }>
        <Layout/>
        <Suspense fallback=|| view! { <p>"Loading content..."</p> }>
            {move || data.get().map(|d| view! { <Content data=d/> })}
        </Suspense>
        <Suspense fallback=|| view! { <p>"Loading sidebar..."</p> }>
            {move || sidebar.get().map(|s| view! { <Sidebar data=s/> })}
        </Suspense>
    </Suspense>
}
```

### Suspense with async children

```rust
view! {
    <Suspense fallback=move || view! { <p>"Loading..."</p> }>
        {
            let data = data.clone();
            move || async move {
                data.await
            }
        }
    </Suspense>
}
```

## Transition

`<Transition>` is like `<Suspense>` but keeps showing the previous content while loading new data (no flash of fallback).

```rust
let (pending, set_pending) = signal(false);

view! {
    <Transition fallback=move || view! { <p>"Updating..."</p> } set_pending>
        {move || data.get().map(|d| view! {
            <DataView data=d/>
        })}
    </Transition>
    <p class:visible=move || pending.get()>"Loading indicator"</p>
}
```

## Server Functions

Server functions run on the server in SSR mode and in the browser during CSR. They handle serialization automatically.

### Basic Server Function

```rust
use leptos::server_fn::codec::GetUrl;

#[server(GetTodos, "/api")]
pub async fn get_todos() -> Result<Vec<Todo>, ServerFnError> {
    db::get_all_todos().await.map_err(|e| ServerFnError::from(e))
}
```

### Server Function with Input

```rust
#[server(AddTodo, "/api")]
pub async fn add_todo(title: String) -> Result<Todo, ServerFnError> {
    let todo = db::create_todo(&title).await?;
    Ok(todo)
}

#[server(DeleteTodo, "/api")]
pub async fn delete_todo(id: i32) -> Result<(), ServerFnError> {
    db::delete_todo(id).await?;
    Ok(())
}
```

### Server Function with Custom Encoding

```rust
#[server(GetData, "/api", encoding = "Json")]
pub async fn get_data(filter: String) -> Result<Vec<Item>, ServerFnError> {
    fetch_from_db(&filter).await
}
```

### Server Function with Context Extraction

```rust
#[server(GetUser, "/api")]
pub async fn get_user() -> Result<User, ServerFnError> {
    let auth = extract::<AuthState>().await?;
    let user = db::find_user(auth.user_id).await?;
    Ok(user)
}
```

## ServerAction

A specialized `Action` that wraps a server function:

```rust
#[server(CreatePost, "/api")]
pub async fn create_post(title: String, body: String) -> Result<Post, ServerFnError> {
    db::create_post(&title, &body).await
}

#[component]
fn PostForm() -> impl IntoView {
    let action = ServerAction::<CreatePost>::new();

    view! {
        <ActionForm action=action>
            <input type="text" name="title" required/>
            <textarea name="body" required></textarea>
            <button type="submit" disabled=move || action.pending().get()>
                {move || if action.pending().get() { "Creating..." } else { "Create Post" }}
            </button>
        </ActionForm>
    }
}
```

## Error Handling Patterns

### With Resource

```rust
#[derive(Clone, Debug)]
enum DataState<T> {
    Loading,
    Loaded(T),
    Error(String),
}

let data = Resource::new(
    move || page.get(),
    |page| async move {
        match fetch_items(page).await {
            Ok(items) => DataState::Loaded(items),
            Err(e) => DataState::Error(e.to_string()),
        }
    },
);

view! {
    {move || match data.get() {
        None => view! { <p>"Loading..."</p> }.into_any(),
        Some(DataState::Loading) => view! { <p>"Loading..."</p> }.into_any(),
        Some(DataState::Loaded(items)) => view! { <ItemList items/> }.into_any(),
        Some(DataState::Error(e)) => view! { <p class="text-red-500">{e}</p> }.into_any(),
    }}
}
```

### With Action

```rust
let submit = Action::new(|input: &String| {
    let input = input.clone();
    async move { create_item(&input).await }
});

view! {
    {move || submit.value().get().map(|result| match result {
        Ok(_) => view! { <p class="text-green-600">"Success!"</p> },
        Err(e) => view! { <p class="text-red-600">"Error: "{e.to_string()}</p> },
    })}
}
```

## Complete Example

```rust
use leptos::*;
use leptos::server_fn::codec::GetUrl;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Todo {
    id: i32,
    title: String,
    completed: bool,
}

#[server(ListTodos, "/api")]
pub async fn list_todos() -> Result<Vec<Todo>, ServerFnError> {
    // In real app: query database
    Ok(vec![
        Todo { id: 1, title: "Learn Leptos".into(), completed: true },
        Todo { id: 2, title: "Build an app".into(), completed: false },
    ])
}

#[server(CreateTodo, "/api")]
pub async fn create_todo(title: String) -> Result<Todo, ServerFnError> {
    Ok(Todo {
        id: 3,
        title,
        completed: false,
    })
}

#[component]
fn TodoApp() -> impl IntoView {
    let (new_title, set_new_title) = signal(String::new());

    let todos = Resource::new(|| (), |_| list_todos());

    let add_todo = Action::new(|title: &String| {
        let title = title.clone();
        async move { create_todo(title).await }
    });

    let submit = move |ev: ev::SubmitEvent| {
        ev.prevent_default();
        let title = new_title.get();
        if !title.is_empty() {
            add_todo.dispatch(title);
            set_new_title.set(String::new());
        }
    };

    let todo_list = move || {
        todos.get().map(|result| match result {
            Ok(todos) => view! {
                <ul class="space-y-2">
                    {todos.into_iter().map(|todo| view! {
                        <li class="flex items-center gap-2">
                            <input type="checkbox" checked=todo.completed/>
                            <span class:line-through=todo.completed>{todo.title}</span>
                        </li>
                    }).collect_view()}
                </ul>
            }.into_any(),
            Err(e) => view! {
                <p class="text-red-500">"Failed to load: " {e.to_string()}</p>
            }.into_any(),
        })
    };

    view! {
        <div class="max-w-md mx-auto p-4">
            <h1 class="text-2xl font-bold mb-4">"Todo App"</h1>

            <Suspense fallback=move || view! { <p>"Loading todos..."</p> }>
                {todo_list}
            </Suspense>

            <form on:submit=submit class="flex gap-2 mt-4">
                <input
                    type="text"
                    prop:value=move || new_title.get()
                    on:input=move |ev| set_new_title.set(event_target_value(&ev))
                    placeholder="New todo..."
                    class="flex-1 border rounded px-2"
                />
                <button
                    type="submit"
                    disabled=move || new_title.get().is_empty() || add_todo.pending().get()
                    class="bg-blue-500 text-white px-4 rounded disabled:opacity-50"
                >
                    {move || if add_todo.pending().get() { "Adding..." } else { "Add" }}
                </button>
            </form>

            {move || add_todo.value().get().map(|result| match result {
                Ok(_) => view! { <p class="text-green-500 mt-2">"Todo added!"</p> },
                Err(e) => view! { <p class="text-red-500 mt-2">"Error: " {e.to_string()}</p> },
            })}
        </div>
    }
}
```
