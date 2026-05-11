# Builder Pattern for Leptos Components

Every component in this skill MUST use the builder pattern. This document defines the exact conventions.

---

## Core Rules

1. Every component has a **Props struct** (`Clone`) + **Builder struct** (`Default`) + `build()` method + component function
2. All HTML attributes must be settable via builder (`class`, `style`, `id`, `data-*`, `aria-*`, etc.)
3. Reactive props accept `impl Fn() -> T` or `RwSignal<T>` for dynamic binding
4. Complex data props use a **DTO trait pattern** (see below)
5. Events use `leptos::Callback` or raw closures

---

## Props Struct Pattern

```rust
#[derive(Clone, Debug)]
pub struct CardProps {
    pub title: String,
    pub subtitle: Option<String>,
    pub image_url: Option<String>,
    pub on_click: Option<Callback<MouseEvent>>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub id: Option<String>,
    pub disabled: bool,
}
```

## Builder Struct Pattern

```rust
#[derive(Default)]
pub struct CardPropsBuilder {
    title: Option<String>,
    subtitle: Option<String>,
    image_url: Option<String>,
    on_click: Option<Callback<MouseEvent>>,
    class: Option<String>,
    style: Option<String>,
    id: Option<String>,
    disabled: bool,
}
```

## Builder Methods

Each builder method takes `impl Into<X>` and returns `Self`:

```rust
impl CardPropsBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn image_url(mut self, image_url: impl Into<String>) -> Self {
        self.image_url = Some(image_url.into());
        self
    }

    pub fn on_click(mut self, on_click: Callback<MouseEvent>) -> Self {
        self.on_click = Some(on_click);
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

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self) -> CardProps {
        CardProps {
            title: self.title.expect("title is required"),
            subtitle: self.subtitle,
            image_url: self.image_url,
            on_click: self.on_click,
            class: self.class,
            style: self.style,
            id: self.id,
            disabled: self.disabled,
        }
    }
}

impl CardProps {
    pub fn builder() -> CardPropsBuilder {
        CardPropsBuilder::default()
    }
}
```

## Component Function

```rust
pub fn Card(props: CardProps) -> impl IntoView {
    div()
        .attr("class", props.class.as_deref())
        .attr("style", props.style.as_deref())
        .attr("id", props.id.as_deref())
        .attr("disabled", props.disabled.then_some("true"))
        .on(ev::click, move |ev| {
            if let Some(cb) = &props.on_click {
                cb.call(ev);
            }
        })
        .child(/* ... */)
}
```

---

## Reactive Builder Pattern

For props bound to external signals:

```rust
pub struct ReactiveCardProps {
    pub title: Box<dyn Fn() -> String>,
    pub count: Box<dyn Fn() -> i32>,
    pub on_click: Option<Box<dyn Fn(MouseEvent)>>,
    pub class: Option<Box<dyn Fn() -> String>>,
}

#[derive(Default)]
pub struct ReactiveCardPropsBuilder {
    title: Option<Box<dyn Fn() -> String>>,
    count: Option<Box<dyn Fn() -> i32>>,
    on_click: Option<Box<dyn Fn(MouseEvent)>>,
    class: Option<Box<dyn Fn() -> String>>,
}

impl ReactiveCardPropsBuilder {
    pub fn title(mut self, title: impl Fn() -> String + 'static) -> Self {
        self.title = Some(Box::new(title));
        self
    }

    pub fn count(mut self, count: impl Fn() -> i32 + 'static) -> Self {
        self.count = Some(Box::new(count));
        self
    }

    pub fn on_click(mut self, on_click: impl Fn(MouseEvent) + 'static) -> Self {
        self.on_click = Some(Box::new(on_click));
        self
    }

    pub fn class(mut self, class: impl Fn() -> String + 'static) -> Self {
        self.class = Some(Box::new(class));
        self
    }

    pub fn build(self) -> ReactiveCardProps {
        ReactiveCardProps {
            title: self.title.expect("title is required"),
            count: self.count.expect("count is required"),
            on_click: self.on_click,
            class: self.class,
        }
    }
}

impl ReactiveCardProps {
    pub fn builder() -> ReactiveCardPropsBuilder {
        ReactiveCardPropsBuilder::default()
    }
}
```

