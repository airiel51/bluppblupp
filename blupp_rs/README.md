# Blupp AI Finance — Rust WebAssembly (`blupp_rs`)

Full Rust + WebAssembly (Leptos CSR) port of the Blupp AI Finance system, structured as a 3-crate Cargo workspace with 100% domain logic parity, Supabase cloud sync, Gemini AI integration, and iOS Scriptable widget compatibility.

## Workspace Layout

- `crates/blupp-core` — Pure Rust domain engine (zero browser dependencies, compiles natively and to `wasm32-unknown-unknown`):
  - `currency.rs` — 8 currencies (`MYR`, `IDR`, `SGD`, `USD`, `EUR`, `GBP`, `THB`, `JPY`), MYR pivot conversion, formatting
  - `models.rs` — All data models, 16 default categories, 15 bank card color presets, 12 character avatar presets, 8 monogram gradients, wall-clock ISO timestamps (preserves iOS Scriptable UTC-date parity)
  - `state.rs` — `FinanceState` (Net Worth, transfers exclusion, Safe-to-Spend radar, AI Financial Diagnosis, Health Score, category budgets, investment funding, loan paydowns, daily/weekly/monthly expense history, monthly subscription automation, FOMO wishlist, Scriptable unique link generator)
  - `analytics.rs` — 6-month cashflow wave series, Monthly Pulse, 8 dynamic insights, 3 timeless habit notes
  - `ai_nlp.rs`, `ai_devils_advocate.rs`, `ai_receipt.rs`, `ai_config.rs` — Natural language transaction parser, 8-branch Anti-FOMO Devil's Advocate engine, receipt heuristics & presets, Gemini prompt/JSON parsers
  - `formatted_text.rs`, `shortcuts.rs` — Safe markdown block/inline parser and Apple Shortcuts URL & clipboard parser
- `crates/blupp-services` — Async cloud & browser integration layer:
  - `supabase.rs` — GoTrue Auth + PostgREST CRUD across all 8 tables (`profiles`, `bank_accounts`, `transactions`, `investments`, `loans`, `planned_expenses`, `recurring_expenses`, `fomo_wishlist`) with sequential sync
  - `gemini.rs` — Google Gemini REST client with 5-model automatic fallback and local heuristic fallback
  - `storage.rs` — `localStorage` persistence matching Blupp preference keys
  - `web_bridge.rs` — WebAuthn Face ID (`window.bluppFaceIdAuth`), Web Speech API (`en-MY`), iOS-Safari-safe image picker, HTML5 Canvas 240x240 circular avatar cropper, clipboard & URL bridges
- `crates/blupp-web` — Leptos CSR WebAssembly application containing all 10 screens (`Splash`, `SignIn`, `Home` + `Wallet`, `Tracking`, `Analytics` + `Insights`, `Calendar`, `Fomo` / Kamalia AI, `Subscriptions`, `Profile`, `NotFound`), SVG wave/donut/intensity charts, interactive bank/leather wallets, and all modals/sheets.

## Commands

Run native Rust unit tests (fast):
```powershell
cargo test -p blupp-core -p blupp-services
```

Build the static WebAssembly production bundle into `blupp_rs/dist/` (ready for Vercel via `blupp_rs/vercel.json`):
```powershell
cd blupp_rs
trunk build --release
```

Serve locally for development:
```powershell
cd blupp_rs
trunk serve
```

> **Note:** `scriptable/blupp_daily_limit_widget.js` remains JavaScript because Apple's Scriptable app only executes JS, and `blupp/supabase_schema.sql` remains PostgreSQL DDL. `blupp_rs` preserves full schema, timestamp, and unique widget link compatibility with both.
