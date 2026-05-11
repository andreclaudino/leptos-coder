# HTML Ingestion Pipeline

Reference for converting full HTML pages (with CSS and JavaScript) into Leptos v0.8.x components.

---

## Pipeline Overview

1. **Parse HTML** — Analyze full HTML structure (tags, attributes, hierarchy)
2. **Extract CSS** — Inline styles, classes, external stylesheets
3. **Extract JavaScript** — Event listeners, fetch calls, DOM manipulation, state
4. **Decompose into Components** — Identify single vs repeated elements
5. **Generate Component AST** — Document each component's properties
6. **Generate Leptos Code** — Builder pattern components
7. **Output JS Translation Map** — Map JS functions to future Rust equivalents

---

## Step 1: Parse HTML Structure

For each HTML page, create an element tree:

```
Document root
├── sections
│   └── containers
│       └── elements
```

Identify:

| Category | Examples |
|---|---|
| Semantic elements | `header`, `nav`, `main`, `footer`, `aside`, `section`, `article` |
| Repeated patterns | Cards, list items, table rows, grid cells |
| Unique elements | Hero, CTA, featured section, modals |
| Interactive elements | Forms, buttons, dropdowns, toggles, accordions |
| Media elements | Images, videos, SVGs, icons |

For each element, record:
- Tag name
- All attributes (id, class, data-*, aria-*, role, etc.)
- Text content (including whitespace significance)
- Child hierarchy order
- Whether the element appears once or repeats

---

## Step 2: Extract CSS

For each element, extract:

| Property Type | Details |
|---|---|
| Inline styles | `style="..."` attribute values |
| Class names | All classes applied to the element |
| CSS rules | Full rule blocks for each class |
| Computed styles | Colors, fonts, sizes, spacing, borders, shadows |
| Responsive breakpoints | `@media` queries affecting the element |
| CSS variables | `--custom-properties` used or defined |
| Pseudo-classes | `:hover`, `:focus`, `:active`, `::before`, `::after` |

**Rule: Preserve exact CSS values.** Colors, sizes, fonts, spacing must match the original pixel-perfectly.

### Extraction Template

For every element, produce:

```
Element: <button class="btn btn-primary">
Classes:
  - .btn {
      padding: 8px 16px;
      border: none;
      border-radius: 6px;
      cursor: pointer;
      font-family: inherit;
    }
  - .btn-primary {
      background-color: #3B82F6;
      color: #FFFFFF;
    }
  - .btn:hover {
      background-color: #2563EB;
      transition: background-color 0.2s ease;
    }
Inline styles: (none)
CSS variables: (none)
Pseudo-classes: :hover (background-color change)
```

---

## Step 3: Extract JavaScript

For each script block and inline event handler, extract:

| Category | Examples |
|---|---|
| Event listeners | `click`, `input`, `submit`, `scroll`, `resize`, `keydown` |
| DOM manipulation | `createElement`, `appendChild`, `classList.toggle`, `innerHTML` |
| State management | Variables, objects, arrays that change over time |
| API calls | `fetch()`, `XMLHttpRequest`, WebSocket |
| Timers | `setTimeout`, `setInterval`, `requestAnimationFrame` |
| Conditionals | Show/hide logic, enable/disable, class toggling |
| Form handling | Validation, submission, serialization |
| Animations | CSS transitions triggered by JS, scroll-based effects |

### Extraction Template

For every JS behavior, produce a named block:

```
[JS-001] handleMobileMenuToggle
  Trigger: click on #menu-toggle button
  Behavior: Toggles 'open' class on #mobile-nav, toggles aria-expanded attribute
  Affects: #mobile-nav (display: none -> display: block)
  State: mobileMenuOpen (boolean)
  Leptos equivalent: WriteSignal<bool> + class:open=signal

[JS-002] fetchProducts
  Trigger: page load, or click on .load-more button
  Behavior: GET /api/products?page=N, appends product cards to #product-grid
  Affects: #product-grid (appends child elements)
  State: products (array), currentPage (number), isLoading (boolean)
  Leptos equivalent: Resource<Vec<Product>, _> + pagination logic

[JS-003] validateContactForm
  Trigger: submit on #contact-form
  Behavior: Validates required fields, shows error messages, submits via fetch POST
  Affects: .error-message elements (text content), #contact-form (submit)
  State: errors (object), isValid (boolean), isSubmitting (boolean)
  Leptos equivalent: Action::new(...) + validation logic + ServerAction
```

---

## Step 4: Component Decomposition

### Rules

| Pattern | Rule |
|---|---|
| Single-occurrence elements | Individual components (Header, Footer, Nav, Hero) |
| Repeated patterns | Reusable components with data props (Card, ListItem, TableRow) |
| Layout containers | Wrapper components with slots |
| Interactive widgets | Components with event handlers and local state |
| Utility groups | Shared style components (Badge, Icon, Avatar) |

### Example Decomposition — Blog Page

```
Page
├── Header (single) -> HeaderComponent
│   ├── Nav (single) -> NavComponent
│   │   └── NavItem (repeated) -> NavItemComponent
│   └── Logo (single) -> LogoComponent
├── HeroSection (single) -> HeroSectionComponent
├── ArticleList (single) -> ArticleListComponent
│   └── ArticleCard (repeated) -> ArticleCardComponent
│       ├── CardImage (conditional) -> CardImageComponent
│       └── TagBadge (repeated) -> TagBadgeComponent
├── Sidebar (single) -> SidebarComponent
│   └── Widget (repeated) -> WidgetComponent
└── Footer (single) -> FooterComponent
```

### Heuristics for Repeated Elements

- Same tag + same class pattern appearing 2+ times = repeated component
- Table body rows = repeated component
- Grid/list children with identical structure = repeated component
- Navigation links = repeated component
- Form inputs in a group = repeated component

---

## Step 5: Component AST Output

For each component, generate an AST document (see `COMPONENT_AST_OUTPUT.md` for full format).

Minimal AST structure:

```
Component: ArticleCard
  Tag: <article>
  Root class: article-card
  Props:
    - title: String
    - excerpt: String
    - date: String
    - image_url: Option<String>
    - tags: Vec<String>
    - href: String
  Children:
    - CardImage (conditional on image_url)
    - TagBadge (repeated, mapped from tags)
  Events: click -> navigate to href
  CSS classes: .article-card, .article-card:hover, .article-card-body
  Slot: (none — fully data-driven)
```

---

## Step 6: Generate Leptos Code

### Builder Pattern Requirements

Every generated component MUST:

1. **Use the builder pattern** (see `BUILDER_PATTERN.md`)
2. **Replicate exact CSS/styles** from the original HTML
3. **Include all HTML attributes** as builder methods
4. **Use placeholder images** from `https://placehold.co/{w}x{h}/{bg}/{fg}?text={label}`
5. **Include slots** for customizable content areas
6. **Generate a DTO trait** if the component receives complex data
7. **Implement `Clone`** on builder and props where needed

### Code Generation Template