### Using with signals

```rust
let (title, set_title) = signal("My Card".to_string());
let (count, set_count) = signal(0);

let props = ReactiveCardProps::builder()
    .title(move || title.get())
    .count(move || count.get())
    .class(move || {
        if count.get() > 5 { "card highlighted".to_string() }
        else { "card".to_string() }
    })
    .build();
```

---

## DTO Trait Pattern (for API data)

```rust
#[derive(Clone, Debug)]
pub struct CardData {
    pub title: String,
    pub description: String,
    pub image_url: String,
    pub tags: Vec<String>,
}

pub trait IntoCardData {
    fn into_card_data(&self) -> CardData;
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiCardResponse {
    pub name: String,
    pub body: String,
    pub image: Option<String>,
    pub labels: Vec<ApiLabel>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiLabel {
    pub name: String,
}

impl IntoCardData for ApiCardResponse {
    fn into_card_data(&self) -> CardData {
        CardData {
            title: self.name.clone(),
            description: self.body.clone(),
            image_url: self.image.clone().unwrap_or_else(|| {
                "https://placehold.co/300x200/e2e8f0/475569?text=No+Image".into()
            }),
            tags: self.labels.iter().map(|l| l.name.clone()).collect(),
        }
    }
}
```

### Another DTO source (e.g., local mock data)

```rust
#[derive(Clone, Debug)]
pub struct MockCard {
    pub headline: String,
    pub summary: String,
    pub picture: Option<String>,
    pub categories: Vec<&'static str>,
}

impl IntoCardData for MockCard {
    fn into_card_data(&self) -> CardData {
        CardData {
            title: self.headline.clone(),
            description: self.summary.clone(),
            image_url: self.picture
                .map(|s| s.to_string())
                .unwrap_or_else(|| "https://placehold.co/300x200/e2e8f0/475569?text=No+Image".into()),
            tags: self.categories.iter().map(|s| s.to_string()).collect(),
        }
    }
}
```

---

## Complete Example: Full Card Component

