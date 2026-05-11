# Design Spec Ingestion Pipeline

Reference for converting design specifications into Leptos v0.8.x components.

---

## Supported Formats

| Format | Source | Parser Strategy |
|---|---|---|
| **JSON** | Figma export, design tokens, hand-written specs | `serde_json` deserialize into typed structs |
| **AST** | Abstract Syntax Tree representations (Figma nodes, etc.) | Recursive tree traversal with type matching |
| **Markdown** | Text-based design specs, PRDs | Regex + section parsing |
| **CSS/SCSS** | Style specifications, component libraries | CSS property extraction per selector |

---

## Pipeline Overview

```
1. Parse specification format
       │
2. Extract design tokens (colors, typography, spacing, shadows, borders, radii)
       │
3. Extract component definitions (elements, properties, states, variants)
       │
4. Map design tokens to CSS / Leptos attributes
       │
5. Generate component AST
       │
6. Generate Leptos code with builder pattern
```

---

## Design Token Extraction

### Token Categories

| Token Category | Examples | Leptos Mapping |
|---|---|---|
| Colors | `primary: "#3B82F6"`, `surface: "#FFFFFF"`, `text: "#1E293B"` | Inline style or CSS class |
| Typography | `font-family: "Inter"`, `font-size: "16px"`, `line-height: "1.5"` | `style` attribute on elements |
| Spacing | `padding: "16px"`, `gap: "8px"`, `margin: "24px"` | `style` or CSS class |
| Borders | `border: "1px solid #E2E8F0"`, `radius: "8px"` | `style` attribute |
| Shadows | `box-shadow: "0 1px 3px rgba(0,0,0,0.1)"` | `style` attribute |
| Transitions | `transition: "all 0.2s ease"` | `style` attribute |
| Breakpoints | `sm: "640px"`, `md: "768px"`, `lg: "1024px"` | `@media` in `<style>` blocks or Tailwind |
| Z-index | `z-index: "100"` | `style` attribute |

### Token Rust Types

```rust
#[derive(Clone, Debug, Deserialize)]
pub struct DesignTokens {
    pub colors: HashMap<String, String>,
    pub typography: TypographyTokens,
    pub spacing: SpacingTokens,
    pub borders: BorderTokens,
    pub shadows: HashMap<String, String>,
    pub transitions: HashMap<String, String>,
    pub breakpoints: HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TypographyTokens {
    pub font_family: Option<String>,
    pub sizes: HashMap<String, String>,
    pub weights: HashMap<String, String>,
    pub line_heights: HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SpacingTokens {
    pub padding: HashMap<String, String>,
    pub margin: HashMap<String, String>,
    pub gap: HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct BorderTokens {
    pub widths: HashMap<String, String>,
    pub radii: HashMap<String, String>,
    pub colors: HashMap<String, String>,
}
```

---

## JSON Spec Format

### Input Structure

