# Component AST Output Reference

This reference defines the AST (Abstract Syntax Tree) format used when ingesting HTML pages or design specs. Every ingested component MUST output this AST format.

## AST Structure

Each component is documented as a structured object with these sections:

```
Component {
    name: string,
    tag: string,                    // HTML root tag
    description: string,
    is_reusable: boolean,           // true if repeated in page
    occurrence_count: number,       // how many times in the page

    attributes: [
        Attribute {
            name: string,           // HTML attribute name
            value_type: "static" | "dynamic" | "reactive",
            default_value: string | null,
            value_example: string,
        }
    ],

    styles: [
        StyleRule {
            property: string,       // CSS property
            value: string,          // CSS value
            selector: string | null, // if class-based
            responsive: [
                { breakpoint: string, property: string, value: string }
            ],
        }
    ],

    classes: [
        ClassRule {
            name: string,
            rules: string,          // raw CSS rules
        }
    ],

    children: [
        Child {
            name: string,           // component or element name
            type: "component" | "element" | "text" | "slot",
            is_repeated: boolean,
            content: string | null, // for text nodes
        }
    ],

    events: [
        Event {
            name: string,           // DOM event name (click, input, submit...)
            handler_type: "inline" | "external",
            behavior: string,       // what it does
            js_code: string | null, // original JavaScript code
            leptos_suggestion: string, // suggested Leptos equivalent
        }
    ],

    slots: [
        Slot {
            name: string,
            expected_content: "text" | "elements" | "components" | "any",
            default_content: string | null,
        }
    ],

    data_requirements: [
        DataRequirement {
            field_name: string,
            field_type: string,
            source: "prop" | "api" | "context" | "signal",
            required: boolean,
        }
    ],

    dto_trait: string | null,       // DTO trait name if applicable

    javascript_map: [
        {
            js_function: string,
            behavior: string,
            leptos_equivalent: string,
        }
    ]
}
```

## Output Format

When ingesting HTML, output the AST in BOTH formats:

### 1. Markdown Format (for human review)

```markdown
## Component: ProductCard

**Tag:** `div` | **Reusable:** Yes | **Occurrences:** 6

### Attributes
| Name | Type | Default | Example |
|------|------|---------|---------|
| class | static | "product-card" | "product-card featured" |
| data-id | dynamic | null | "12345" |

### Styles
| Property | Value | Responsive |
|----------|-------|------------|
| border-radius | 8px | - |
| box-shadow | 0 2px 8px rgba(0,0,0,0.1) | lg: 0 4px 16px |

### Events
| Event | Type | Behavior | JS Code | Leptos Suggestion |
|-------|------|----------|---------|-------------------|
| click | inline | Opens product detail | `window.location = '/product/' + id` | `use_navigate()` |

### JavaScript Map
| JS Function | Behavior | Leptos Equivalent |
|-------------|----------|-------------------|
| toggleWishlist() | Adds/removes from wishlist | `WriteSignal<bool>` |
```

### 2. JSON Format (for programmatic use)

```json
{
  "component": {
    "name": "ProductCard",
    "tag": "div",
    "is_reusable": true,
    "occurrence_count": 6,
    "attributes": [
      {
        "name": "class",
        "value_type": "static",
        "default_value": "product-card",
        "value_example": "product-card featured"
      }
    ],
    "events": [
      {
        "name": "click",
        "handler_type": "inline",
        "behavior": "Opens product detail",
        "js_code": "window.location = '/product/' + id",
        "leptos_suggestion": "use_navigate()"
      }
    ],
    "styles": [
      {
        "property": "border-radius",
        "value": "8px",
        "selector": ".product-card",
        "responsive": []
      }
    ],
    "javascript_map": [
      {
        "js_function": "toggleWishlist()",
        "behavior": "Adds/removes from wishlist",
        "leptos_equivalent": "WriteSignal<bool>"
      }
    ]
  }
}
```

## Complete Example

### Source HTML

