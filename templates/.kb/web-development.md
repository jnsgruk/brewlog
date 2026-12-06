# Preface

Use this guide for Askama templates, Datastar interactions, browser scripts, and Brewlog's design system.

IMPORTANT: Read the `.kb/agents.md` file.


# Laws

## §1 - Guard Datastar fetch events

The `datastar-fetch` event bubbles through the DOM. Guard each `data-on:datastar-fetch` handler with its own in-progress signal so it responds only to events from its own request.

```html
<form
  data-on:submit="$_extracting = true; @post(...)"
  data-on:datastar-fetch="if (!$_extracting) return;
    if (evt.detail.type === 'finished') { $_extracting = false }
    else if (evt.detail.type === 'error') { $_extracting = false; $_extractError = 'Failed.' }"
></form>
```

## §2 - Bind form signals

Use `data-bind:_signal-name` to bind inputs. Datastar v1 silently ignores `data-model`.

## §3 - Patch signals with JSON

Use `render_signals_json()` to update signals from a response.

## §4 - Place list partials outside forms

Render the list partial as a sibling of the form's `<section>`.

## §5 - Use a section for table wrappers

Wrap tables in `<section class="rounded-lg border bg-surface">`.

## §6 - Hide the infinite scroll sentinel on desktop

Add `md:hidden` to the sentinel. Use `<div class="infinite-scroll-sentinel h-4 md:hidden">`.

## §7 - Use design tokens for text

Use `text-text`, `text-text-secondary`, and `text-text-muted`.

## §8 - Route static assets and set cache headers

Embed assets via `include_str!()` or `include_bytes!()` and register explicit routes under `/static/` in `application/routes/app/mod.rs`. Each handler must return `cache-control: public, max-age=604800`.

## §9 - Update the content security policy

When adding external resources, update the CSP in `application/routes/mod.rs`. Datastar requires `'unsafe-inline'` and `'unsafe-eval'` in `script-src`.

## §10 - Check the referer in Datastar create handlers

If a `@post` can fire from pages lacking the target element, check `Referer` and return a reload script. See `create_brew` in `application/routes/api/coffee/brews.rs`.

## §11 - JavaScript

- `const`/`let` only, never `var`
- Arrow functions only, never `function` declarations
- Template literals for interpolation, never `+`
- Inline `onclick` + global arrow functions, not `DOMContentLoaded` + `addEventListener`

## §12 - UI copy

Use imperative or impersonal phrasing in user-facing strings. Avoid second-person pronouns.


# Concepts

## Datastar and frontend

### Core Concepts

Key Datastar attributes:

| Attribute                    | Purpose                                  |
| ---------------------------- | ---------------------------------------- |
| `data-signals:_name="value"` | Declare local signal (underscore prefix) |
| `data-show="$_signal"`       | Conditional visibility                   |
| `data-bind:_signal-name`     | Two-way binding to input                 |
| `data-on:event="expr"`       | Event handler                            |
| `data-text="$_signal"`       | Set text content from signal             |
| `data-attr:attr="$_signal"`  | Set attribute from signal                |
| `@get/@post/@put/@delete`    | HTTP actions with Datastar headers       |

Signal names: **kebab-case** in HTML (`data-signals:_roaster-name`), **camelCase** in JS (`$_roasterName`) and JSON (`_roasterName`).

Two response formats: **HTML fragments** via `render_fragment(template, selector)`, **JSON signal patches** via `render_signals_json(&[("_signal-name", value)])` (pass kebab-case, auto-converts to camelCase).

### Datastar vs JavaScript

**Datastar**: visibility toggling, list CRUD, debounced search, AI extraction, multi-step wizards, searchable selects.
**JavaScript**: browser APIs (WebAuthn, clipboard, geolocation), infinite scroll, theme toggle, flows needing `window.location.reload()`.

### AI Extraction Pattern

Extraction forms use `@post` with `data-on:datastar-fetch` guarded by `_extracting` signal. Server returns `render_signals_json()` which Datastar merges into form fields via `data-bind`. See existing extraction forms for the template pattern.

### Web Components

- **`<brew-photo-capture>`** — camera/file picker, sets data URL on `target-input`, submits `target-form`
- **`<searchable-select>`** — filterable dropdown with `name`, `placeholder`, `change`/`clear` events
- **`<chip-scroll>`** — horizontal scroll with chevron buttons, needs `[data-chip-scroll]`, `[data-scroll-left]`, `[data-scroll-right]`
- **`<world-map>`** — SVG choropleth via `data-countries` (ISO:count pairs), `data-max`, optional `data-selected`
- **`<donut-chart>`** — SVG donut via `data-items` (pipe-separated label:count), `data-icon` ("beaker"/"grinder")

### FlexiblePayload

Handlers accept JSON and form data via `FlexiblePayload<T>`. Use `*Submission` newtypes when form fields don't map 1:1 to domain structs.

## Design system

### CSS Build

Tailwind CSS v4 via standalone CLI. `build.rs` runs it during `cargo build`. Source: `static/css/input.css`. Output: `static/css/styles.css` (gitignored).

### Design Tokens

Defined in `input.css` (`:root` light, `[data-theme="dark"]` dark). Key tokens: `bg-page`, `bg-surface`, `bg-surface-alt`, `bg-accent`, `text-text`, `text-text-secondary`, `text-text-muted`, `text-accent`, `text-accent-text`. Dark mode via `[data-theme="dark"]` on `<html>`.

### Component Classes

Defined in `input.css`: `.input-field`, `.btn-adjust`, `.sticky-submit`, `.pill` + variants (`.pill-muted`, `.pill-success`, `.pill-warning`, `.pill-floral` through `.pill-vegetal`), `.tab`/`.tab-active`, `.tab-mobile`/`.tab-mobile-active`, `.responsive-table`, `.scrollbar-hide`, `.timeline-*`/`.tl-card`, `.text-2xs`, `.small-caps`.

### Key UI Rules

- Cards: `rounded-lg border bg-surface` — no shadows. Clickable cards use `hover:border-accent/40`.
- Typography: page title `text-3xl font-semibold`, section `text-lg font-semibold`, body `text-sm text-text-secondary`, muted `text-xs text-text-muted`. Font weights: `bold` for stats only, `semibold` for headings/primary buttons, `medium` for secondary actions.
- Icons: entity mapping — brew=beaker, roast=coffee_bean, roaster=fire, bag=bag, cup=cup, cafe=location, gear=grinder. Sizes: `h-3 w-3` (inline labels), `h-4 w-4` (buttons), `h-5 w-5` (nav/spinners), `h-6 w-6` (stat cards). Always `shrink-0` in flex.
- Buttons: primary `bg-accent text-accent-text`, outlined `border text-sm font-medium`, card action `h-8 border px-2 text-accent`, link `text-sm font-medium text-accent`. Submit buttons right-aligned.
- Forms: `<label class="flex flex-col gap-1 text-sm">` with `.input-field`. Required fields marked `*`. Multi-column: `grid gap-4 sm:grid-cols-2`.
- Spacing: page sections `gap-8`, form sections `gap-6`, field groups `gap-4`, button groups `gap-2`/`gap-3`, label-to-input `gap-1`.

### Tables & Lists

List partials in `templates/partials/lists/`. Table macros in `table.html`: `search_header()`, `pagination_header()`, `sortable_header()`. Every table has "Added" as first sortable column. Tables use `.responsive-table` (cards on mobile, table on desktop). Desktop: pagination controls. Mobile: infinite scroll via `IntersectionObserver`.