```json
{
  "tokens": {
    "colors": {
      "primary": "#3B82F6",
      "primary-dark": "#2563EB",
      "secondary": "#10B981",
      "secondary-dark": "#059669",
      "surface": "#FFFFFF",
      "surface-alt": "#F8FAFC",
      "text": "#1E293B",
      "text-muted": "#64748B",
      "border": "#E2E8F0",
      "danger": "#EF4444",
      "warning": "#F59E0B"
    },
    "typography": {
      "font-family": "Inter, system-ui, sans-serif",
      "heading": { "size": "24px", "weight": "700", "line-height": "1.3" },
      "subheading": { "size": "18px", "weight": "600", "line-height": "1.4" },
      "body": { "size": "16px", "weight": "400", "line-height": "1.5" },
      "caption": { "size": "12px", "weight": "500", "line-height": "1.4" }
    },
    "spacing": {
      "xs": "4px", "sm": "8px", "md": "16px", "lg": "24px", "xl": "32px", "2xl": "48px"
    },
    "borders": {
      "radius-sm": "4px", "radius-md": "8px", "radius-lg": "12px", "radius-full": "9999px"
    },
    "shadows": {
      "sm": "0 1px 2px rgba(0,0,0,0.05)",
      "md": "0 4px 6px rgba(0,0,0,0.1)",
      "lg": "0 10px 15px rgba(0,0,0,0.1)"
    },
    "transitions": {
      "fast": "all 0.15s ease",
      "normal": "all 0.2s ease",
      "slow": "all 0.3s ease"
    }
  },
  "components": [
    {
      "name": "Button",
      "tag": "button",
      "description": "A clickable button with multiple variants and sizes",
      "variants": [
        {
          "name": "primary",
          "styles": {
            "background-color": "#3B82F6",
            "color": "#FFFFFF",
            "border": "none",
            "hover": { "background-color": "#2563EB" },
            "active": { "background-color": "#1D4ED8" }
          }
        },
        {
          "name": "secondary",
          "styles": {
            "background-color": "#10B981",
            "color": "#FFFFFF",
            "border": "none",
            "hover": { "background-color": "#059669" },
            "active": { "background-color": "#047857" }
          }
        },
        {
          "name": "outline",
          "styles": {
            "background-color": "transparent",
            "color": "#3B82F6",
            "border": "1px solid #3B82F6",
            "hover": { "background-color": "#3B82F6", "color": "#FFFFFF" },
            "active": { "background-color": "#2563EB" }
          }
        },
        {
          "name": "ghost",
          "styles": {
            "background-color": "transparent",
            "color": "#64748B",
            "border": "none",
            "hover": { "background-color": "#F1F5F9", "color": "#1E293B" },
            "active": { "background-color": "#E2E8F0" }
          }
        }
      ],
      "sizes": [
        {
          "name": "sm",
          "styles": {
            "padding": "6px 12px",
            "font-size": "13px",
            "border-radius": "6px",
            "height": "32px"
          }
        },
        {
          "name": "md",
          "styles": {
            "padding": "8px 16px",
            "font-size": "14px",
            "border-radius": "8px",
            "height": "40px"
          }
        },
        {
          "name": "lg",
          "styles": {
            "padding": "12px 24px",
            "font-size": "16px",
            "border-radius": "8px",
            "height": "48px"
          }
        }
      ],
      "states": {
        "disabled": {
          "opacity": "0.5",
          "cursor": "not-allowed",
          "pointer-events": "none"
        }
      },
      "props": [
        { "name": "label", "type": "String", "required": true },
        { "name": "icon_left", "type": "Option<View>", "required": false },
        { "name": "icon_right", "type": "Option<View>", "required": false },
        { "name": "loading", "type": "bool", "required": false, "default": false },
        { "name": "disabled", "type": "bool", "required": false, "default": false },
        { "name": "href", "type": "Option<String>", "required": false }
      ],
      "base_styles": {
        "display": "inline-flex",
        "align-items": "center",
        "justify-content": "center",
        "gap": "8px",
        "font-weight": "500",
        "cursor": "pointer",
        "transition": "all 0.2s ease",
        "font-family": "Inter, system-ui, sans-serif"
      }
    },
    {
      "name": "Card",
      "tag": "div",
      "description": "A container card with optional header, body, and footer",
      "variants": [
        {
          "name": "default",
          "styles": {
            "background-color": "#FFFFFF",
            "border": "1px solid #E2E8F0",
            "border-radius": "12px",
            "box-shadow": "0 1px 2px rgba(0,0,0,0.05)",
            "hover": { "box-shadow": "0 4px 6px rgba(0,0,0,0.1)", "transform": "translateY(-2px)" }
          }
        },
        {
          "name": "borderless",
          "styles": {
            "background-color": "#FFFFFF",
            "border": "none",
            "border-radius": "12px",
            "box-shadow": "0 1px 2px rgba(0,0,0,0.05)",
            "hover": { "box-shadow": "0 4px 6px rgba(0,0,0,0.1)" }
          }
        }
      ],
      "props": [
        { "name": "header", "type": "Option<View>", "required": false },
        { "name": "children", "type": "Children", "required": true },
        { "name": "footer", "type": "Option<View>", "required": false },
        { "name": "padding", "type": "Option<String>", "required": false, "default": "24px" },
        { "name": "clickable", "type": "bool", "required": false, "default": false }
      ],
      "slots": ["header", "default", "footer"],
      "base_styles": {
        "overflow": "hidden",
        "transition": "all 0.2s ease"
      }
    }
  ]
}
```

### Rust Parser for JSON Specs

```rust
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize)]
pub struct DesignSpec {
    pub tokens: DesignTokens,
    pub components: Vec<ComponentSpec>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct ComponentSpec {
    pub name: String,
    pub tag: String,
    pub description: String,
    pub variants: Vec<VariantSpec>,
    pub sizes: Option<Vec<SizeSpec>>,
    pub states: Option<HashMap<String, HashMap<String, String>>>,
    pub props: Vec<PropSpec>,
    pub slots: Option<Vec<String>>,
    pub base_styles: HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct VariantSpec {
    pub name: String,
    pub styles: HashMap<String, String>,
    pub hover: Option<HashMap<String, String>>,
    pub active: Option<HashMap<String, String>>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct SizeSpec {
    pub name: String,
    pub styles: HashMap<String, String>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct PropSpec {
    pub name: String,
    #[serde(rename = "type")]
    pub prop_type: String,
    pub required: bool,
    pub default: Option<serde_json::Value>,
}

pub fn parse_json_spec(json_str: &str) -> Result<DesignSpec, serde_json::Error> {
    serde_json::from_str(json_str)
}
```