```rust
use leptos::*;
use leptos::html::*;

#[derive(Clone, Debug)]
pub struct ArticleCardProps {
    pub title: String,
    pub excerpt: String,
    pub date: String,
    pub image_url: Option<String>,
    pub tags: Vec<String>,
    pub href: String,
}

#[component]
pub fn ArticleCard(props: ArticleCardProps) -> impl IntoView {
    ArticleCardBuilder::new(props).build()
}

pub struct ArticleCardBuilder {
    props: ArticleCardProps,
    class: String,
    style: String,
    on_click: Option<Callback<ev::MouseEvent>>,
}

impl ArticleCardBuilder {
    pub fn new(props: ArticleCardProps) -> Self {
        Self {
            props,
            class: String::from("article-card"),
            style: String::new(),
            on_click: None,
        }
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = style.into();
        self
    }

    pub fn on_click(mut self, f: impl Fn(ev::MouseEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(Box::new(f)));
        self
    }

    pub fn build(self) -> impl IntoView {
        let ArticleCardProps {
            title,
            excerpt,
            date,
            image_url,
            tags,
            href,
        } = self.props;

        view! {
            <article
                class=self.class
                style=self.style
                on:click=move |e| {
                    if let Some(ref cb) = self.on_click {
                        cb.call(e);
                    }
                }
            >
                {image_url.map(|url| {
                    view! {
                        <img
                            src=url
                            alt=title.clone()
                            class="article-card-image"
                            loading="lazy"
                        />
                    }
                })}

                <div class="article-card-body">
                    <time class="article-card-date">{date}</time>
                    <h3 class="article-card-title">
                        <a href=href>{title}</a>
                    </h3>
                    <p class="article-card-excerpt">{excerpt}</p>
                    <div class="article-card-tags">
                        <For
                            each=move || tags.clone()
                            key=|tag| tag.clone()
                            let:tag
                        >
                            <TagBadge label=tag />
                        </For>
                    </div>
                </div>
            </article>
        }
    }
}
```

---

## Step 7: JavaScript Translation Map

### Mapping Table

```
JS Function/Handler     | Behavior                              | Suggested Leptos Equivalent
------------------------|---------------------------------------|-------------------------------------------
handleClick()           | Toggles .active class on nav          | WriteSignal<bool> + class:active=signal
fetchData(page)         | GET /api/posts?page=N                 | Resource::new(...) or spawn_local + reqwest
validateForm()          | Checks required fields                | Action::new(...) + validation logic
showModal(id)           | Sets display:block on hidden element  | WriteSignal<bool> + Show component
hideModal(id)           | Sets display:none on visible element  | WriteSignal<bool> + Show component
filterList(query)       | Filters DOM list by text match        | Memo::new(...) derived from signal
debounce(fn, ms)        | Delays execution                      | Custom use_debounce hook / setTimeout
localStorage.get(key)   | Reads persisted data                  | leptos_use::use_local_storage
addEventListener(...)   | Binds event to element                | on:event=handler on view element
classList.toggle(...)   | Adds/removes class                    | class:foo=signal (dynamic class binding)
scrollTo(top)           | Scrolls page                          | window().scroll_to_with_scroll_to_options()
setInterval(fn, ms)     | Repeated timer                        | spawn_local + gloo_timers::callback::set_interval
```

### State Mapping

```
JS Pattern                    | Leptos Equivalent
------------------------------|---------------------------------------
let x = value;                | let (x, set_x) = signal(value);
x = newValue;                 | set_x.set(new_value);
const [x, setX] = useState(); | let (x, set_x) = signal(initial);
useEffect(() => { ... });     | create_effect(move || { ... });
useEffect(() => { ... }, [x])| Effect depends on signal access
if (condition) render A else B | view! { if condition { A } else { B } }
array.map(item => <Comp/>)   | <For each=... key=... let:item />
{isLoading && <Spinner/>}     | <Show when=isLoading fallback=... />
```

---

## Fidelity Rules

1. **Exact replication**: Sizes, colors, fonts, spacing, layout MUST match the original
2. **All text preserved**: Labels, placeholders, alt texts, titles, aria-labels
3. **All interactions preserved**: Hover states, transitions, animations, focus rings
4. **Builder allows override**: Any property can be changed at build time
5. **No loss of functionality**: Every JS behavior must be mapped to a Rust equivalent
6. **Accessibility preserved**: All ARIA attributes, roles, tab indices must be kept
7. **Semantic HTML preserved**: Use equivalent Leptos components for semantic tags

---

## Complete Example: Product Listing Page

### Input HTML

