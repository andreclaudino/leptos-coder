use leptos::*;
use serde::Deserialize;

// ---------------------------------------------------------------------------
// Domain DTO
// ---------------------------------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
pub struct CardData {
    pub title: String,
    pub description: String,
    pub image_url: String,
    pub tags: Vec<String>,
    pub link: String,
}

// ---------------------------------------------------------------------------
// Conversion trait
// ---------------------------------------------------------------------------

pub trait IntoCardData {
    fn into_card_data(&self) -> CardData;
}

// ---------------------------------------------------------------------------
// API response struct (what the server returns)
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize)]
pub struct ApiCardResponse {
    pub title: String,
    pub description: Option<String>,
    pub image_url: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    pub link: Option<String>,
}

impl IntoCardData for ApiCardResponse {
    fn into_card_data(&self) -> CardData {
        CardData {
            title: self.title.clone(),
            description: self.description.clone().unwrap_or_default(),
            image_url: self.image_url.clone().unwrap_or_default(),
            tags: self.tags.clone(),
            link: self.link.clone().unwrap_or_default(),
        }
    }
}

// ---------------------------------------------------------------------------
// Batch conversion for a Vec of API responses
// ---------------------------------------------------------------------------

impl IntoCardData for Vec<ApiCardResponse> {
    fn into_card_data(&self) -> Vec<CardData> {
        self.iter().map(|item| item.into_card_data()).collect()
    }
}

// ---------------------------------------------------------------------------
// Component that consumes CardData
// ---------------------------------------------------------------------------

#[component]
pub fn CardComponent(data: CardData) -> impl IntoView {
    view! {
        <a href=data.link class="card">
            <img src=data.image_url alt=data.title class="card__image" />
            <div class="card__body">
                <h3 class="card__title">{data.title}</h3>
                <p class="card__description">{data.description}</p>
                <div class="card__tags">
                    <For
                        each=move || data.tags.clone()
                        key=|tag| tag.clone()
                        let:tag
                    >
                        <span class="card__tag">{tag}</span>
                    </For>
                </div>
            </div>
        </a>
    }
}

// ---------------------------------------------------------------------------
// Usage: Resource + For
// ---------------------------------------------------------------------------

mod example_usage {
    use super::*;

    async fn fetch_cards() -> Vec<ApiCardResponse> {
        reqwasm::http::Request::get("/api/cards")
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap_or_default()
    }

    pub fn CardList() -> impl IntoView {
        let cards = Resource::new(|| (), |_| fetch_cards());

        view! {
            <div class="card-grid">
                <Suspense fallback=move || view! { <p>"Loading cards..."</p> }>
                    {move || {
                        cards.get()
                            .map(|api_cards: &Vec<ApiCardResponse>| {
                                let cards: Vec<CardData> = api_cards.into_card_data();
                                view! {
                                    <For
                                        each=move || cards.clone()
                                        key=|card| card.title.clone()
                                        let:card
                                    >
                                        <CardComponent data=card />
                                    </For>
                                }
                            })
                    }}
                </Suspense>
            </div>
        }
    }
}
