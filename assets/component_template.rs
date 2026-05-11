use leptos::*;
use leptos::ev;

// ---------------------------------------------------------------------------
// Props
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct MyComponentProps {
    pub id: Option<String>,
    pub class: Option<String>,
    pub style: Option<String>,
    pub disabled: bool,
    pub children: Option<Children>,
    pub title: String,
    pub subtitle: Option<String>,
    pub on_click: Option<Callback<MouseEvent>>,
}

// ---------------------------------------------------------------------------
// Builder
// ---------------------------------------------------------------------------

#[derive(Default)]
pub struct MyComponentPropsBuilder {
    id: Option<String>,
    class: Option<String>,
    style: Option<String>,
    disabled: Option<bool>,
    children: Option<Children>,
    title: Option<String>,
    subtitle: Option<String>,
    on_click: Option<Callback<MouseEvent>>,
}

impl MyComponentPropsBuilder {
    pub fn id(mut self, id: impl Into<String>) -> Self {
        self.id = Some(id.into());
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

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = Some(disabled);
        self
    }

    pub fn children(mut self, children: Children) -> Self {
        self.children = Some(children);
        self
    }

    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    pub fn subtitle(mut self, subtitle: impl Into<String>) -> Self {
        self.subtitle = Some(subtitle.into());
        self
    }

    pub fn on_click(mut self, on_click: Callback<MouseEvent>) -> Self {
        self.on_click = Some(on_click);
        self
    }

    pub fn build(self) -> MyComponentProps {
        MyComponentProps {
            id: self.id,
            class: self.class,
            style: self.style,
            disabled: self.disabled.unwrap_or(false),
            children: self.children,
            title: self.title.unwrap_or_default(),
            subtitle: self.subtitle,
            on_click: self.on_click,
        }
    }
}

impl MyComponentProps {
    pub fn builder() -> MyComponentPropsBuilder {
        MyComponentPropsBuilder::default()
    }
}

// ---------------------------------------------------------------------------
// Component  (element-builder syntax)
// ---------------------------------------------------------------------------

pub fn my_component(props: MyComponentProps) -> impl IntoView {
    let MyComponentProps {
        id,
        class,
        style,
        disabled,
        children,
        title,
        subtitle,
        on_click,
    } = props;

    let mut el = div();

    if let Some(ref id) = id {
        el = el.attr("id", id);
    }
    if let Some(ref class) = class {
        el = el.class(class);
    }
    if let Some(ref style) = style {
        el = el.style(style);
    }
    if disabled {
        el = el.attr("data-disabled", "true");
    }

    el = el
        .attr("data-title", &title)
        .class("my-component")
        .child(
            h1()
                .class("my-component__title")
                .child(title),
        );

    if let Some(subtitle) = subtitle {
        el = el.child(
            p()
                .class("my-component__subtitle")
                .child(subtitle),
        );
    }

    if let Some(children) = children {
        el = el.child(
            div()
                .class("my-component__children")
                .child(children()),
        );
    }

    if let Some(on_click) = on_click {
        el = el.child(
            button()
                .class("my-component__btn")
                .attr("type", "button")
                .on(ev::click, move |e: MouseEvent| {
                    on_click.call(e);
                })
                .child("Click me"),
        );
    } else if disabled {
        el = el.child(
            button()
                .class("my-component__btn")
                .class("my-component__btn--disabled")
                .attr("type", "button")
                .attr("disabled", true)
                .child("Click me"),
        );
    } else {
        el = el.child(
            button()
                .class("my-component__btn")
                .attr("type", "button")
                .child("Click me"),
        );
    }

    el
}

// ---------------------------------------------------------------------------
// Usage examples
// ---------------------------------------------------------------------------

mod example_usage {
    use super::*;

    /// 1. Direct function call (element-builder style)
    pub fn example_direct() -> impl IntoView {
        my_component(
            MyComponentProps::builder()
                .id("my-widget")
                .class("card p-4")
                .title("Hello, Leptos 0.8".to_string())
                .subtitle("A builder-pattern component".to_string())
                .build(),
        )
    }

    /// 2. Inside a `view!` macro (works when the component accepts a props struct)
    pub fn example_in_view() -> impl IntoView {
        let title = "From view!".to_string();
        let handle_click = Callback::new(|_e: MouseEvent| {
            logging::log!("clicked inside view!");
        });

        view! {
            <div class="wrapper">
                {my_component(
                    MyComponentProps::builder()
                        .title(title)
                        .subtitle("Rendered via view!".to_string())
                        .on_click(handle_click)
                        .build(),
                )}
            </div>
        }
    }

    /// 3. In a `For` loop with dynamic data
    pub fn example_for_loop() -> impl IntoView {
        let items = vec![
            ("First".to_string(), Some("Alpha item".to_string())),
            ("Second".to_string(), None),
            ("Third".to_string(), Some("Gamma item".to_string())),
        ];

        view! {
            <div class="list">
                <For
                    each=move || items.clone()
                    key=|(title, _)| title.clone()
                    let:(title, subtitle)
                >
                    {my_component(
                        MyComponentProps::builder()
                            .title(title.clone())
                            .subtitle(subtitle.clone().unwrap_or_default())
                            .build(),
                    )}
                </For>
            </div>
        }
    }

    /// 4. With reactive props (signal-driven)
    pub fn example_reactive() -> impl IntoView {
        let (title, set_title) = create_signal("Reactive title".to_string());
        let (count, set_count) = create_signal(0u32);

        let handle_click = Callback::new(move |_e: MouseEvent| {
            let new_count = count.get_untracked() + 1;
            set_count.set(new_count);
            set_title.set(format!("Clicked {} times", new_count));
        });

        view! {
            <div>
                {move || my_component(
                    MyComponentProps::builder()
                        .title(title.get())
                        .subtitle(format!("Count: {}", count.get()))
                        .on_click(handle_click.clone())
                        .build(),
                )}
            </div>
        }
    }
}