```html
<!DOCTYPE html>
<html lang="en">
<head>
  <meta charset="UTF-8">
  <meta name="viewport" content="width=device-width, initial-scale=1.0">
  <title>Product Listing</title>
  <style>
    * { margin: 0; padding: 0; box-sizing: border-box; }
    body { font-family: 'Inter', sans-serif; color: #1E293B; background: #F8FAFC; }

    .site-header {
      background: #FFFFFF;
      border-bottom: 1px solid #E2E8F0;
      padding: 16px 24px;
      display: flex;
      align-items: center;
      justify-content: space-between;
      position: sticky;
      top: 0;
      z-index: 100;
    }
    .site-header .logo {
      font-size: 20px;
      font-weight: 700;
      color: #3B82F6;
      text-decoration: none;
    }
    .header-nav { display: flex; gap: 24px; }
    .header-nav a {
      color: #64748B;
      text-decoration: none;
      font-size: 14px;
      font-weight: 500;
      transition: color 0.2s ease;
    }
    .header-nav a:hover { color: #3B82F6; }
    .header-actions { display: flex; gap: 12px; align-items: center; }
    .btn-cart {
      position: relative;
      background: none;
      border: none;
      cursor: pointer;
      font-size: 20px;
    }
    .cart-count {
      position: absolute;
      top: -8px;
      right: -8px;
      background: #EF4444;
      color: #FFFFFF;
      font-size: 10px;
      font-weight: 700;
      width: 18px;
      height: 18px;
      border-radius: 50%;
      display: flex;
      align-items: center;
      justify-content: center;
    }

    .products-page {
      max-width: 1200px;
      margin: 0 auto;
      padding: 32px 24px;
    }
    .products-hero {
      text-align: center;
      padding: 48px 0 32px;
    }
    .products-hero h1 {
      font-size: 36px;
      font-weight: 800;
      margin-bottom: 12px;
    }
    .products-hero p {
      color: #64748B;
      font-size: 18px;
    }

    .product-filters {
      display: flex;
      gap: 12px;
      margin-bottom: 32px;
      flex-wrap: wrap;
    }
    .filter-btn {
      padding: 8px 20px;
      border-radius: 20px;
      border: 1px solid #E2E8F0;
      background: #FFFFFF;
      color: #64748B;
      font-size: 14px;
      cursor: pointer;
      transition: all 0.2s ease;
    }
    .filter-btn:hover { border-color: #3B82F6; color: #3B82F6; }
    .filter-btn.active {
      background: #3B82F6;
      color: #FFFFFF;
      border-color: #3B82F6;
    }

    .product-grid {
      display: grid;
      grid-template-columns: repeat(auto-fill, minmax(280px, 1fr));
      gap: 24px;
    }

    .product-card {
      background: #FFFFFF;
      border-radius: 12px;
      overflow: hidden;
      border: 1px solid #E2E8F0;
      transition: all 0.2s ease;
      cursor: pointer;
    }
    .product-card:hover {
      box-shadow: 0 4px 12px rgba(0, 0, 0, 0.1);
      transform: translateY(-2px);
    }
    .product-card-image {
      width: 100%;
      height: 200px;
      object-fit: cover;
    }
    .product-card-body { padding: 16px; }
    .product-card-category {
      font-size: 12px;
      font-weight: 600;
      color: #3B82F6;
      text-transform: uppercase;
      letter-spacing: 0.5px;
      margin-bottom: 8px;
    }
    .product-card-title {
      font-size: 16px;
      font-weight: 600;
      margin-bottom: 8px;
    }
    .product-card-price {
      font-size: 20px;
      font-weight: 700;
      color: #1E293B;
    }
    .product-card-price .original-price {
      font-size: 14px;
      color: #94A3B8;
      text-decoration: line-through;
      margin-left: 8px;
      font-weight: 400;
    }
    .product-card-rating {
      display: flex;
      align-items: center;
      gap: 4px;
      margin-top: 8px;
      font-size: 13px;
      color: #64748B;
    }
    .product-card-rating .stars { color: #F59E0B; }

    .site-footer {
      background: #1E293B;
      color: #94A3B8;
      padding: 48px 24px;
      margin-top: 64px;
    }
    .footer-content {
      max-width: 1200px;
      margin: 0 auto;
      display: flex;
      justify-content: space-between;
      flex-wrap: wrap;
      gap: 32px;
    }
    .footer-section h4 {
      color: #FFFFFF;
      margin-bottom: 16px;
      font-size: 14px;
      text-transform: uppercase;
      letter-spacing: 0.5px;
    }
    .footer-section a {
      display: block;
      color: #94A3B8;
      text-decoration: none;
      font-size: 14px;
      margin-bottom: 8px;
      transition: color 0.2s ease;
    }
    .footer-section a:hover { color: #FFFFFF; }

    @media (max-width: 768px) {
      .header-nav { display: none; }
      .products-hero h1 { font-size: 28px; }
      .product-grid { grid-template-columns: repeat(auto-fill, minmax(240px, 1fr)); }
      .footer-content { flex-direction: column; }
    }
  </style>
</head>
<body>
  <header class="site-header">
    <a href="/" class="logo">ShopStore</a>
    <nav class="header-nav">
      <a href="/products">Products</a>
      <a href="/categories">Categories</a>
      <a href="/deals">Deals</a>
      <a href="/about">About</a>
    </nav>
    <div class="header-actions">
      <button class="btn-cart" aria-label="Shopping cart">
        🛒
        <span class="cart-count" id="cart-count">3</span>
      </button>
    </div>
  </header>

  <main class="products-page">
    <section class="products-hero">
      <h1>Our Products</h1>
      <p>Discover our curated collection of premium items</p>
    </section>

    <div class="product-filters">
      <button class="filter-btn active" data-category="all">All</button>
      <button class="filter-btn" data-category="electronics">Electronics</button>
      <button class="filter-btn" data-category="clothing">Clothing</button>
      <button class="filter-btn" data-category="home">Home & Kitchen</button>
      <button class="filter-btn" data-category="sports">Sports</button>
    </div>

    <div class="product-grid" id="product-grid">
      <div class="product-card">
        <img class="product-card-image" src="https://example.com/headphones.jpg" alt="Wireless Headphones">
        <div class="product-card-body">
          <div class="product-card-category">Electronics</div>
          <h3 class="product-card-title">Wireless Headphones Pro</h3>
          <div class="product-card-price">
            $79.99
            <span class="original-price">$129.99</span>
          </div>
          <div class="product-card-rating">
            <span class="stars">★★★★</span>☆ (128)
          </div>
        </div>
      </div>

      <div class="product-card">
        <img class="product-card-image" src="https://example.com/jacket.jpg" alt="Winter Jacket">
        <div class="product-card-body">
          <div class="product-card-category">Clothing</div>
          <h3 class="product-card-title">Premium Winter Jacket</h3>
          <div class="product-card-price">$149.99</div>
          <div class="product-card-rating">
            <span class="stars">★★★★★</span> (87)
          </div>
        </div>
      </div>

      <div class="product-card">
        <img class="product-card-image" src="https://example.com/coffeemaker.jpg" alt="Coffee Maker">
        <div class="product-card-body">
          <div class="product-card-category">Home & Kitchen</div>
          <h3 class="product-card-title">Smart Coffee Maker</h3>
          <div class="product-card-price">
            $59.99
            <span class="original-price">$89.99</span>
          </div>
          <div class="product-card-rating">
            <span class="stars">★★★★</span>☆ (256)
          </div>
        </div>
      </div>

      <div class="product-card">
        <img class="product-card-image" src="https://example.com/yogamat.jpg" alt="Yoga Mat">
        <div class="product-card-body">
          <div class="product-card-category">Sports</div>
          <h3 class="product-card-title">Eco Yoga Mat</h3>
          <div class="product-card-price">$34.99</div>
          <div class="product-card-rating">
            <span class="stars">★★★★★</span> (312)
          </div>
        </div>
      </div>
    </div>
  </main>

  <footer class="site-footer">
    <div class="footer-content">
      <div class="footer-section">
        <h4>Shop</h4>
        <a href="/products">All Products</a>
        <a href="/new">New Arrivals</a>
        <a href="/deals">Deals</a>
        <a href="/bestsellers">Best Sellers</a>
      </div>
      <div class="footer-section">
        <h4>Support</h4>
        <a href="/help">Help Center</a>
        <a href="/shipping">Shipping</a>
        <a href="/returns">Returns</a>
        <a href="/contact">Contact Us</a>
      </div>
      <div class="footer-section">
        <h4>Company</h4>
        <a href="/about">About Us</a>
        <a href="/careers">Careers</a>
        <a href="/press">Press</a>
        <a href="/blog">Blog</a>
      </div>
    </div>
  </footer>

  <script>
    // Filter products by category
    document.querySelectorAll('.filter-btn').forEach(btn => {
      btn.addEventListener('click', () => {
        document.querySelectorAll('.filter-btn').forEach(b => b.classList.remove('active'));
        btn.classList.add('active');
        const category = btn.dataset.category;
        document.querySelectorAll('.product-card').forEach(card => {
          const cardCategory = card.querySelector('.product-card-category').textContent.toLowerCase();
          if (category === 'all' || cardCategory === category.toLowerCase()) {
            card.style.display = '';
          } else {
            card.style.display = 'none';
          }
        });
      });
    });

    // Update cart count (simulated)
    function updateCartCount() {
      const count = parseInt(document.getElementById('cart-count').textContent);
      document.getElementById('cart-count').textContent = count + 1;
    }
  </script>
</body>
</html>
```

