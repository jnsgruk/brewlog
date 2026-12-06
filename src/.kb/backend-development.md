# Preface

Use this guide for Brewlog's Rust code, repositories, services, HTTP handlers, and stats.

IMPORTANT: Read the `.kb/agents.md` file.


# Laws

## §1 - URL validation

Validate URL schemes server-side. Accept only HTTP and HTTPS in URL fields to prevent XSS. See `is_valid_url_scheme()` in `domain/coffee/roasters.rs`.

## §2 - Rust style

- Extract closures >10 lines into named functions
- DRY 3+ similar blocks into helpers
- Prefer `match` over `if/else-if` on same variable
- Extract shared predicates and generic helpers for repeated patterns


# Concepts

## Repository Pattern

Repositories defined as traits in `domain/repositories.rs`, SQL impls in `infrastructure/repositories/`. Each uses a private `Record` struct with `to_domain()`. Use typed ID wrappers from `domain/ids.rs` — never raw `i64`.

## Service Layer

Services (`application/services/`) encapsulate "create + timeline event". Use **services** for `create()` (and `finish()` for bags), **repos** for `get()`/`list()`/`update()`/`delete()`.

`define_simple_service!` macro generates services for `RoasterService`, `CafeService`, `GearService`. Others (`RoastService`, `BagService`, `BrewService`, `CupService`) are hand-written because they need enrichment from related repos.

Timeline events use fire-and-forget: `if let Err(err) = ... { warn!(...) }`.

## Route Module Structure

Each list-bearing route follows: path constants → `load_entity_page()` → `entity_page()` (fragment vs full page via `is_datastar_request()`) → `render_entity_list_fragment()`.

Create handlers use a three-way response pattern:

```rust
if is_datastar_request(&headers) {
    render_fragment(...)   // Datastar → updated list fragment
} else if matches!(source, PayloadSource::Form) {
    Redirect::to(...)      // Browser form → redirect
} else {
    Json(entity)           // API → JSON
}
```

## Detail Pages

Seven detail pages (bag, brew, cafe, cup, gear, roast, roaster) share macros from `templates/partials/detail_cards.html` and helpers from `presentation/web/views/mod.rs` (`build_coffee_info`, `build_roaster_info`, `build_map_data`).

## Macros

All macros have doc comments. Key ones: `define_simple_service!`, `define_get_handler!`, `define_enriched_get_handler!`, `define_delete_handler!`, `define_list_fragment_renderer!`, `define_get_command!`, `define_delete_command!`, `push_update_field!`. Check source files for usage.

## SQL & Queries

Use `QueryBuilder` for dynamic queries, `push_update_field!` for UPDATEs. Sort method is `order_clause()` (not `sort_clause`).

## Stats Cache

Stats are pre-computed in `stats_cache` via a background task with 2-second debouncing (`application/services/stats.rs`). **Every entity create/update/delete handler must call `state.stats_invalidator.invalidate()`** — the `define_delete_handler!` macro does this automatically.

**Adding new stats:**

1. Add the field to the relevant domain struct (`RoastSummaryStats`, `ConsumptionStats`, `BrewingSummaryStats`, or `GeoStats`)
2. Add the query in `SqlStatsRepository`
3. `CachedStats` inherits the change via serde
4. The stats page template can reference the new field immediately

## Error Handling

Error types: `RepositoryError` (domain), `AppError` (HTTP), `anyhow::Result` (CLI). Never silently discard errors — log before `map_err`, avoid bare `.ok()`, use `if let Err` instead of `let _ =`. Every create/update/delete logs at `info!` with entity ID.

## Open Graph

Base URL from `BREWLOG_RP_ORIGIN` via `crate::base_url()`. To add OG tags: add `pub base_url: &'static str` to template struct, override `{% block og_title %}`, `{% block og_description %}`, add og:image in `{% block head %}`.

## Local HTTP cookies

The cookie `Secure` flag is on by default. Set `BREWLOG_INSECURE_COOKIES=true` for local HTTP development when required.