```rust
use leptos::*;
use leptos::html::MouseEvent;
use serde::Deserialize;

// ── Data types ──────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct CardData {
    pub title: String,
    pub description: String,
    pub image_url: String,
    pub tags: Vec<String>,
}

pub trait IntoCardData {
    fn into_card_data(&self) -> CardData;
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiCardResponse {
    pub name: String,
    pub body: String,
    pub image: Option<String>,
    pub labels: Vec<ApiLabel>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ApiLabel {
    pub name: String,
}

impl IntoCardData for ApiCardResponse {
    fn into_card_data(&self) -> CardData {
        CardData {
            title: self.name.clone(),
            description: self.body.clone(),
            image_url: self.image.clone().unwrap_or_else(|| {
                "https://placehold.co/300x200/e2e8f0/475569?text=No+Image".into()
            }),
            tags: self.labels.iter().map(|l| l.name.clone()).collect(),
        }
    }
}

// ── Props ───────────────────────────────────────────────────

#[derive(Clone, Debug)]
pub struct CardProps {
    pub title: String,
    pub description: String,
    pub image_url: String,
    pub tags: Vec<String>,
    pub on_click: Option<Callback<MouseEvent>>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub id: Option<String>,
    pub disabled: bool,
}

// ── Builder ─────────────────────────────────────────────────

#[derive(Default)]
pub struct CardPropsBuilder {
    title: Option<String>,
    description: Option<String>,
    image_url: Option<String>,
    tags: Vec<String>,
    on_click: Option<Callback<MouseEvent>>,
    class: Option<String>,
    style: Option<String>,
    id: Option<String>,
    disabled: bool,
}

impl CardPropsBuilder {
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn image_url(mut self, image_url: impl Into<String>) -> Self {
        self.image_url = Some(image_url.into());
        self
    }

    pub fn tags(mut self, tags: Vec<String>) -> Self {
        self.tags = tags;
        self
    }

    pub fn on_click(mut self, on_click: Callback<MouseEvent>) -> Self {
        self.on_click = Some(on_click);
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

    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn build(self) -> CardProps {
        CardProps {
            title: self.title.expect("CardProps: title is required"),
            description: self.description.unwrap_or_default(),
            image_url: self.image_url.unwrap_or_else(|| {
                "https://placehold.co/300x200/e2e8f0/475569?text=No+Image".into()
            }),
            tags: self.tags,
            on_click: self.on_click,
            class: self.class,
            style: self.style,
            id: self.id,
            disabled: self.disabled,
        }
    }
}

impl CardProps {
    pub fn builder() -> CardPropsBuilder {
        CardPropsBuilder::default()
    }

    pub fn from_data(data: impl IntoCardData) -> Self {
        let d = data.into_card_data();
        Self {
            title: d.title,
            description: d.description,
            image_url: d.image_url,
            tags: d.tags,
            on_click: None,
            class: None,
            style: None,
            id: None,
            disabled: false,
        }
    }
}

// ── Component ───────────────────────────────────────────────

pub fn Card(props: CardProps) -> impl IntoView {
    let has_image = !props.image_url.is_empty();

    let on_click_handler = move |ev: MouseEvent| {
        if props.disabled {
            return;
        }
        if let Some(cb) = &props.on_click {
            cb.call(ev);
        }
    };

    view! {
        <div
            class=props.class.unwrap_or_else(|| "card".to_string())
            style=props.style
            id=props.id
            on:click=on_click_handler
            aria-disabled=props.disabled
            role="article"
        >
            {has_image.then(|| {
                view! {
                    <img
                        src=props.image_url.clone()
                        alt=props.title.clone()
                        class="card-image"
                        loading="lazy"
                    />
                }
            })}

            <div class="card-content">
                <h3 class="card-title">{props.title}</h3>
                <p class="card-description">{props.description}</p>
            </div>

            {(!props.tags.is_empty()).then(|| {
                view! {
                    <div class="card-tags">
                        <For
                            each=move || props.tags.clone()
                            key=|tag| tag.clone()
                            let:tag
                        >
                            <span class="card-tag">{tag}</span>
                        </For>
                    </div>
                }
            })}
        </div>
    }
}
```

---

## Using with `view!` macro

```rust
#[component]
pub fn App() -> impl IntoView {
    let (count, set_count) = signal(0);

    view! {
        <div class="app">
            <h1>"My App"</h1>

            {Card(CardProps::builder()
                .title("Welcome".to_string())
                .description("This is a builder-pattern card.".to_string())
                .image_url("https://picsum.photos/300/200".to_string())
                .tags(vec!["rust".to_string(), "leptos".to_string()])
                .class("featured-card".to_string())
                .style("max-width: 400px;".to_string())
                .id("hero-card".to_string())
                .on_click(Callback::new(move |_| {
                    set_count.update(|n| *n += 1);
                }))
                .build())}

            <p>"Clicked: " {move || count.get()} " times"</p>
        </div>
    }
}
```

---

## Using with `For` + dynamic data from API

```rust
#[component]
pub fn CardList() -> impl IntoView {
    let cards = Resource::new(|| (), |_| async move {
        fetch_cards().await
    });

    view! {
        <div class="card-list">
            <Transition fallback=move || view! { <p>"Loading cards..."</p> }>
                {move || cards.get().map(|result| {
                    match result {
                        Ok(api_cards) => view! {
                            <For
                                each=move || api_cards.clone()
                                key=|card| card.name.clone()
                                let:api_card
                            >
                                {Card(CardProps::from_data(api_card.clone()))}
                            </For>
                        }.into_any(),
                        Err(e) => view! {
                            <p class="error">"Error loading cards: " {e.to_string()}</p>
                        }.into_any(),
                    }
                })}
            </Transition>
        </div>
    }
}

async fn fetch_cards() -> Result<Vec<ApiCardResponse>, reqwest::Error> {
    let client = reqwest::Client::new();
    let resp = client
        .get("https://api.example.com/cards")
        .send()
        .await?
        .json::<Vec<ApiCardResponse>>()
        .await?;
    Ok(resp)
}
```