---

## AST Spec Format

### Input Structure

An AST representation maps a UI component tree as nested nodes:

```json
{
  "type": "Page",
  "children": [
    {
      "type": "Header",
      "styles": {
        "position": "sticky",
        "top": "0",
        "background": "#FFFFFF",
        "borderBottom": "1px solid #E2E8F0",
        "padding": "16px 24px"
      },
      "children": [
        {
          "type": "Text",
          "content": "ShopStore",
          "styles": { "fontSize": "20px", "fontWeight": "700", "color": "#3B82F6" }
        },
        {
          "type": "Nav",
          "styles": { "display": "flex", "gap": "24px" },
          "children": [
            {
              "type": "Link",
              "content": "Products",
              "props": { "href": "/products" }
            },
            {
              "type": "Link",
              "content": "Categories",
              "props": { "href": "/categories" }
            }
          ]
        }
      ]
    },
    {
      "type": "Component",
      "name": "ProductCard",
      "repeated": true,
      "props": {
        "image_url": { "type": "String", "default": "https://placehold.co/280x200/E2E8F0/64748B?text=Product" },
        "category": { "type": "String" },
        "title": { "type": "String" },
        "price": { "type": "String" }
      }
    }
  ]
}
```

### AST-to-Leptos Mapping Rules

| AST Node Type | Leptos Equivalent |
|---|---|
| `Page` | Top-level `<App />` or route component |
| `Header` | `<header>` element |
| `Nav` | `<nav>` element |
| `Link` | `<a>` element |
| `Text` | Text node or `<span>` |
| `Button` | `<button>` element |
| `Image` | `<img>` element |
| `Container` | `<div>` element |
| `Component` | `#[component]` function |
| `Slot` | `Children` prop |

### AST Parser

```rust
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "type")]
pub enum AstNode {
    Page { children: Vec<AstNode> },
    Header { styles: HashMap<String, String>, children: Vec<AstNode> },
    Nav { styles: HashMap<String, String>, children: Vec<AstNode> },
    Text { content: String, styles: Option<HashMap<String, String>> },
    Link { content: String, props: HashMap<String, String> },
    Button { content: String, styles: Option<HashMap<String, String>>, props: Option<HashMap<String, String>> },
    Image { styles: Option<HashMap<String, String>>, props: HashMap<String, String> },
    Container { styles: Option<HashMap<String, String>>, children: Vec<AstNode> },
    Component {
        name: String,
        repeated: Option<bool>,
        props: HashMap<String, PropDefinition>,
        children: Option<Vec<AstNode>>,
    },
    Slot { name: String },
}

#[derive(Clone, Debug, Deserialize)]
pub struct PropDefinition {
    #[serde(rename = "type")]
    pub prop_type: String,
    pub default: Option<serde_json::Value>,
}

pub fn parse_ast_spec(json_str: &str) -> Result<Vec<AstNode>, serde_json::Error> {
    serde_json::from_str(json_str)
}
```

---

## Markdown Spec Format

### Input Example

```markdown
# Design System Spec

## Tokens

### Colors
- Primary: #3B82F6 (blue-500)
- Primary Dark: #2563EB (blue-600)
- Secondary: #10B981 (green-500)
- Surface: #FFFFFF
- Text: #1E293B
- Text Muted: #64748B
- Border: #E2E8F0

### Typography
- Font Family: Inter, system-ui, sans-serif
- Heading: 24px / 700 weight / 1.3 line-height
- Body: 16px / 400 weight / 1.5 line-height
- Caption: 12px / 500 weight / 1.4 line-height

### Spacing
- xs: 4px, sm: 8px, md: 16px, lg: 24px, xl: 32px

### Borders
- Radius: sm=4px, md=8px, lg=12px, full=9999px

## Components

### Button Component
- **Variants:**
  - primary (blue bg #3B82F6, white text)
  - secondary (green bg #10B981, white text)
  - outline (transparent bg, blue border #3B82F6, blue text)
  - ghost (transparent bg, muted text #64748B)
- **Sizes:**
  - sm: height 32px, padding 6px 12px, font-size 13px, radius 6px
  - md: height 40px, padding 8px 16px, font-size 14px, radius 8px
  - lg: height 48px, padding 12px 24px, font-size 16px, radius 8px
- **States:**
  - default: as defined per variant
  - hover: darker shade (primary->#2563EB, secondary->#059669, outline->blue bg fill, ghost->#F1F5F9 bg)
  - disabled: opacity 0.5, cursor not-allowed
- **Props:**
  - label (string, required) — button text
  - icon_left (optional view) — icon before text
  - icon_right (optional view) — icon after text
  - loading (boolean, default false) — shows spinner, disables interaction
  - disabled (boolean, default false)
  - href (optional string) — renders as <a> if present
- **Base styles:** display inline-flex, align-items center, justify-content center, gap 8px, font-weight 500, cursor pointer, transition all 0.2s ease

### Card Component
- **Variants:**
  - default: white bg, 1px solid #E2E8F0 border, 12px radius, subtle shadow
  - borderless: white bg, no border, 12px radius, subtle shadow
- **Props:**
  - header (optional view) — card header section
  - children (required) — card body content
  - footer (optional view) — card footer section
  - padding (string, default "24px") — inner padding
  - clickable (boolean, default false) — enables hover lift effect and cursor
- **Slots:** header, default (children), footer
- **Base styles:** overflow hidden, transition all 0.2s ease
- **Hover (clickable):** box-shadow 0 4px 6px rgba(0,0,0,0.1), transform translateY(-2px)
```

