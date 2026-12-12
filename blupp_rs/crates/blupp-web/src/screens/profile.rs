use crate::components::ui::{BluppAvatar, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, LegalDoc};
use blupp_core::*;
use blupp_services::GeminiClient;
use chrono::{Datelike, Timelike};
use leptos::prelude::*;

/// Profile, Account & Settings Screen (`profile_screen.dart`).
#[component]
pub fn ProfileScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let show_currency_sheet = RwSignal::new(false);
    let show_about = RwSignal::new(false);
    let show_logout_confirm = RwSignal::new(false);
    let expanded_faq = RwSignal::new(Some(0usize));

    let faqs = [
        (
            "How is my Safe-to-Spend daily limit calculated?",
            "Blupp takes your monthly spending budget, subtracts what you've spent this month plus upcoming unpaid commitments, and divides by the days remaining in the month.",
        ),
        (
            "Is my banking and financial data secure?",
            "Yes. Cloud sync uses TLS encryption and Supabase Row Level Security scoped to your user ID, while Apple Shortcuts SMS parsing stays strictly local.",
        ),
        (
            "How does Apple Shortcuts auto-sync work?",
            "Set a Personal Automation in iOS Shortcuts to open your Blupp Quick-Log URL whenever your banking app closes or a bank notification arrives.",
        ),
        (
            "Can I track expenses in foreign travel currencies?",
            "Yes! Open 'More options' when adding any transaction or planned expense to pick IDR, SGD, USD, EUR, GBP, THB, or JPY—Blupp converts it to your base currency automatically.",
        ),
        (
            "How does the iOS Scriptable Home Screen widget stay in sync?",
            "Your unique Scriptable link includes your account ID and fetches your live monthly budget and expenses directly from Supabase with zero cache delay.",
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
        <div class="blupp-page-narrow">
            // 1. Greeting Header
            <div class="row-between mb-16">
                <div>
                    <h1 style="margin:0;font-size:25px;font-weight:800;letter-spacing:-0.03em;">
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
                    <div class="text-muted" style="font-size:12.5px;">"Account & Settings"</div>
                </div>
                <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);border:1px solid var(--accent-border);">
                    <MatIcon name="verified_user" size=14 />"VERIFIED"
                </span>
            </div>

            // 2. Profile Hero Card
            <div class="b-card-hero mb-16">
                <div class="row gap-14">
                    <BluppAvatar
                        size=64
                        show_edit_badge=true
                        on_click=Callback::new(move |_| ctx.open_modal(ActiveModal::AvatarStudio))
                    />
                    <div style="flex:1;min-width:0;">
                        <div class="row gap-6">
                            <span class="truncate" style="font-size:19px;font-weight:800;">
                                {move || ctx.finance.with(|s| if s.user_name.is_empty() { "Blupp Member".into() } else { s.user_name.clone() })}
                            </span>
                            <MatIcon name="check_circle" size=17 color="var(--accent-ink)" />
                        </div>
                        <div class="text-sec truncate" style="font-size:13px;">
                            {move || ctx.finance.with(|s| s.user_email.clone())}
                        </div>
                        <span class="b-pill mt-8" style="background:var(--accent-tint);color:var(--accent-ink);">
                            "Verified Member • Security Shield Active"
                        </span>
                    </div>
                </div>
                <div class="divider"></div>
                <div class="grid-2">
                    <button class="btn-secondary btn-pill" on:click=move |_| ctx.open_modal(ActiveModal::EditProfile)>
                        <MatIcon name="edit" size=16 color="var(--accent-ink)" />"Edit Info"
                    </button>
                    <button class="btn-accent btn-pill" on:click=move |_| ctx.open_modal(ActiveModal::AvatarStudio)>
                        <MatIcon name="face_retouching_natural" size=16 />"Avatar Studio"
                    </button>
                </div>
            </div>

            // 3. ACCOUNT Section
            <div class="text-muted mb-8" style="font-size:11px;font-weight:800;letter-spacing:0.08em;">"ACCOUNT"</div>
            <div class="b-card col gap-12 mb-16" style="padding:14px 16px;">
                <div class="row-between" style="cursor:pointer;" on:click=move |_| ctx.open_modal(ActiveModal::EditProfile)>
                    <div class="row gap-12">
                        <MatIcon name="badge" size=20 color="var(--accent-rose)" />
                        <div>
                            <div style="font-weight:700;">"Personal Information"</div>
                            <div class="text-muted" style="font-size:12px;">
                                {move || ctx.finance.with(|s| format!("{} • {}", s.user_name, s.user_phone))}
                            </div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
                <div class="divider" style="margin:0;"></div>
                <div class="row-between" style="cursor:pointer;" on:click=move |_| ctx.open_modal(ActiveModal::ForgotPassword)>
                    <div class="row gap-12">
                        <MatIcon name="lock_reset" size=20 color="var(--warning)" />
                        <div>
                            <div style="font-weight:700;">"Change Password"</div>
                            <div class="text-muted" style="font-size:12px;">"Requires email verification PIN"</div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
                <div class="divider" style="margin:0;"></div>
                <div class="row-between" style="cursor:pointer;" on:click=move |_| ctx.open_overlay(ActiveOverlay::Wallet)>
                    <div class="row gap-12">
                        <MatIcon name="account_balance_wallet" size=20 color="var(--accent-ink)" />
                        <div>
                            <div style="font-weight:700;">"Linked Financial Accounts"</div>
                            <div class="text-muted" style="font-size:12px;">
                                {move || ctx.finance.with(|s| format!(
                                    "{} Banks • {} Investments • {} Loans",
                                    s.bank_accounts.len(),
                                    s.investments.len(),
                                    s.loans.len()
                                ))}
                            </div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
            </div>

            // 4. PREFERENCES Section
            <div class="text-muted mb-8" style="font-size:11px;font-weight:800;letter-spacing:0.08em;">"PREFERENCES"</div>
            <div class="b-card col gap-12 mb-16" style="padding:14px 16px;">
                <div class="row-between">
                    <div class="row gap-12">
                        <MatIcon name="dark_mode" size=20 color="var(--accent-ink)" />
                        <div>
                            <div style="font-weight:700;">"Dark Espresso Theme"</div>
                            <div class="text-muted" style="font-size:12px;">
                                {move || if ctx.finance.with(|s| s.is_dark_mode()) { "Editorial Dark Espresso" } else { "Warm Ivory Light" }}
                            </div>
                        </div>
                    </div>
                    <button
                        class=move || if ctx.finance.with(|s| s.is_dark_mode()) { "b-switch on" } else { "b-switch" }
                        on:click=move |_| {
                            let next = if ctx.finance.with_untracked(|s| s.is_dark_mode()) {
                                ThemeMode::Light
                            } else {
                                ThemeMode::Dark
                            };
                            ctx.set_theme(next);
                        }
                    >
                        <div class="b-switch-thumb"></div>
                    </button>
                </div>
                <div class="divider" style="margin:0;"></div>
                <div class="row-between">
                    <div class="row gap-12">
                        <MatIcon name="notifications_none" size=20 color="var(--accent-rose)" />
                        <div>
                            <div style="font-weight:700;">"Push Notifications"</div>
                            <div class="text-muted" style="font-size:12px;">"Daily budget alerts & transaction notices"</div>
                        </div>
                    </div>
                    <button
                        class=move || if ctx.finance.with(|s| s.notifications_enabled) { "b-switch on" } else { "b-switch" }
                        on:click=move |_| {
                            ctx.finance.update(|s| {
                                let v = !s.notifications_enabled;
                                s.toggle_notifications(v);
                            });
                            ctx.sync_profile();
                        }
                    >
                        <div class="b-switch-thumb"></div>
                    </button>
                </div>
                <div class="divider" style="margin:0;"></div>
                <div class="row-between" style="cursor:pointer;" on:click=move |_| show_currency_sheet.set(true)>
                    <div class="row gap-12">
                        <MatIcon name="currency_exchange" size=20 color="var(--accent-ink)" />
                        <div>
                            <div style="font-weight:700;">"Currency & Locale"</div>
                            <div class="text-muted" style="font-size:12px;">
                                {move || ctx.finance.with(|s| {
                                    let c = CurrencyManager::get_currency(&s.base_currency);
                                    format!("{} ({} - {})", c.name, c.code, c.symbol)
                                })}
                            </div>
                        </div>
                    </div>
                    <span class="b-pill" style="background:var(--surface-light);color:var(--text-primary);">
                        {move || ctx.finance.with(|s| {
                            let c = CurrencyManager::get_currency(&s.base_currency);
                            format!("{} {}", c.flag, c.symbol)
                        })}
                    </span>
                </div>
            </div>

            // 5. Integrations: Gemini AI, iOS Shortcuts, Scriptable Widget
            <div class="col gap-10 mb-16">
                <div
                    class="b-card b-card-interactive row-between"
                    style="padding:15px 16px;"
                    on:click=move |_| ctx.open_modal(ActiveModal::GeminiApiKey)
                >
                    <div class="row gap-12">
                        <div class="b-icon-tile" style="width:40px;height:40px;background:rgba(16,185,129,0.16);color:var(--emerald);">
                            <MatIcon name="auto_awesome" size=20 />
                        </div>
                        <div>
                            <div class="row gap-8">
                                <span style="font-weight:700;">"Google Gemini AI Engine"</span>
                                <span class="b-pill" style="background:rgba(16,185,129,0.16);color:var(--emerald);">
                                    {move || {
                                        let _v = ctx.gemini_version.get();
                                        if GeminiClient::has_api_key() { "ACTIVE" } else { "OFFLINE" }
                                    }}
                                </span>
                            </div>
                            <div class="text-muted" style="font-size:12px;">
                                {move || {
                                    let _v = ctx.gemini_version.get();
                                    format!("Connected to {}. Tap to configure.", GeminiClient::selected_model())
                                }}
                            </div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>

                <div
                    class="b-card b-card-interactive row-between"
                    style="padding:15px 16px;"
                    on:click=move |_| ctx.open_modal(ActiveModal::IosShortcutsGuide)
                >
                    <div class="row gap-12">
                        <div class="b-icon-tile" style="width:40px;height:40px;background:rgba(59,130,246,0.18);color:#60A5FA;">
                            <MatIcon name="bolt" size=20 />
                        </div>
                        <div>
                            <div class="row gap-8">
                                <span style="font-weight:700;">"iOS Bank Notification Sync"</span>
                                <span class="b-pill" style="background:rgba(59,130,246,0.18);color:#60A5FA;">"SHORTCUTS"</span>
                            </div>
                            <div class="text-muted" style="font-size:12px;">"Auto-detect bank transactions & SMS receipts via Apple Shortcuts."</div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>

                <div
                    class="b-card b-card-interactive row-between"
                    style="padding:15px 16px;"
                    on:click=move |_| ctx.open_modal(ActiveModal::ScriptableWidget)
                >
                    <div class="row gap-12">
                        <div class="b-icon-tile" style="width:40px;height:40px;background:var(--accent-tint);color:var(--accent-ink);">
                            <MatIcon name="widgets" size=20 />
                        </div>
                        <div>
                            <div class="row gap-8">
                                <span style="font-weight:700;">"iOS Home Screen Widget"</span>
                                <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">"SCRIPTABLE"</span>
                            </div>
                            <div class="text-muted" style="font-size:12px;">"Copy the Scriptable link for your square daily spending limit widget."</div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
            </div>

            // 6. ABOUT Section
            <div class="text-muted mb-8" style="font-size:11px;font-weight:800;letter-spacing:0.08em;">"ABOUT"</div>
            <div class="b-card col gap-12 mb-16" style="padding:14px 16px;">
                <div class="row-between" style="cursor:pointer;" on:click=move |_| show_about.set(true)>
                    <div class="row gap-12">
                        <MatIcon name="info_outline" size=20 color="var(--accent-ink)" />
                        <div>
                            <div style="font-weight:700;">"About Blupp"</div>
                            <div class="text-muted" style="font-size:12px;">"Version 1.2.0 • Rust WebAssembly Engine"</div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
                <div class="divider" style="margin:0;"></div>
                <div class="row-between" style="cursor:pointer;" on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Privacy))>
                    <div class="row gap-12">
                        <MatIcon name="privacy_tip" size=20 color="var(--accent-rose)" />
                        <div>
                            <div style="font-weight:700;">"Terms & Privacy Policy"</div>
                            <div class="text-muted" style="font-size:12px;">"Bank-grade security and encrypted data"</div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
            </div>

            // 7. HELP & KNOWLEDGE BASE (Expandable FAQ + Support Hotline)
            <div class="text-muted mb-8" style="font-size:11px;font-weight:800;letter-spacing:0.08em;">"HELP & KNOWLEDGE BASE"</div>
            <div class="col gap-8 mb-14">
                {faqs.into_iter().enumerate().map(|(i, (q, a))| {
                    view! {
                        <div
                            class="b-card"
                            style=move || if expanded_faq.get() == Some(i) {
                                "padding:14px 16px;border-color:var(--accent-border);cursor:pointer;"
                            } else {
                                "padding:14px 16px;cursor:pointer;"
                            }
                            on:click=move |_| {
                                if expanded_faq.get() == Some(i) {
                                    expanded_faq.set(None);
                                } else {
                                    expanded_faq.set(Some(i));
                                }
                            }
                        >
                            <div class="row-between gap-10">
                                <span style="font-weight:700;font-size:13.5px;">{q}</span>
                                <MatIcon name=if expanded_faq.get() == Some(i) { "expand_less" } else { "expand_more" } size=18 />
                            </div>
                            <Show when=move || expanded_faq.get() == Some(i)>
                                <div class="text-sec mt-8" style="font-size:12.5px;line-height:1.5;">{a}</div>
                            </Show>
                        </div>
                    }
                }).collect_view()}

                <div
                    class="b-card b-card-interactive row-between mt-6"
                    style="padding:14px 16px;"
                    on:click=move |_| ctx.open_modal(ActiveModal::Contact)
                >
                    <div class="row gap-12">
                        <div class="b-icon-tile" style="width:40px;height:40px;background:var(--accent-tint);color:var(--accent-ink);">
                            <MatIcon name="support_agent" size=20 />
                        </div>
                        <div>
                            <div class="row gap-8">
                                <span style="font-weight:700;">"Customer Support Hotline"</span>
                                <span class="b-pill" style="background:rgba(16,185,129,0.16);color:var(--emerald);">"LIVE"</span>
                            </div>
                            <div class="text-muted" style="font-size:12px;">"Tap to call hotline or email support directly."</div>
                        </div>
                    </div>
                    <MatIcon name="chevron_right" size=19 color="var(--text-muted)" />
                </div>
            </div>

            // 8. Log Out Button
            <button
                class="btn-danger w-full btn-pill mb-16"
                style="height:52px;"
                on:click=move |_| show_logout_confirm.set(true)
            >
                <MatIcon name="logout" size=18 />
                "Log Out / Switch Account"
            </button>

            // 9. Footer Legal & Copyright
            <div class="row gap-10" style="justify-content:center;font-size:12px;">
                <button class="text-muted" on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Privacy))>"Privacy Policy"</button>
                <span class="text-muted">"•"</span>
                <button class="text-muted" on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Terms))>"Terms"</button>
                <span class="text-muted">"•"</span>
                <button class="text-muted" on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Security))>"Security"</button>
            </div>
            <div class="text-muted mt-8" style="text-align:center;font-size:11px;">
                {format!("© {} Blupp AI Inc. All rights reserved.", year)}
            </div>

            // Currency Selector Modal
            <Show when=move || show_currency_sheet.get()>
                <div class="modal-overlay" on:click=move |_| show_currency_sheet.set(false)>
                    <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                        <div class="sheet-grabber"></div>
                        <div class="row-between mb-14">
                            <div style="font-size:19px;font-weight:800;">"Select Base Currency"</div>
                            <button class="btn-icon" on:click=move |_| show_currency_sheet.set(false)><MatIcon name="close" size=18 /></button>
                        </div>
                        <div class="col gap-8">
                            {CurrencyManager::SUPPORTED_CURRENCIES.iter().map(|c| {
                                let code = c.code;
                                view! {
                                    <div
                                        class="b-card b-card-interactive row-between"
                                        style=move || if ctx.finance.with(|s| s.base_currency == code) {
                                            "padding:12px 14px;border-color:var(--accent);"
                                        } else {
                                            "padding:12px 14px;"
                                        }
                                        on:click=move |_| {
                                            ctx.set_currency(code);
                                            show_currency_sheet.set(false);
                                            ctx.toast_success(format!("Base currency switched to {}", code));
                                        }
                                    >
                                        <div class="row gap-10">
                                            <span style="font-size:20px;">{c.flag}</span>
                                            <div>
                                                <div style="font-weight:700;">{format!("{} — {} ({})", c.code, c.name, c.symbol)}</div>
                                                <div class="text-muted" style="font-size:11.5px;">
                                                    {if c.code == "MYR" { "1.00 MYR Base Rate".to_string() } else { format!("1 MYR ≈ {:.3} {}", c.rate_to_myr, c.code) }}
                                                </div>
                                            </div>
                                        </div>
                                        {move || (ctx.finance.with(|s| s.base_currency == code)).then(|| view! {
                                            <MatIcon name="check_circle" size=20 color="var(--accent-ink)" />
                                        })}
                                    </div>
                                }
                            }).collect_view()}
                        </div>
                    </div>
                </div>
            </Show>

            // About Modal
            <Show when=move || show_about.get()>
                <div class="modal-overlay centered" on:click=move |_| show_about.set(false)>
                    <div class="modal-sheet" style="max-width:420px;" on:click=|ev| ev.stop_propagation()>
                        <div class="row-between mb-12">
                            <div style="font-size:19px;font-weight:800;">"Blupp AI Financial Intelligence"</div>
                            <button class="btn-icon" on:click=move |_| show_about.set(false)><MatIcon name="close" size=18 /></button>
                        </div>
                        <p class="text-sec" style="font-size:13px;line-height:1.55;">
                            "Version 1.2.0 — Built natively in Rust & WebAssembly (Leptos) with Supabase cloud sync, Gemini AI reasoning, and full iOS Scriptable widget compatibility."
                        </p>
                        <div class="text-muted mb-14" style="font-size:12px;">"Contact: bluppbluppfinance@gmail.com"</div>
                        <button class="btn-accent w-full btn-pill" on:click=move |_| show_about.set(false)>"Close"</button>
                    </div>
                </div>
            </Show>

            // Log Out Confirm Dialog
            <Show when=move || show_logout_confirm.get()>
                <div class="modal-overlay centered" on:click=move |_| show_logout_confirm.set(false)>
                    <div class="modal-sheet" style="max-width:400px;" on:click=|ev| ev.stop_propagation()>
                        <div style="font-size:19px;font-weight:800;margin-bottom:8px;">"Log Out of Blupp?"</div>
                        <p class="text-sec" style="font-size:13px;margin:0 0 18px;">
                            "You can sign back in anytime to restore your synced accounts and transactions."
                        </p>
                        <div class="grid-2">
                            <button class="btn-secondary btn-pill" on:click=move |_| show_logout_confirm.set(false)>"Stay Logged In"</button>
                            <button class="btn-danger btn-pill" on:click=do_sign_out>"Log Out"</button>
                        </div>
                    </div>
                </div>
            </Show>
        </div>
    }
}