---

## HTML Attribute Conventions

Every component builder **must** include these standard attributes:

| Attribute | Type | Default | Notes |
|-----------|------|---------|-------|
| `class` | `Option<String>` | `None` | CSS class(es) |
| `style` | `Option<String>` | `None` | Inline styles |
| `id` | `Option<String>` | `None` | DOM id |
| `disabled` | `bool` | `false` | ARIA disabled state |
| `data_*` | via method | — | `data_test_id("my-test")` |
| `aria_*` | via method | — | `aria_label("description")` |

### Data attribute builder helpers

```rust
impl CardPropsBuilder {
    pub fn data_test_id(mut self, id: impl Into<String>) -> Self {
        self.data_test_id = Some(id.into());
        self
    }

    pub fn aria_label(mut self, label: impl Into<String>) -> Self {
        self.aria_label = Some(label.into());
        self
    }

    pub fn aria_describedby(mut self, id: impl Into<String>) -> Self {
        self.aria_describedby = Some(id.into());
        self
    }
}
```

Then in the Props struct:

```rust
pub struct CardProps {
    // ... standard props ...
    pub data_test_id: Option<String>,
    pub aria_label: Option<String>,
    pub aria_describedby: Option<String>,
}
```

And in the view:

```rust
view! {
    <div
        data-testid=props.data_test_id
        aria-label=props.aria_label
        aria-describedby=props.aria_describedby
    >
        // ...
    </div>
}
```

---

## Builder with Reactive Title (Signal-bound)

Combining static builder props with a reactive title:

```rust
#[derive(Clone)]
pub struct HybridCardProps {
    pub title: Box<dyn Fn() -> String>,
    pub description: String,
    pub image_url: String,
    pub class: Option<String>,
}

#[derive(Default)]
pub struct HybridCardPropsBuilder {
    title: Option<Box<dyn Fn() -> String>>,
    description: Option<String>,
    image_url: Option<String>,
    class: Option<String>,
}

impl HybridCardPropsBuilder {
    pub fn title(mut self, title: impl Fn() -> String + 'static) -> Self {
        self.title = Some(Box::new(title));
        self
    }

    pub fn description(mut self, description: impl Into<String>) -> Self {
        self.description = Some(description.into());
        self
    }

    pub fn image_url(mut self, image_url: impl Into<String>) -> Self {
        self.image_url = Some(image_url.into());
        self
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = Some(class.into());
        self
    }

    pub fn build(self) -> HybridCardProps {
        HybridCardProps {
            title: self.title.expect("title is required"),
            description: self.description.unwrap_or_default(),
            image_url: self.image_url.unwrap_or_else(|| {
                "https://placehold.co/300x200/e2e8f0/475569?text=No+Image".into()
            }),
            class: self.class,
        }
    }
}

impl HybridCardProps {
    pub fn builder() -> HybridCardPropsBuilder {
        HybridCardPropsBuilder::default()
    }
}

pub fn HybridCard(props: HybridCardProps) -> impl IntoView {
    view! {
        <div class=props.class.unwrap_or_else(|| "card".to_string())>
            <h3>{move || props.title()}</h3>
            <p>{props.description}</p>
        </div>
    }
}
```

Usage:

```rust
let (name, set_name) = signal("Initial Title".to_string());

view! {
    {HybridCard(HybridCardProps::builder()
        .title(move || name.get())
        .description("A reactive card.".to_string())
        .class("hybrid-card".to_string())
        .build())}

    <button on:click=move |_| set_name.set("Updated Title".to_string())>
        "Change Title"
    </button>
}
```