### Markdown Parser Strategy

```
1. Split into sections by ## headers
2. Parse ## Tokens -> DesignTokens struct
3. Parse ## Components -> Vec<ComponentSpec>
4. For each component:
   a. Parse **Variants:** list -> Vec<VariantSpec>
   b. Parse **Sizes:** list -> Vec<SizeSpec>
   c. Parse **States:** list -> HashMap<String, StateStyles>
   d. Parse **Props:** list -> Vec<PropSpec>
   e. Parse **Slots:** list -> Vec<String>
   f. Parse **Base styles:** -> HashMap<String, String>
   g. Parse **Hover:** -> HashMap<String, String>
```

### Markdown Parser Implementation

```rust
use regex::Regex;

pub fn parse_markdown_spec(md: &str) -> DesignSpec {
    let mut tokens = DesignTokens::default();
    let mut components: Vec<ComponentSpec> = Vec::new();

    let mut current_section = String::new();
    let mut current_component: Option<ComponentSpec> = None;
    let mut current_sub_section = String::new();

    for line in md.lines() {
        let trimmed = line.trim();

        if let Some(caps) = Regex::new(r"^# (.+)").unwrap().captures(trimmed) {
            current_section = caps[1].to_string();
            current_component = None;
            continue;
        }

        if let Some(caps) = Regex::new(r"^### (.+)").unwrap().captures(trimmed) {
            current_sub_section = caps[1].to_string();
            continue;
        }

        if let Some(caps) = Regex::new(r"^## (.+) Component$").unwrap().captures(trimmed) {
            if let Some(comp) = current_component.take() {
                components.push(comp);
            }
            current_component = Some(ComponentSpec {
                name: caps[1].to_string(),
                tag: "div".to_string(),
                description: String::new(),
                variants: Vec::new(),
                sizes: None,
                states: None,
                props: Vec::new(),
                slots: None,
                base_styles: HashMap::new(),
            });
            continue;
        }

        if let Some(caps) = Regex::new(r"^\*\*(\w+):\*\*\s+(.+)").unwrap().captures(trimmed) {
            let key = &caps[1];
            let value = &caps[2];

            if let Some(ref mut comp) = current_component {
                match key.as_str() {
                    "Variants" => { /* parse variant list */ }
                    "Sizes" => { /* parse size list */ }
                    "States" => { /* parse state list */ }
                    "Props" => { /* parse props list */ }
                    "Slots" => { /* parse slots list */ }
                    "Base styles" => { /* parse style map */ }
                    "Hover" => { /* parse hover styles */ }
                    _ => {}
                }
            }
        }
    }

    if let Some(comp) = current_component {
        components.push(comp);
    }

    DesignSpec { tokens, components }
}
```

---

## Generating Components from Specs

### Token-to-Style Mapping

Design tokens are applied in one of three ways:

1. **CSS custom properties** — Injected via a `<style>` block in the app root
2. **Inline styles** — Applied via builder `.style()` method
3. **CSS classes** — Generated per component variant/size/state

### CSS Custom Properties Approach