### Step 1: Parse HTML Structure

```
Document
├── header.site-header
│   ├── a.logo (single) -> "ShopStore"
│   ├── nav.header-nav
│   │   └── a (x4, repeated) -> Nav items
│   └── div.header-actions
│       └── button.btn-cart (single) -> Cart with badge
├── main.products-page
│   ├── section.products-hero (single) -> Title + subtitle
│   ├── div.product-filters
│   │   └── button.filter-btn (x5, repeated) -> Filter buttons
│   └── div.product-grid
│       └── div.product-card (x4, repeated) -> Product cards
│           ├── img.product-card-image (single per card)
│           └── div.product-card-body
│               ├── div.product-card-category
│               ├── h3.product-card-title
│               ├── div.product-card-price (+ .original-price, optional)
│               └── div.product-card-rating
└── footer.site-footer
    └── div.footer-content
        └── div.footer-section (x3, repeated) -> Footer link groups
            └── h4 + a (x4, repeated per section)
```

### Step 2: Extract CSS

Key extracted styles per component:

**ProductCard**:
- `.product-card`: `background: #FFFFFF; border-radius: 12px; overflow: hidden; border: 1px solid #E2E8F0; transition: all 0.2s ease; cursor: pointer;`
- `.product-card:hover`: `box-shadow: 0 4px 12px rgba(0,0,0,0.1); transform: translateY(-2px);`
- `.product-card-image`: `width: 100%; height: 200px; object-fit: cover;`
- `.product-card-body`: `padding: 16px;`
- `.product-card-category`: `font-size: 12px; font-weight: 600; color: #3B82F6; text-transform: uppercase; letter-spacing: 0.5px; margin-bottom: 8px;`
- `.product-card-title`: `font-size: 16px; font-weight: 600; margin-bottom: 8px;`
- `.product-card-price`: `font-size: 20px; font-weight: 700; color: #1E293B;`
- `.original-price`: `font-size: 14px; color: #94A3B8; text-decoration: line-through; margin-left: 8px; font-weight: 400;`
- `.product-card-rating`: `display: flex; align-items: center; gap: 4px; margin-top: 8px; font-size: 13px; color: #64748B;`
- `.stars`: `color: #F59E0B;`