```html
<div class="product-card" data-id="12345">
  <div class="product-card__image-wrapper">
    <img
      class="product-card__image"
      src="https://cdn.example.com/product-12345.jpg"
      alt="Wireless Headphones"
      loading="lazy"
    />
    <button
      class="product-card__wishlist-btn"
      onclick="toggleWishlist(12345)"
      aria-label="Add to wishlist"
    >
      <svg class="icon-heart" viewBox="0 0 24 24">
        <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
      </svg>
    </button>
    <span class="product-card__badge product-card__badge--sale">-20%</span>
  </div>
  <div class="product-card__body">
    <h3 class="product-card__title">Wireless Headphones</h3>
    <p class="product-card__description">Premium noise-cancelling over-ear headphones</p>
    <div class="product-card__rating">
      <div class="stars" data-rating="4.5">
        <span class="star filled">&#9733;</span>
        <span class="star filled">&#9733;</span>
        <span class="star filled">&#9733;</span>
        <span class="star filled">&#9733;</span>
        <span class="star half">&#9733;</span>
      </div>
      <span class="review-count">(128 reviews)</span>
    </div>
    <div class="product-card__pricing">
      <span class="product-card__price product-card__price--current">$79.99</span>
      <span class="product-card__price product-card__price--original">$99.99</span>
    </div>
    <button
      class="product-card__add-to-cart"
      onclick="addToCart({ id: 12345, name: 'Wireless Headphones', price: 79.99 })"
    >
      Add to Cart
    </button>
  </div>
</div>
```

### Markdown AST Output