```rust
#[component]
pub fn DesignSystemProvider(children: Children) -> impl IntoView {
    view! {
        <style>
            {r#"
            :root {
                --color-primary: #3B82F6;
                --color-primary-dark: #2563EB;
                --color-secondary: #10B981;
                --color-surface: #FFFFFF;
                --color-text: #1E293B;
                --color-text-muted: #64748B;
                --color-border: #E2E8F0;
                --radius-sm: 4px;
                --radius-md: 8px;
                --radius-lg: 12px;
                --radius-full: 9999px;
                --shadow-sm: 0 1px 2px rgba(0,0,0,0.05);
                --shadow-md: 0 4px 6px rgba(0,0,0,0.1);
                --shadow-lg: 0 10px 15px rgba(0,0,0,0.1);
                --transition-fast: all 0.15s ease;
                --transition-normal: all 0.2s ease;
                --spacing-xs: 4px;
                --spacing-sm: 8px;
                --spacing-md: 16px;
                --spacing-lg: 24px;
                --spacing-xl: 32px;
            }
            "#}
        </style>
        {children()}
    }
}
```

### Variant-to-Enum Mapping

```rust
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Secondary,
    Outline,
    Ghost,
}

impl ButtonVariant {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Primary => "button-primary",
            Self::Secondary => "button-secondary",
            Self::Outline => "button-outline",
            Self::Ghost => "button-ghost",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

impl ButtonSize {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Sm => "button-sm",
            Self::Md => "button-md",
            Self::Lg => "button-lg",
        }
    }
}
```

---

## Complete Example: JSON Spec to Leptos Components

### Input Spec

```json
{
  "tokens": {
    "colors": {
      "primary": "#3B82F6",
      "primary-dark": "#2563EB",
      "primary-darker": "#1D4ED8",
      "secondary": "#10B981",
      "secondary-dark": "#059669",
      "surface": "#FFFFFF",
      "surface-hover": "#F1F5F9",
      "text": "#1E293B",
      "text-muted": "#64748B",
      "border": "#E2E8F0"
    }
  },
  "components": [
    {
      "name": "Button",
      "tag": "button",
      "variants": [
        {
          "name": "primary",
          "styles": {
            "background-color": "#3B82F6",
            "color": "#FFFFFF",
            "border": "none"
          },
          "hover": { "background-color": "#2563EB" },
          "active": { "background-color": "#1D4ED8" }
        },
        {
          "name": "outline",
          "styles": {
            "background-color": "transparent",
            "color": "#3B82F6",
            "border": "1px solid #3B82F6"
          },
          "hover": { "background-color": "#3B82F6", "color": "#FFFFFF" },
          "active": { "background-color": "#2563EB" }
        }
      ],
      "sizes": [
        { "name": "sm", "styles": { "padding": "6px 12px", "font-size": "13px", "height": "32px", "border-radius": "6px" } },
        { "name": "md", "styles": { "padding": "8px 16px", "font-size": "14px", "height": "40px", "border-radius": "8px" } },
        { "name": "lg", "styles": { "padding": "12px 24px", "font-size": "16px", "height": "48px", "border-radius": "8px" } }
      ],
      "props": [
        { "name": "label", "type": "String", "required": true },
        { "name": "disabled", "type": "bool", "required": false, "default": false },
        { "name": "loading", "type": "bool", "required": false, "default": false },
        { "name": "href", "type": "Option<String>", "required": false }
      ],
      "base_styles": {
        "display": "inline-flex",
        "align-items": "center",
        "justify-content": "center",
        "gap": "8px",
        "font-weight": "500",
        "cursor": "pointer",
        "transition": "all 0.2s ease",
        "font-family": "Inter, system-ui, sans-serif"
      }
    },
    {
      "name": "Card",
      "tag": "div",
      "variants": [
        {
          "name": "default",
          "styles": {
            "background-color": "#FFFFFF",
            "border": "1px solid #E2E8F0",
            "border-radius": "12px",
            "box-shadow": "0 1px 2px rgba(0,0,0,0.05)"
          },
          "hover": { "box-shadow": "0 4px 6px rgba(0,0,0,0.1)", "transform": "translateY(-2px)" }
        }
      ],
      "props": [
        { "name": "header", "type": "Option<View>", "required": false },
        { "name": "children", "type": "Children", "required": true },
        { "name": "footer", "type": "Option<View>", "required": false },
        { "name": "padding", "type": "Option<String>", "required": false, "default": "24px" },
        { "name": "clickable", "type": "bool", "required": false, "default": false }
      ],
      "slots": ["header", "default", "footer"],
      "base_styles": {
        "overflow": "hidden",
        "transition": "all 0.2s ease"
      }
    }
  ]
}
```

### Step 1: Parse

Using `serde_json::from_str` to deserialize into `DesignSpec`.

### Step 2: Extract Tokens

```
Colors:
  primary: #3B82F6, primary-dark: #2563EB, primary-darker: #1D4ED8
  secondary: #10B981, secondary-dark: #059669
  surface: #FFFFFF, surface-hover: #F1F5F9
  text: #1E293B, text-muted: #64748B
  border: #E2E8F0
```

### Step 3: Extract Component Definitions