### Step 3: Extract JavaScript

```
[JS-001] Filter buttons click handler
  Trigger: click on .filter-btn
  Behavior:
    1. Remove 'active' class from all .filter-btn elements
    2. Add 'active' class to clicked button
    3. Read data-category attribute
    4. Show/hide .product-card elements based on category match
  Affects: .filter-btn (class), .product-card (display)
  State: active_category (string, derived from DOM)
  Leptos equivalent: WriteSignal<String> for active filter, Show/Fallback or class binding

[JS-002] updateCartCount
  Trigger: called programmatically (e.g., after add-to-cart)
  Behavior: Increments cart count badge by 1
  Affects: #cart-count text content
  State: cart_count (number)
  Leptos equivalent: WriteSignal<i32> + view text binding
```

### Step 4: Component Decomposition

```
Page
├── SiteHeader (single) -> SiteHeaderComponent
│   ├── Logo (single) -> LogoComponent
│   ├── HeaderNav (single) -> HeaderNavComponent
│   │   └── NavLink (repeated) -> NavLinkComponent
│   └── CartButton (single) -> CartButtonComponent
├── ProductsPage (single) -> wrapper with slot
│   ├── ProductsHero (single) -> HeroSectionComponent
│   ├── ProductFilters (single) -> ProductFiltersComponent
│   │   └── FilterButton (repeated) -> FilterButtonComponent
│   └── ProductGrid (single) -> ProductGridComponent
│       └── ProductCard (repeated) -> ProductCardComponent
└── SiteFooter (single) -> SiteFooterComponent
    └── FooterSection (repeated) -> FooterSectionComponent
        └── FooterLink (repeated) -> FooterLinkComponent
```

