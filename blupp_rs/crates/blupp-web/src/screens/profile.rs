use crate::components::ui::{BluppAvatar, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, LegalDoc};
use blupp_core::*;
use blupp_services::GeminiClient;
use chrono::{Datelike, Timelike};
use leptos::prelude::*;

/// Profile, Account, and Settings Screen.
/// Responsive two-column layout on desktop (>= 900px) and inset grouped iOS settings on mobile.
#[component]
pub fn ProfileScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let show_currency_sheet = RwSignal::new(false);
    let show_about = RwSignal::new(false);
    let show_logout_confirm = RwSignal::new(false);
    let expanded_faq = RwSignal::new(Some(0usize));

    let faqs = [
        (
            "How is my daily spending limit calculated?",
            "Blupp takes your monthly budget, subtracts what you have spent so far and any unpaid commitments, then divides the remainder by the days left in the month.",
        ),
        (
            "How is my account data protected?",
            "Cloud sync runs over TLS with Supabase Row Level Security tied to your account ID. Apple Shortcuts text parsing stays on your device until you save a transaction.",
        ),
        (
            "How does Apple Shortcuts auto-sync work?",
            "Create a Personal Automation in iOS Shortcuts to open your Blupp quick-log link whenever a bank notification arrives or a banking app closes.",
        ),
        (
            "Can I log spending in other currencies?",
            "Yes. Open More options when adding a transaction or planned bill to select IDR, SGD, USD, EUR, GBP, THB, or JPY, and Blupp converts it into your base currency.",
        ),
        (
            "How does the iOS Home Screen widget stay updated?",
            "Your Scriptable link includes your account ID and reads your current monthly budget and expenses directly from Supabase without stale caching.",
        ),
    ];

    let hour = now_local().hour();
    let greeting = if hour < 12 {
        "Good morning"
    } else if hour < 17 {
        "Good afternoon"
    } else {
        "Good evening"
    };
    let year = now_local().year();

    let do_sign_out = move |_| {
        show_logout_confirm.set(false);
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                client.sign_out().await;
            });
        }
        ctx.finance.update(|s| s.sign_out_local());
        ctx.toast_info("Signed out of Blupp.");
    };

    view! {
        <div class="blupp-page">
            // Top Editorial Header
            <div class="row-between gap-sm mb-lg">
                <div class="min-w-0">
                    <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;line-height:1.15;">
                        {move || {
                            let first = ctx.finance.with(|s| {
                                s.user_name
                                    .split_whitespace()
                                    .next()
                                    .filter(|x| !x.is_empty())
                                    .unwrap_or("Saver")
                                    .to_string()
                            });
                            format!("{}, {}", greeting, first)
                        }}
                    </h1>
                    <p class="text-muted mt-xs" style="font-size:var(--text-sm);">
                        "Account, budgets, and device automations"
                    </p>
                </div>

                <button
                    type="button"
                    class="btn-secondary btn-sm"
                    disabled=move || ctx.finance.with(|s| s.is_refreshing)
                    on:click=move |_| {
                        if ctx.should_sync() {
                            ctx.sync_from_supabase();
                            ctx.toast_info("Syncing your accounts.");
                        } else {
                            ctx.toast_info("Local workspace is up to date.");
                        }
                    }
                >
                    <MatIcon name="sync" size=17 />
                    <span>{move || if ctx.finance.with(|s| s.is_refreshing) { "Syncing" } else { "Sync" }}</span>
                </button>
            </div>

            // Two-Column Responsive Profile Layout
            <div class="profile-layout">
                // LEFT RAIL: Sticky Identity Summary + Quick Preferences
                <aside class="profile-sidebar col gap-md">
                    // Identity Hero Card
                    <div class="b-card-hero">
                        <div class="row gap-md">
                            <BluppAvatar
                                size=72
                                show_edit_badge=true
                                on_click=Callback::new(move |_| ctx.open_modal(ActiveModal::AvatarStudio))
                            />
                            <div class="flex-1 min-w-0">
                                <div class="truncate" style="font-size:var(--text-xl);font-weight:700;letter-spacing:-0.015em;">
                                    {move || ctx.finance.with(|s| {
                                        if s.user_name.is_empty() {
                                            "Blupp Member".to_string()
                                        } else {
                                            s.user_name.clone()
                                        }
                                    })}
                                </div>
                                <div class="text-sec truncate" style="font-size:var(--text-sm);margin-top:2px;">
                                    {move || ctx.finance.with(|s| {
                                        if s.user_email.is_empty() {
                                            "Local workspace".to_string()
                                        } else {
                                            s.user_email.clone()
                                        }
                                    })}
                                </div>
                                {move || {
                                    let phone = ctx.finance.with(|s| s.user_phone.clone());
                                    (!phone.trim().is_empty()).then(|| view! {
                                        <div class="text-muted truncate" style="font-size:var(--text-xs);margin-top:2px;">
                                            {phone}
                                        </div>
                                    })
                                }}
                            </div>
                        </div>

                        // 3-Column Hairline Account Snapshot (zero nested cards)
                        {move || ctx.finance.with(|s| {
                            let nw = if s.is_net_worth_hidden {
                                "Hidden".to_string()
                            } else {
                                s.format_currency(s.total_net_worth())
                            };
                            let budget = s.format_currency(s.monthly_spending_budget);
                            let total_accounts = s.bank_accounts.len() + s.investments.len() + s.loans.len();

                            view! {
                                <div class="stat-strip-3">
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Net worth"</div>
                                        <div class="serif-num truncate mt-xs" style="font-size:var(--text-base);">{nw}</div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Budget"</div>
                                        <div class="serif-num truncate mt-xs" style="font-size:var(--text-base);">{budget}</div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Accounts"</div>
                                        <div class="serif-num mt-xs" style="font-size:var(--text-base);">{total_accounts}</div>
                                    </div>
                                </div>
                            }
                        })}

                        <div class="grid-2 mt-md">
                            <button
                                type="button"
                                class="btn-accent"
                                on:click=move |_| ctx.open_modal(ActiveModal::EditProfile)
                            >
                                <MatIcon name="edit" size=17 />
                                <span>"Edit profile"</span>
                            </button>
                            <button
                                type="button"
                                class="btn-secondary"
                                on:click=move |_| ctx.open_modal(ActiveModal::AvatarStudio)
                            >
                                <MatIcon name="palette" size=17 />
                                <span>"Avatar"</span>
                            </button>
                        </div>
                    </div>

                    // Quick Preferences (iOS Inset Grouped List)
                    <div>
                        <div class="section-label">"Preferences"</div>
                        <div class="ios-group">
                            // Appearance Segmented Switch
                            <div class="ios-row" style="flex-wrap:wrap;">
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--accent">
                                        <MatIcon name="contrast" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Appearance"</div>
                                        <div class="ios-row-sub">
                                            {move || if ctx.finance.with(|s| s.is_dark_mode()) {
                                                "Dark espresso"
                                            } else {
                                                "Warm ivory"
                                            }}
                                        </div>
                                    </div>
                                </div>
                                <div class="b-segmented" role="group" aria-label="Theme">
                                    <button
                                        type="button"
                                        class=move || if ctx.finance.with(|s| s.is_dark_mode()) { "b-seg-btn active" } else { "b-seg-btn" }
                                        aria-pressed=move || ctx.finance.with(|s| s.is_dark_mode())
                                        on:click=move |_| ctx.set_theme(ThemeMode::Dark)
                                    >
                                        "Dark"
                                    </button>
                                    <button
                                        type="button"
                                        class=move || if !ctx.finance.with(|s| s.is_dark_mode()) { "b-seg-btn active" } else { "b-seg-btn" }
                                        aria-pressed=move || !ctx.finance.with(|s| s.is_dark_mode())
                                        on:click=move |_| ctx.set_theme(ThemeMode::Light)
                                    >
                                        "Light"
                                    </button>
                                </div>
                            </div>

                            // Currency Row
                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| show_currency_sheet.set(true)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge">
                                        <MatIcon name="currency_exchange" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Base currency"</div>
                                        <div class="ios-row-sub truncate">
                                            {move || ctx.finance.with(|s| {
                                                let c = CurrencyManager::get_currency(&s.base_currency);
                                                c.name.to_string()
                                            })}
                                        </div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <span>
                                        {move || ctx.finance.with(|s| {
                                            let c = CurrencyManager::get_currency(&s.base_currency);
                                            format!("{} ({})", c.code, c.symbol)
                                        })}
                                    </span>
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            // Notifications Toggle Row
                            <div class="ios-row">
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge">
                                        <MatIcon name="notifications_none" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Budget alerts"</div>
                                        <div class="ios-row-sub">"Daily pace and upcoming bills"</div>
                                    </div>
                                </div>
                                <button
                                    type="button"
                                    role="switch"
                                    aria-label="Toggle budget alerts"
                                    aria-checked=move || ctx.finance.with(|s| s.notifications_enabled)
                                    class=move || if ctx.finance.with(|s| s.notifications_enabled) { "b-switch on" } else { "b-switch" }
                                    on:click=move |_| {
                                        ctx.finance.update(|s| {
                                            let v = !s.notifications_enabled;
                                            s.toggle_notifications(v);
                                        });
                                        ctx.sync_profile();
                                    }
                                >
                                    <span class="b-switch-thumb"></span>
                                </button>
                            </div>
                        </div>
                    </div>
                </aside>

                // RIGHT COLUMN: Structured iOS Inset Settings Groups
                <div class="col gap-lg min-w-0">
                    // Section 1: Accounts and budgets
                    <div>
                        <div class="section-label">"Accounts and budgets"</div>
                        <div class="ios-group">
                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Wallet)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--accent">
                                        <MatIcon name="account_balance_wallet" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Linked accounts"</div>
                                        <div class="ios-row-sub truncate">
                                            {move || ctx.finance.with(|s| format!(
                                                "{} banks, {} investments, {} loans",
                                                s.bank_accounts.len(),
                                                s.investments.len(),
                                                s.loans.len()
                                            ))}
                                        </div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <span>"Manage"</span>
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge">
                                        <MatIcon name="tune" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Monthly and category budgets"</div>
                                        <div class="ios-row-sub">
                                            {move || ctx.finance.with(|s| format!(
                                                "Monthly target {}",
                                                s.format_currency(s.monthly_spending_budget)
                                            ))}
                                        </div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::EditProfile)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge">
                                        <MatIcon name="badge" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Personal details"</div>
                                        <div class="ios-row-sub truncate">
                                            {move || ctx.finance.with(|s| {
                                                if s.user_phone.trim().is_empty() {
                                                    s.user_name.clone()
                                                } else {
                                                    format!("{}, {}", s.user_name, s.user_phone)
                                                }
                                            })}
                                        </div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::ForgotPassword)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--warning">
                                        <MatIcon name="lock_reset" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Password and security"</div>
                                        <div class="ios-row-sub">"Reset password with an email code"</div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>
                        </div>
                    </div>

                    // Section 2: Automations and AI
                    <div>
                        <div class="section-label">"Automations and AI"</div>
                        <div class="ios-group">
                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::GeminiApiKey)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--positive">
                                        <MatIcon name="auto_awesome" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Gemini AI"</div>
                                        <div class="ios-row-sub truncate">
                                            {move || {
                                                let _v = ctx.gemini_version.get();
                                                format!("Model: {}", GeminiClient::selected_model())
                                            }}
                                        </div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    {move || {
                                        let _v = ctx.gemini_version.get();
                                        if GeminiClient::has_api_key() {
                                            view! { <span class="b-pill b-pill--positive">"Connected"</span> }.into_any()
                                        } else {
                                            view! { <span class="b-pill b-pill--muted">"Local mode"</span> }.into_any()
                                        }
                                    }}
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::ScriptableWidget)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--accent">
                                        <MatIcon name="widgets" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"iOS Home Screen widget"</div>
                                        <div class="ios-row-sub">"Scriptable link for live daily allowance"</div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <span>"Setup"</span>
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::IosShortcutsGuide)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--transfer">
                                        <MatIcon name="bolt" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Apple Shortcuts sync"</div>
                                        <div class="ios-row-sub">"Capture bank notifications and SMS receipts"</div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <span>"Guide"</span>
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>
                        </div>
                    </div>

                    // Section 3: Common questions (single clean inset group)
                    <div>
                        <div class="section-label">"Common questions"</div>
                        <div class="ios-group">
                            {faqs.into_iter().enumerate().map(|(i, (q, a))| {
                                view! {
                                    <div class="ios-row" style="display:block;padding:0;min-height:0;">
                                        <button
                                            type="button"
                                            class="ios-row--interactive w-full row-between gap-sm"
                                            style="min-height:52px;padding:var(--space-sm) var(--space-md);text-align:left;"
                                            aria-expanded=move || expanded_faq.get() == Some(i)
                                            on:click=move |_| {
                                                if expanded_faq.get() == Some(i) {
                                                    expanded_faq.set(None);
                                                } else {
                                                    expanded_faq.set(Some(i));
                                                }
                                            }
                                        >
                                            <span class="ios-row-title flex-1">{q}</span>
                                            <MatIcon
                                                name=if expanded_faq.get() == Some(i) { "expand_less" } else { "expand_more" }
                                                size=20
                                                color="var(--color-muted)"
                                            />
                                        </button>
                                        <Show when=move || expanded_faq.get() == Some(i)>
                                            <div style="padding:0 var(--space-md) var(--space-md);max-width:64ch;">
                                                <p class="text-sec" style="font-size:var(--text-sm);line-height:1.55;">
                                                    {a}
                                                </p>
                                            </div>
                                        </Show>
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>

                    // Section 4: Support and about
                    <div>
                        <div class="section-label">"Support and about"</div>
                        <div class="ios-group">
                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::Contact)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge b-icon-badge--accent">
                                        <MatIcon name="support_agent" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Contact support"</div>
                                        <div class="ios-row-sub">"Call or email the Blupp team"</div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| show_about.set(true)
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge">
                                        <MatIcon name="info_outline" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"About Blupp"</div>
                                        <div class="ios-row-sub">"Version 1.2.0"</div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>

                            <button
                                type="button"
                                class="ios-row ios-row--interactive"
                                on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Privacy))
                            >
                                <div class="ios-row-lead">
                                    <div class="b-icon-badge">
                                        <MatIcon name="privacy_tip" size=19 />
                                    </div>
                                    <div class="min-w-0">
                                        <div class="ios-row-title">"Privacy and terms"</div>
                                        <div class="ios-row-sub">"How your financial data is stored and synced"</div>
                                    </div>
                                </div>
                                <div class="ios-row-trail">
                                    <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                </div>
                            </button>
                        </div>
                    </div>

                    // Sign Out & Quiet Legal Footer
                    <div class="col gap-md">
                        <button
                            type="button"
                            class="btn-danger w-full"
                            style="min-height:48px;"
                            on:click=move |_| show_logout_confirm.set(true)
                        >
                            <MatIcon name="logout" size=18 />
                            <span>"Sign out"</span>
                        </button>

                        <footer class="col gap-xs" style="align-items:center;padding-top:var(--space-xs);">
                            <div class="row gap-md" style="justify-content:center;font-size:var(--text-xs);">
                                <button
                                    type="button"
                                    class="text-muted"
                                    on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Privacy))
                                >
                                    "Privacy"
                                </button>
                                <button
                                    type="button"
                                    class="text-muted"
                                    on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Terms))
                                >
                                    "Terms"
                                </button>
                                <button
                                    type="button"
                                    class="text-muted"
                                    on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Security))
                                >
                                    "Security"
                                </button>
                            </div>
                            <div class="text-muted" style="font-size:var(--text-xs);">
                                {format!("© {} Blupp", year)}
                            </div>
                        </footer>
                    </div>
                </div>
            </div>

            // Currency Selector Sheet
            <Show when=move || show_currency_sheet.get()>
                <div class="modal-overlay" on:click=move |_| show_currency_sheet.set(false)>
                    <div
                        class="modal-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Select base currency"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <div class="sheet-grabber"></div>
                        <div class="row-between mb-md">
                            <h2 style="font-size:var(--text-xl);font-weight:700;">"Base currency"</h2>
                            <button
                                type="button"
                                class="btn-icon"
                                aria-label="Close"
                                on:click=move |_| show_currency_sheet.set(false)
                            >
                                <MatIcon name="close" size=20 />
                            </button>
                        </div>
                        <div class="ios-group">
                            {CurrencyManager::SUPPORTED_CURRENCIES.iter().map(|c| {
                                let code = c.code;
                                view! {
                                    <button
                                        type="button"
                                        class="ios-row ios-row--interactive"
                                        on:click=move |_| {
                                            ctx.set_currency(code);
                                            show_currency_sheet.set(false);
                                            ctx.toast_success(format!("Base currency changed to {}", code));
                                        }
                                    >
                                        <div class="ios-row-lead">
                                            <span style="font-size:20px;" aria-hidden="true">{c.flag}</span>
                                            <div class="min-w-0">
                                                <div class="ios-row-title">{format!("{} ({})", c.name, c.symbol)}</div>
                                                <div class="ios-row-sub">
                                                    {if c.code == "MYR" {
                                                        "MYR base rate".to_string()
                                                    } else {
                                                        format!("1 MYR = {:.3} {}", c.rate_to_myr, c.code)
                                                    }}
                                                </div>
                                            </div>
                                        </div>
                                        <div class="ios-row-trail">
                                            {move || (ctx.finance.with(|s| s.base_currency == code)).then(|| view! {
                                                <MatIcon name="check_circle" size=20 color="var(--color-accent-text)" />
                                            })}
                                        </div>
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </Show>

            // About Dialog
            <Show when=move || show_about.get()>
                <div class="modal-overlay centered" on:click=move |_| show_about.set(false)>
                    <div
                        class="modal-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label="About Blupp"
                        style="max-width:420px;"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <div class="row-between mb-sm">
                            <h2 style="font-size:var(--text-xl);font-weight:700;">"About Blupp"</h2>
                            <button
                                type="button"
                                class="btn-icon"
                                aria-label="Close"
                                on:click=move |_| show_about.set(false)
                            >
                                <MatIcon name="close" size=20 />
                            </button>
                        </div>
                        <p class="text-sec mb-sm" style="font-size:var(--text-sm);line-height:1.55;">
                            "Version 1.2.0. Built in Rust and WebAssembly with Supabase cloud sync, optional Gemini AI parsing, and iOS Scriptable widget support."
                        </p>
                        <div class="text-muted mb-md" style="font-size:var(--text-xs);">
                            "Support: bluppbluppfinance@gmail.com"
                        </div>
                        <button
                            type="button"
                            class="btn-accent w-full"
                            on:click=move |_| show_about.set(false)
                        >
                            "Done"
                        </button>
                    </div>
                </div>
            </Show>

            // Sign Out Confirmation Dialog
            <Show when=move || show_logout_confirm.get()>
                <div class="modal-overlay centered" on:click=move |_| show_logout_confirm.set(false)>
                    <div
                        class="modal-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Sign out confirmation"
                        style="max-width:400px;"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <h2 style="font-size:var(--text-xl);font-weight:700;margin-bottom:var(--space-xs);">
                            "Sign out of Blupp?"
                        </h2>
                        <p class="text-sec mb-lg" style="font-size:var(--text-sm);line-height:1.5;">
                            "Your synced accounts and transactions stay in your account whenever you sign back in."
                        </p>
                        <div class="grid-2">
                            <button
                                type="button"
                                class="btn-secondary"
                                on:click=move |_| show_logout_confirm.set(false)
                            >
                                "Cancel"
                            </button>
                            <button
                                type="button"
                                class="btn-danger"
                                on:click=do_sign_out
                            >
                                "Sign out"
                            </button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