**Button:**
- 2 variants: primary, outline
- 3 sizes: sm, md, lg
- 4 props: label, disabled, loading, href
- Base styles: inline-flex, centered, gap 8px, weight 500, cursor pointer, transition 0.2s

**Card:**
- 1 variant: default
- 3 slots: header, default, footer
- 4 props: header, children, footer, padding, clickable
- Base styles: overflow hidden, transition 0.2s

### Step 4: Map Tokens to Styles

```
Button.primary -> background:#3B82F6, color:#FFFFFF, border:none
Button.primary:hover -> background:#2563EB
Button.primary:active -> background:#1D4ED8
Button.outline -> background:transparent, color:#3B82F6, border:1px solid #3B82F6
Button.outline:hover -> background:#3B82F6, color:#FFFFFF
Button.sm -> padding:6px 12px, font-size:13px, height:32px, border-radius:6px
Button.md -> padding:8px 16px, font-size:14px, height:40px, border-radius:8px
Button.lg -> padding:12px 24px, font-size:16px, height:48px, border-radius:8px
Card.default -> background:#FFFFFF, border:1px solid #E2E8F0, border-radius:12px, box-shadow:0 1px 2px rgba(0,0,0,0.05)
Card.default:hover -> box-shadow:0 4px 6px rgba(0,0,0,0.1), transform:translateY(-2px)
```

### Step 5: Generate Component AST

```
Component: Button
  Tag: <button> (or <a> if href present)
  Variants: Primary, Outline
  Sizes: Sm, Md, Lg
  Props:
    - label: String (required)
    - disabled: bool (default false)
    - loading: bool (default false)
    - href: Option<String>
  Slots: icon_left, default (label), icon_right
  Events: click (disabled when disabled or loading)
  Base styles: display inline-flex, align-items center, justify-content center,
               gap 8px, font-weight 500, cursor pointer, transition all 0.2s ease,
               font-family Inter, system-ui, sans-serif
  Disabled styles: opacity 0.5, cursor not-allowed, pointer-events none
  Loading behavior: show spinner SVG, disable click

Component: Card
  Tag: <div>
  Variants: Default
  Props:
    - header: Option<View>
    - children: ChildrenFn (slot)
    - footer: Option<View>
    - padding: String (default "24px")
    - clickable: bool (default false)
  Slots: header, default (children), footer
  Base styles: overflow hidden, transition all 0.2s ease
  Clickable hover: box-shadow 0 4px 6px rgba(0,0,0,0.1), transform translateY(-2px)
```

### Step 6: Generated Leptos Code

#### Button Component

```rust
use leptos::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonVariant {
    #[default]
    Primary,
    Outline,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum ButtonSize {
    Sm,
    #[default]
    Md,
    Lg,
}

#[derive(Clone, Debug)]
pub struct ButtonProps {
    pub label: String,
    pub variant: ButtonVariant,
    pub size: ButtonSize,
    pub disabled: bool,
    pub loading: bool,
    pub href: Option<String>,
    pub icon_left: Option<View>,
    pub icon_right: Option<View>,
}

#[component]
pub fn Button(props: ButtonProps) -> impl IntoView {
    ButtonBuilder::new(props).build()
}

pub struct ButtonBuilder {
    props: ButtonProps,
    class: String,
    style: String,
    on_click: Option<Callback<ev::MouseEvent>>,
}

impl ButtonBuilder {
    pub fn new(props: ButtonProps) -> Self {
        Self {
            props,
            class: String::new(),
            style: String::new(),
            on_click: None,
        }
    }

    pub fn variant(mut self, variant: ButtonVariant) -> Self {
        self.props.variant = variant;
        self
    }

    pub fn size(mut self, size: ButtonSize) -> Self {
        self.props.size = size;
        self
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

    fn base_style(&self) -> String {
        "display: inline-flex; align-items: center; justify-content: center; gap: 8px; \
         font-weight: 500; cursor: pointer; transition: all 0.2s ease; \
         font-family: Inter, system-ui, sans-serif;".to_string()
    }

    fn variant_style(&self) -> String {
        match self.props.variant {
            ButtonVariant::Primary => {
                "background-color: #3B82F6; color: #FFFFFF; border: none;".to_string()
            }
            ButtonVariant::Outline => {
                "background-color: transparent; color: #3B82F6; border: 1px solid #3B82F6;".to_string()
            }
        }
    }

    fn size_style(&self) -> String {
        match self.props.size {
            ButtonSize::Sm => {
                "padding: 6px 12px; font-size: 13px; height: 32px; border-radius: 6px;".to_string()
            }
            ButtonSize::Md => {
                "padding: 8px 16px; font-size: 14px; height: 40px; border-radius: 8px;".to_string()
            }
            ButtonSize::Lg => {
                "padding: 12px 24px; font-size: 16px; height: 48px; border-radius: 8px;".to_string()
            }
        }
    }

    pub fn build(self) -> impl IntoView {
        let ButtonProps {
            label,
            variant: _,
            size: _,
            disabled,
            loading,
            href,
            icon_left,
            icon_right,
        } = self.props;

        let is_disabled = disabled || loading;

        let mut style_parts = vec![self.base_style(), self.variant_style(), self.size_style()];

        if is_disabled {
            style_parts.push("opacity: 0.5; cursor: not-allowed; pointer-events: none;".to_string());
        }

        if !self.style.is_empty() {
            style_parts.push(self.style);
        }

        let full_style = style_parts.join(" ");

        let mut class_parts = vec![];
        if !self.class.is_empty() {
            class_parts.push(self.class);
        }
        let full_class = class_parts.join(" ");

        let spinner = loading.then(|| {
            view! {
                <svg
                    class="button-spinner"
                    width="16"
                    height="16"
                    viewBox="0 0 24 24"
                    fill="none"
                    stroke="currentColor"
                    stroke-width="2"
                    stroke-linecap="round"
                    stroke-linejoin="round"
                >
                    <path d="M21 12a9 9 0 1 1-6.219-8.56" />
                </svg>
            }
        });

        let content = view! {
            {icon_left}
            {spinner}
            <span>{label}</span>
            {icon_right}
        };

        let on_click_handler = move |e: ev::MouseEvent| {
            if let Some(ref cb) = self.on_click {
                cb.call(e);
            }
        };

        match href {
            Some(url) if !is_disabled => {
                view! {
                    <a
                        href=url
                        class=full_class
                        style=full_style
                        role="button"
                        on:click=on_click_handler
                    >
                        {content}
                    </a>
                }
            }
            _ => {
                view! {
                    <button
                        class=full_class
                        style=full_style
                        disabled=is_disabled
                        on:click=on_click_handler
                    >
                        {content}
                    </button>
                }
            }
        }
    }
}
```