```markdown
## Component: ProductCard

**Tag:** `div` | **Reusable:** Yes | **Occurrences:** 6

### Attributes
| Name | Type | Default | Example |
|------|------|---------|---------|
| class | static | "product-card" | "product-card featured" |
| data-id | dynamic | null | "12345" |

### Styles
| Property | Value | Selector | Responsive |
|----------|-------|----------|------------|
| display | flex | .product-card | - |
| flex-direction | column | .product-card | - |
| border-radius | 12px | .product-card | - |
| box-shadow | 0 2px 8px rgba(0,0,0,0.1) | .product-card | lg: 0 4px 16px rgba(0,0,0,0.12) |
| overflow | hidden | .product-card | - |
| transition | transform 0.2s ease | .product-card | - |
| position | relative | .product-card__image-wrapper | - |
| aspect-ratio | 4/3 | .product-card__image-wrapper | - |
| object-fit | cover | .product-card__image | - |
| width | 100% | .product-card__image | - |
| position | absolute | .product-card__wishlist-btn | - |
| top | 12px | .product-card__wishlist-btn | - |
| right | 12px | .product-card__wishlist-btn | - |
| padding | 16px | .product-card__body | - |
| font-size | 1rem | .product-card__title | - |
| font-weight | 600 | .product-card__title | - |
| margin-bottom | 4px | .product-card__title | - |
| color | #6b7280 | .product-card__description | - |
| font-size | 0.875rem | .product-card__description | - |
| display | flex | .product-card__pricing | - |
| align-items | baseline | .product-card__pricing | - |
| gap | 8px | .product-card__pricing | - |
| font-size | 1.25rem | .product-card__price--current | - |
| font-weight | 700 | .product-card__price--current | - |
| color | #111827 | .product-card__price--current | - |
| text-decoration | line-through | .product-card__price--original | - |
| color | #9ca3af | .product-card__price--original | - |
| width | 100% | .product-card__add-to-cart | - |
| padding | 10px 16px | .product-card__add-to-cart | - |
| background-color | #111827 | .product-card__add-to-cart | - |
| color | #fff | .product-card__add-to-cart | - |
| border | none | .product-card__add-to-cart | - |
| border-radius | 8px | .product-card__add-to-cart | - |
| cursor | pointer | .product-card__add-to-cart | - |
| font-weight | 500 | .product-card__add-to-cart | - |
| font-size | 0.875rem | .product-card__add-to-cart | - |

### Classes
| Name | Rules |
|------|-------|
| .product-card | display: flex; flex-direction: column; border-radius: 12px; box-shadow: 0 2px 8px rgba(0,0,0,0.1); overflow: hidden; transition: transform 0.2s ease; |
| .product-card__image-wrapper | position: relative; aspect-ratio: 4/3; |
| .product-card__image | width: 100%; height: 100%; object-fit: cover; |
| .product-card__wishlist-btn | position: absolute; top: 12px; right: 12px; width: 36px; height: 36px; border-radius: 50%; border: none; background: rgba(255,255,255,0.9); cursor: pointer; display: flex; align-items: center; justify-content: center; |
| .product-card__badge--sale | position: absolute; top: 12px; left: 12px; background: #ef4444; color: white; padding: 2px 8px; border-radius: 4px; font-size: 0.75rem; font-weight: 600; |
| .product-card__body | padding: 16px; |
| .product-card__title | font-size: 1rem; font-weight: 600; margin-bottom: 4px; color: #111827; |
| .product-card__description | color: #6b7280; font-size: 0.875rem; margin-bottom: 8px; |
| .product-card__rating | display: flex; align-items: center; gap: 4px; margin-bottom: 12px; |
| .product-card__pricing | display: flex; align-items: baseline; gap: 8px; margin-bottom: 16px; |
| .product-card__price--current | font-size: 1.25rem; font-weight: 700; color: #111827; |
| .product-card__price--original | font-size: 0.875rem; text-decoration: line-through; color: #9ca3af; |
| .product-card__add-to-cart | width: 100%; padding: 10px 16px; background-color: #111827; color: #fff; border: none; border-radius: 8px; cursor: pointer; font-weight: 500; font-size: 0.875rem; transition: background-color 0.2s ease; |

### Children
| Name | Type | Repeated | Content |
|------|------|----------|---------|
| product-card__image-wrapper | element | false | null |
| product-card__image | element | false | null |
| product-card__wishlist-btn | element | false | null |
| icon-heart | element | false | SVG path |
| product-card__badge | element | false | "-20%" |
| product-card__body | element | false | null |
| product-card__title | element | false | "Wireless Headphones" |
| product-card__description | element | false | "Premium noise-cancelling over-ear headphones" |
| product-card__rating | element | false | null |
| product-card__pricing | element | false | null |
| product-card__add-to-cart | element | false | "Add to Cart" |

### Events
| Event | Type | Behavior | JS Code | Leptos Suggestion |
|-------|------|----------|---------|-------------------|
| click | inline | Toggles wishlist status | `toggleWishlist(12345)` | `on:click` with `WriteSignal<bool>` updating wishlist context |
| click | inline | Adds product to cart | `addToCart({ id: 12345, name: 'Wireless Headphones', price: 79.99 })` | `on:click` dispatching `CartAction::AddItem` to cart context/signal |

### JavaScript Map
| JS Function | Behavior | Leptos Equivalent |
|-------------|----------|-------------------|
| `toggleWishlist(id)` | Adds/removes product from user wishlist | `cx.provide_context(WishlistSignal); on:click=move |_| wishlist_toggle(id)` |
| `addToCart({id, name, price})` | Pushes item to shopping cart state | `on:click=move |_| cart_dispatch.push(CartAction::Add(CartItem::new(id, name, price)))` |
| star rating render | Renders filled/half/empty stars based on float | Computed view: `move || (0..5).map(|i| view! { <Star filled=rating > i as f64 /> })` |

### Slots
| Name | Expected Content | Default |
|------|-----------------|---------|
| badge | elements | null (conditionally rendered) |
| actions | elements | "Add to Cart" button |

### Data Requirements
| Field | Type | Source | Required |
|-------|------|--------|----------|
| id | String | prop | true |
| title | String | prop | true |
| description | String | prop | false |
| image_url | String | prop | true |
| price | f64 | prop | true |
| original_price | Option<f64> | prop | false |
| discount_percent | Option<u8> | prop | false |
| rating | f64 | prop | false |
| review_count | u32 | prop | false |
| is_in_wishlist | bool | signal | false |
| is_on_sale | bool | derived (original_price.is_some()) | false |

### DTO Trait
```rust
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ProductCardDto {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub image_url: String,
    pub price: f64,
    pub original_price: Option<f64>,
    pub discount_percent: Option<u8>,
    pub rating: Option<f64>,
    pub review_count: Option<u32>,
    pub image_alt: Option<String>,
    pub badge: Option<BadgeKind>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub enum BadgeKind {
    Sale(u8),
    New,
    OutOfStock,
}
```
```

### JSON AST Output

```json
{
  "component": {
    "name": "ProductCard",
    "tag": "div",
    "description": "A product card displaying image, title, pricing, rating, and action buttons for an e-commerce listing",
    "is_reusable": true,
    "occurrence_count": 6,
    "attributes": [
      {
        "name": "class",
        "value_type": "static",
        "default_value": "product-card",
        "value_example": "product-card featured"
      },
      {
        "name": "data-id",
        "value_type": "dynamic",
        "default_value": null,
        "value_example": "12345"
      }
    ],
    "styles": [
      {
        "property": "display",
        "value": "flex",
        "selector": ".product-card",
        "responsive": []
      },
      {
        "property": "flex-direction",
        "value": "column",
        "selector": ".product-card",
        "responsive": []
      },
      {
        "property": "border-radius",
        "value": "12px",
        "selector": ".product-card",
        "responsive": []
      },
      {
        "property": "box-shadow",
        "value": "0 2px 8px rgba(0,0,0,0.1)",
        "selector": ".product-card",
        "responsive": [
          { "breakpoint": "lg", "property": "box-shadow", "value": "0 4px 16px rgba(0,0,0,0.12)" }
        ]
      },
      {
        "property": "overflow",
        "value": "hidden",
        "selector": ".product-card",
        "responsive": []
      },
      {
        "property": "transition",
        "value": "transform 0.2s ease",
        "selector": ".product-card",
        "responsive": []
      },
      {
        "property": "position",
        "value": "relative",
        "selector": ".product-card__image-wrapper",
        "responsive": []
      },
      {
        "property": "aspect-ratio",
        "value": "4/3",
        "selector": ".product-card__image-wrapper",
        "responsive": []
      },
      {
        "property": "object-fit",
        "value": "cover",
        "selector": ".product-card__image",
        "responsive": []
      },
      {
        "property": "width",
        "value": "100%",
        "selector": ".product-card__image",
        "responsive": []
      },
      {
        "property": "position",
        "value": "absolute",
        "selector": ".product-card__wishlist-btn",
        "responsive": []
      },
      {
        "property": "top",
        "value": "12px",
        "selector": ".product-card__wishlist-btn",
        "responsive": []
      },
      {
        "property": "right",
        "value": "12px",
        "selector": ".product-card__wishlist-btn",
        "responsive": []
      },
      {
        "property": "padding",
        "value": "16px",
        "selector": ".product-card__body",
        "responsive": []
      },
      {
        "property": "font-size",
        "value": "1rem",
        "selector": ".product-card__title",
        "responsive": []
      },
      {
        "property": "font-weight",
        "value": "600",
        "selector": ".product-card__title",
        "responsive": []
      },
      {
        "property": "color",
        "value": "#6b7280",
        "selector": ".product-card__description",
        "responsive": []
      },
      {
        "property": "display",
        "value": "flex",
        "selector": ".product-card__pricing",
        "responsive": []
      },
      {
        "property": "align-items",
        "value": "baseline",
        "selector": ".product-card__pricing",
        "responsive": []
      },
      {
        "property": "gap",
        "value": "8px",
        "selector": ".product-card__pricing",
        "responsive": []
      },
      {
        "property": "font-size",
        "value": "1.25rem",
        "selector": ".product-card__price--current",
        "responsive": []
      },
      {
        "property": "font-weight",
        "value": "700",
        "selector": ".product-card__price--current",
        "responsive": []
      },
      {
        "property": "color",
        "value": "#111827",
        "selector": ".product-card__price--current",
        "responsive": []
      },
      {
        "property": "text-decoration",
        "value": "line-through",
        "selector": ".product-card__price--original",
        "responsive": []
      },
      {
        "property": "color",
        "value": "#9ca3af",
        "selector": ".product-card__price--original",
        "responsive": []
      },
      {
        "property": "width",
        "value": "100%",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      },
      {
        "property": "padding",
        "value": "10px 16px",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      },
      {
        "property": "background-color",
        "value": "#111827",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      },
      {
        "property": "color",
        "value": "#fff",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      },
      {
        "property": "border",
        "value": "none",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      },
      {
        "property": "border-radius",
        "value": "8px",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      },
      {
        "property": "cursor",
        "value": "pointer",
        "selector": ".product-card__add-to-cart",
        "responsive": []
      }
    ],
    "classes": [
      { "name": "product-card", "rules": "display: flex; flex-direction: column; border-radius: 12px; box-shadow: 0 2px 8px rgba(0,0,0,0.1); overflow: hidden; transition: transform 0.2s ease;" },
      { "name": "product-card__image-wrapper", "rules": "position: relative; aspect-ratio: 4/3;" },
      { "name": "product-card__image", "rules": "width: 100%; height: 100%; object-fit: cover;" },
      { "name": "product-card__wishlist-btn", "rules": "position: absolute; top: 12px; right: 12px; width: 36px; height: 36px; border-radius: 50%; border: none; background: rgba(255,255,255,0.9); cursor: pointer; display: flex; align-items: center; justify-content: center;" },
      { "name": "product-card__badge--sale", "rules": "position: absolute; top: 12px; left: 12px; background: #ef4444; color: white; padding: 2px 8px; border-radius: 4px; font-size: 0.75rem; font-weight: 600;" },
      { "name": "product-card__body", "rules": "padding: 16px;" },
      { "name": "product-card__title", "rules": "font-size: 1rem; font-weight: 600; margin-bottom: 4px; color: #111827;" },
      { "name": "product-card__description", "rules": "color: #6b7280; font-size: 0.875rem; margin-bottom: 8px;" },
      { "name": "product-card__rating", "rules": "display: flex; align-items: center; gap: 4px; margin-bottom: 12px;" },
      { "name": "product-card__pricing", "rules": "display: flex; align-items: baseline; gap: 8px; margin-bottom: 16px;" },
      { "name": "product-card__price--current", "rules": "font-size: 1.25rem; font-weight: 700; color: #111827;" },
      { "name": "product-card__price--original", "rules": "font-size: 0.875rem; text-decoration: line-through; color: #9ca3af;" },
      { "name": "product-card__add-to-cart", "rules": "width: 100%; padding: 10px 16px; background-color: #111827; color: #fff; border: none; border-radius: 8px; cursor: pointer; font-weight: 500; font-size: 0.875rem; transition: background-color 0.2s ease;" }
    ],
    "children": [
      { "name": "product-card__image-wrapper", "type": "element", "is_repeated": false, "content": null },
      { "name": "product-card__image", "type": "element", "is_repeated": false, "content": null },
      { "name": "product-card__wishlist-btn", "type": "element", "is_repeated": false, "content": null },
      { "name": "icon-heart", "type": "element", "is_repeated": false, "content": "<svg>...</svg>" },
      { "name": "product-card__badge", "type": "element", "is_repeated": false, "content": "-20%" },
      { "name": "product-card__body", "type": "element", "is_repeated": false, "content": null },
      { "name": "product-card__title", "type": "element", "is_repeated": false, "content": "Wireless Headphones" },
      { "name": "product-card__description", "type": "element", "is_repeated": false, "content": "Premium noise-cancelling over-ear headphones" },
      { "name": "product-card__rating", "type": "element", "is_repeated": false, "content": null },
      { "name": "product-card__pricing", "type": "element", "is_repeated": false, "content": null },
      { "name": "product-card__add-to-cart", "type": "element", "is_repeated": false, "content": "Add to Cart" }
    ],
    "events": [
      {
        "name": "click",
        "handler_type": "inline",
        "behavior": "Toggles wishlist status for the product",
        "js_code": "toggleWishlist(12345)",
        "leptos_suggestion": "on:click with WriteSignal<bool> updating wishlist context"
      },
      {
        "name": "click",
        "handler_type": "inline",
        "behavior": "Adds product to shopping cart",
        "js_code": "addToCart({ id: 12345, name: 'Wireless Headphones', price: 79.99 })",
        "leptos_suggestion": "on:click dispatching CartAction::AddItem to cart context/signal"
      }
    ],
    "slots": [
      {
        "name": "badge",
        "expected_content": "elements",
        "default_content": null
      },
      {
        "name": "actions",
        "expected_content": "elements",
        "default_content": "Add to Cart button"
      }
    ],
    "data_requirements": [
      { "field_name": "id", "field_type": "String", "source": "prop", "required": true },
      { "field_name": "title", "field_type": "String", "source": "prop", "required": true },
      { "field_name": "description", "field_type": "String", "source": "prop", "required": false },
      { "field_name": "image_url", "field_type": "String", "source": "prop", "required": true },
      { "field_name": "price", "field_type": "f64", "source": "prop", "required": true },
      { "field_name": "original_price", "field_type": "Option<f64>", "source": "prop", "required": false },
      { "field_name": "discount_percent", "field_type": "Option<u8>", "source": "prop", "required": false },
      { "field_name": "rating", "field_type": "f64", "source": "prop", "required": false },
      { "field_name": "review_count", "field_type": "u32", "source": "prop", "required": false },
      { "field_name": "is_in_wishlist", "field_type": "bool", "source": "signal", "required": false },
      { "field_name": "is_on_sale", "field_type": "bool", "source": "signal", "required": false }
    ],
    "dto_trait": "ProductCardDto",
    "javascript_map": [
      {
        "js_function": "toggleWishlist(id)",
        "behavior": "Adds/removes product from user wishlist",
        "leptos_equivalent": "cx.provide_context(WishlistSignal); on:click=move |_| wishlist_toggle(id)"
      },
      {
        "js_function": "addToCart({id, name, price})",
        "behavior": "Pushes item to shopping cart state",
        "leptos_equivalent": "on:click=move |_| cart_dispatch.push(CartAction::Add(CartItem::new(id, name, price)))"
      },
      {
        "js_function": "star rating render",
        "behavior": "Renders filled/half/empty stars based on float rating",
        "leptos_equivalent": "move || (0..5).map(|i| view! { <Star filled=rating > i as f64 /> }).collect::<Vec<_>>()"
      }
    ]
  }
}
```

## Leptos Suggested Component (from AST)

```rust
#[component]
pub fn ProductCard(
    /// Product data
    product: ProductCardDto,
    /// Optional class override
    #[prop(optional)]
    class: Option<String>,
) -> impl IntoView {
    let ProductCardDto {
        id,
        title,
        description,
        image_url,
        price,
        original_price,
        discount_percent,
        rating,
        review_count,
        image_alt,
        badge,
    } = product;

    let (is_in_wishlist, set_wishlist) = signal(false);

    let cart = expect_context::<WriteSignal<Vec<CartItem>>>();

    let on_toggle_wishlist = move |_| {
        set_wishlist.update(|w| *w = !*w);
    };

    let on_add_to_cart = move |_| {
        cart.update(|c| {
            c.push(CartItem::new(id.clone(), title.clone(), price));
        });
    };

    let formatted_price = format_price(price);
    let formatted_original = original_price.map(format_price);

    let badge_text = match badge {
        Some(BadgeKind::Sale(pct)) => Some(format!("-{}%", pct)),
        Some(BadgeKind::New) => Some("New".to_string()),
        Some(BadgeKind::OutOfStock) => Some("Out of Stock".to_string()),
        None => None,
    };

    view! {
        <div class={classes!("product-card", class)}>
            <div class="product-card__image-wrapper">
                <img class="product-card__image" src=image_url alt=image_alt loading="lazy" />
                <button
                    class="product-card__wishlist-btn"
                    on:click=on_toggle_wishlist
                    aria-label="Add to wishlist"
                >
                    <svg class=classes!("icon-heart", is_in_wishlist.get().then_some("filled")) viewBox="0 0 24 24">
                        <path d="M12 21.35l-1.45-1.32C5.4 15.36 2 12.28 2 8.5 2 5.42 4.42 3 7.5 3c1.74 0 3.41.81 4.5 2.09C13.09 3.81 14.76 3 16.5 3 19.58 3 22 5.42 22 8.5c0 3.78-3.4 6.86-8.55 11.54L12 21.35z"/>
                    </svg>
                </button>
                {badge_text.map(|text| view! {
                    <span class="product-card__badge product-card__badge--sale">{text}</span>
                })}
            </div>
            <div class="product-card__body">
                <h3 class="product-card__title">{title}</h3>
                {description.map(|desc| view! {
                    <p class="product-card__description">{desc}</p>
                })}
                <div class="product-card__rating">
                    {rating.map(|r| {
                        (0..5).map(|i| {
                            let filled = i as f64 < r.floor();
                            let half = !filled && (i as f64) < r;
                            view! { <span class=classes!("star", filled.then_some("filled"), half.then_some("half"))>&#9733;</span> }
                        }).collect::<Vec<_>>()
                    })}
                    <span class="review-count">
                        {review_count.map(|c| format!("({} reviews)", c))}
                    </span>
                </div>
                <div class="product-card__pricing">
                    <span class="product-card__price product-card__price--current">{formatted_price}</span>
                    {formatted_original.map(|orig| view! {
                        <span class="product-card__price product-card__price--original">{orig}</span>
                    })}
                </div>
                <button class="product-card__add-to-cart" on:click=on_add_to_cart>
                    "Add to Cart"
                </button>
            </div>
        </div>
    }
}
```