### Step 5: Component AST — ProductCard

```
Component: ProductCard
  Tag: <div>
  Root class: product-card
  Props:
    - image_url: String
    - image_alt: String
    - category: String
    - title: String
    - price: String
    - original_price: Option<String>
    - rating_stars: u8  (0-5)
    - rating_count: u32
  Children:
    - img.product-card-image (single)
    - div.product-card-body (single)
      - div.product-card-category (single)
      - h3.product-card-title (single)
      - div.product-card-price (single, optional .original-price)
      - div.product-card-rating (single)
  Events: click -> navigate to product detail (href not in original)
  CSS:
    - base: background:#FFFFFF, border-radius:12px, border:1px solid #E2E8F0, transition:all 0.2s ease, cursor:pointer
    - hover: box-shadow:0 4px 12px rgba(0,0,0,0.1), transform:translateY(-2px)
  Slot: (none — fully data-driven)
  Builder overrides: class, style, on_click
```

### Step 6: Generated Leptos Code — ProductCard

```rust
use leptos::*;

#[derive(Clone, Debug, PartialEq)]
pub struct ProductCardProps {
    pub image_url: String,
    pub image_alt: String,
    pub category: String,
    pub title: String,
    pub price: String,
    pub original_price: Option<String>,
    pub rating_stars: u8,
    pub rating_count: u32,
}

pub trait ProductCardData {
    fn to_product_card_props(&self) -> ProductCardProps;
}

#[component]
pub fn ProductCard(props: ProductCardProps) -> impl IntoView {
    ProductCardBuilder::new(props).build()
}

pub struct ProductCardBuilder {
    props: ProductCardProps,
    class: String,
    style: String,
    on_click: Option<Callback<ev::MouseEvent>>,
}

impl ProductCardBuilder {
    pub fn new(props: ProductCardProps) -> Self {
        Self {
            props,
            class: String::from("product-card"),
            style: String::new(),
            on_click: None,
        }
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    pub fn style(mut self, style: impl Into<String>) -> Self {
        self.style = style.into();
        self
    }

    pub fn on_click(mut self, f: impl Fn(ev::MouseEvent) + 'static) -> Self {
        self.on_click = Some(Callback::new(Box::new(f)));
        self
    }

    pub fn build(self) -> impl IntoView {
        let ProductCardProps {
            image_url,
            image_alt,
            category,
            title,
            price,
            original_price,
            rating_stars,
            rating_count,
        } = self.props;

        let stars_filled = "★".repeat(rating_stars as usize);
        let stars_empty = "☆".repeat((5 - rating_stars) as usize);
        let stars_text = format!("{}{}", stars_filled, stars_empty);

        view! {
            <div
                class=self.class
                style=self.style
                on:click=move |e| {
                    if let Some(ref cb) = self.on_click {
                        cb.call(e);
                    }
                }
            >
                <img
                    class="product-card-image"
                    src=image_url
                    alt=image_alt
                    loading="lazy"
                />
                <div class="product-card-body">
                    <div class="product-card-category">{category}</div>
                    <h3 class="product-card-title">{title}</h3>
                    <div class="product-card-price">
                        {price}
                        {
                            original_price.map(|op| {
                                view! {
                                    <span class="original-price">{op}</span>
                                }
                            })
                        }
                    </div>
                    <div class="product-card-rating">
                        <span class="stars">{stars_text}</span>
                        <span class="rating-count">
                            " (" {rating_count} ")"
                        </span>
                    </div>
                </div>
            </div>
        }
    }
}
```