#### Card Component

```rust
use leptos::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum CardVariant {
    #[default]
    Default,
    Borderless,
}

#[derive(Clone, Debug)]
pub struct CardProps {
    pub header: Option<View>,
    pub footer: Option<View>,
    pub padding: String,
    pub variant: CardVariant,
    pub clickable: bool,
}

#[component]
pub fn Card(children: Children, props: CardProps) -> impl IntoView {
    CardBuilder::new(props).children(children).build()
}

pub struct CardBuilder {
    props: CardProps,
    children: Option<Children>,
    class: String,
    style: String,
    on_click: Option<Callback<ev::MouseEvent>>,
}

impl CardBuilder {
    pub fn new(props: CardProps) -> Self {
        Self {
            props,
            children: None,
            class: String::new(),
            style: String::new(),
            on_click: None,
        }
    }

    pub fn children(mut self, children: Children) -> Self {
        self.children = Some(children);
        self
    }

    pub fn variant(mut self, variant: CardVariant) -> Self {
        self.props.variant = variant;
        self
    }

    pub fn padding(mut self, padding: impl Into<String>) -> Self {
        self.props.padding = padding.into();
        self
    }

    pub fn clickable(mut self, clickable: bool) -> Self {
        self.props.clickable = clickable;
        self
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

    fn base_style(&self) -> String {
        "overflow: hidden; transition: all 0.2s ease;".to_string()
    }

    fn variant_style(&self) -> String {
        match self.props.variant {
            CardVariant::Default => {
                "background-color: #FFFFFF; border: 1px solid #E2E8F0; \
                 border-radius: 12px; box-shadow: 0 1px 2px rgba(0,0,0,0.05);".to_string()
            }
            CardVariant::Borderless => {
                "background-color: #FFFFFF; border: none; \
                 border-radius: 12px; box-shadow: 0 1px 2px rgba(0,0,0,0.05);".to_string()
            }
        }
    }

    pub fn build(self) -> impl IntoView {
        let CardProps {
            header,
            footer,
            padding,
            variant: _,
            clickable,
        } = self.props;

        let mut style_parts = vec![self.base_style(), self.variant_style()];

        if clickable {
            style_parts.push("cursor: pointer;".to_string());
        }

        if !self.style.is_empty() {
            style_parts.push(self.style);
        }

        let full_style = style_parts.join(" ");

        let mut class_parts = vec![];
        if clickable {
            class_parts.push("card-clickable");
        }
        if !self.class.is_empty() {
            class_parts.push(self.class);
        }
        let full_class = class_parts.join(" ");

        let on_click_handler = move |e: ev::MouseEvent| {
            if let Some(ref cb) = self.on_click {
                cb.call(e);
            }
        };

        let children_render = self.children.map(|c| c()).unwrap_or_default();

        view! {
            <style>
                {r#"
                .card-clickable:hover {
                    box-shadow: 0 4px 6px rgba(0,0,0,0.1);
                    transform: translateY(-2px);
                }
                "#}
            </style>
            <div
                class=full_class
                style=full_style
                on:click=on_click_handler
            >
                {header.map(|h| {
                    view! {
                        <div class="card-header" style=format!("padding: {padding}; padding-bottom: 0;")>
                            {h}
                        </div>
                    }
                })}
                <div class="card-body" style=format!("padding: {padding};")>
                    {children_render}
                </div>
                {footer.map(|f| {
                    view! {
                        <div class="card-footer" style=format!("padding: {padding}; padding-top: 0;")>
                            {f}
                        </div>
                    }
                })}
            </div>
        }
    }
}
```

### Usage Example

```rust
use leptos::*;

#[component]
pub fn App() -> impl IntoView {
    view! {
        <DesignSystemProvider>
            <div style="max-width: 800px; margin: 40px auto; display: flex; flex-direction: column; gap: 24px;">
                <h1 style="font-size: 24px; font-weight: 700; color: #1E293B;">
                    "Design System Preview"
                </h1>

                <div style="display: flex; gap: 12px; align-items: center; flex-wrap: wrap;">
                    <ButtonBuilder::new(ButtonProps {
                        label: "Primary Button".into(),
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Md,
                        disabled: false,
                        loading: false,
                        href: None,
                        icon_left: None,
                        icon_right: None,
                    }).build() />

                    <ButtonBuilder::new(ButtonProps {
                        label: "Outline Button".into(),
                        variant: ButtonVariant::Outline,
                        size: ButtonSize::Md,
                        disabled: false,
                        loading: false,
                        href: None,
                        icon_left: None,
                        icon_right: None,
                    }).build() />

                    <ButtonBuilder::new(ButtonProps {
                        label: "Small".into(),
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Sm,
                        disabled: false,
                        loading: false,
                        href: None,
                        icon_left: None,
                        icon_right: None,
                    }).build() />

                    <ButtonBuilder::new(ButtonProps {
                        label: "Loading...".into(),
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Md,
                        disabled: false,
                        loading: true,
                        href: None,
                        icon_left: None,
                        icon_right: None,
                    }).build() />

                    <ButtonBuilder::new(ButtonProps {
                        label: "Disabled".into(),
                        variant: ButtonVariant::Primary,
                        size: ButtonSize::Md,
                        disabled: true,
                        loading: false,
                        href: None,
                        icon_left: None,
                        icon_right: None,
                    }).build() />
                </div>

                <CardBuilder::new(CardProps {
                    header: Some(view! { <h3 style="font-size: 18px; font-weight: 600;">"Card Header"</h3> }),
                    footer: Some(view! {
                        <div style="display: flex; justify-content: flex-end; gap: 8px;">
                            <ButtonBuilder::new(ButtonProps {
                                label: "Cancel".into(),
                                variant: ButtonVariant::Ghost,
                                size: ButtonSize::Sm,
                                disabled: false,
                                loading: false,
                                href: None,
                                icon_left: None,
                                icon_right: None,
                            }).build()
                            <ButtonBuilder::new(ButtonProps {
                                label: "Save".into(),
                                variant: ButtonVariant::Primary,
                                size: ButtonSize::Sm,
                                disabled: false,
                                loading: false,
                                href: None,
                                icon_left: None,
                                icon_right: None,
                            }).build()
                        </div>
                    }),
                    padding: "24px".into(),
                    variant: CardVariant::Default,
                    clickable: false,
                })
                .children(|| {
                    view! {
                        <p style="color: #64748B; line-height: 1.5;">
                            "This is the card body content. It can contain any elements \
                             you need, including text, forms, images, or other components."
                        </p>
                    }
                })
                .build() />
            </div>
        </DesignSystemProvider>
    }
}
```

---

## Fidelity Rules

1. **Exact token values**: Every color, size, spacing, shadow must match the spec precisely
2. **All variants implemented**: Every variant listed in the spec must have a working code path
3. **All sizes implemented**: Every size listed must produce correct style output
4. **All states handled**: disabled, loading, hover, active states must all work
5. **Builder allows override**: Any style property can be overridden at build time
6. **Slots preserved**: Named slots must map to `Children` or `Option<View>` props
7. **Props typed correctly**: Each prop must use the Rust type that matches the spec type
8. **No missing components**: Every component in the spec must generate a Rust struct + builder