### Step 7: JavaScript Translation Map

```
JS Function/Handler         | Behavior                            | Suggested Leptos Equivalent
----------------------------|-------------------------------------|------------------------------------------
filter-btn click handler    | Toggle active filter, show/hide     | WriteSignal<String> for active_category
                            | cards by category                   | + class:active=signal + Show on each card
updateCartCount()           | Increment cart badge count          | WriteSignal<i32> (cart_count)
                            |                                     | + text node binding
```

### Additional Generated Components

**FilterButton** — handles active state via signal:

```rust
#[derive(Clone, Debug)]
pub struct FilterButtonProps {
    pub label: String,
    pub category: String,
    pub active: bool,
    pub on_click: Callback<String>,
}

pub struct FilterButtonBuilder {
    props: FilterButtonProps,
    class: String,
}

impl FilterButtonBuilder {
    pub fn new(props: FilterButtonProps) -> Self {
        Self {
            props,
            class: String::from("filter-btn"),
        }
    }

    pub fn class(mut self, class: impl Into<String>) -> Self {
        self.class = class.into();
        self
    }

    pub fn build(self) -> impl IntoView {
        let FilterButtonProps {
            label,
            category,
            active,
            on_click,
        } = self.props;

        let class_value = if active {
            format!("{} active", self.class)
        } else {
            self.class
        };

        let cat = category.clone();

        view! {
            <button
                class=class_value
                on:click=move |_| on_click.call(cat.clone())
            >
                {label}
            </button>
        }
    }
}
```

**ProductGrid** — renders filtered product cards:

```rust
#[component]
pub fn ProductGrid(
    products: Vec<ProductCardProps>,
    active_category: ReadSignal<String>,
) -> impl IntoView {
    let filtered_products = Memo::new(move |_| {
        let cat = active_category.get();
        products
            .iter()
            .filter(|p| cat == "all" || p.category.to_lowercase() == cat)
            .cloned()
            .collect::<Vec<_>>()
    });

    view! {
        <div class="product-grid">
            <For
                each=move || filtered_products.get()
                key=|p| p.title.clone()
                let:product
            >
                <ProductCard props=product />
            </For>
        </div>
    }
}
```
