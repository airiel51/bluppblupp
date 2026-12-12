use crate::components::ui::MatIcon;
use crate::state_ctx::{use_app_ctx, AppTab};
use blupp_core::*;
use leptos::prelude::*;

/// 2-Column Editorial Bento Hero (Warm Ivory Sparkline + Smoked Espresso Cycling Wallet).
#[component]
pub fn BluppLeatherWallet(on_open_accounts: Callback<()>) -> impl IntoView {
    let ctx = use_app_ctx();
    let active_idx = RwSignal::new(0usize);

    view! {
        <div class="bento-wallet-wrap">
            <div class="bento-ambient-glow"></div>

            // Left Card: Warm Ivory Sparkline Card
            <div class="bento-spark-card" on:click=move |_| on_open_accounts.run(())>
                <div style="position:relative;">
                    <svg viewBox="0 0 150 58" style="width:100%;height:54px;overflow:visible;">
                        <defs>
                            <linearGradient id="sparkFill" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" stop-color="#E58545" stop-opacity="0.28" />
                                <stop offset="100%" stop-color="#E58545" stop-opacity="0.0" />
                            </linearGradient>
                        </defs>
                        <path
                            d="M 2 46 Q 28 38, 48 40 T 95 24 T 148 10 L 148 56 L 2 56 Z"
                            fill="url(#sparkFill)"
                        />
                        <path
                            d="M 2 46 Q 28 38, 48 40 T 95 24 T 148 10"
                            fill="none"
                            stroke="#E58545"
                            stroke-width="2.6"
                            stroke-linecap="round"
                        />
                        <circle cx="148" cy="10" r="4" fill="#E58545" />
                    </svg>
                    {move || {
                        let s = ctx.finance.get();
                        let pct_used = if s.monthly_spending_budget > 0.0 {
                            (s.total_expenses_this_month() / s.monthly_spending_budget * 100.0).clamp(0.0, 999.0)
                        } else {
                            0.0
                        };
                        let left_pct = (100.0 - pct_used).max(0.0);
                        view! {
                            <span style="position:absolute;top:0;right:0;background:#E58545;color:#1A110C;font-size:10.5px;font-weight:800;padding:3px 8px;border-radius:999px;">
                                {format!("+{:.1}%", left_pct)}
                            </span>
                        }
                    }}
                </div>
                <div style="font-size:13px;font-weight:700;line-height:1.3;color:#1A110C;">
                    {move || {
                        let s = ctx.finance.get();
                        if s.monthly_spending_budget > 0.0 {
                            let pct = (s.total_expenses_this_month() / s.monthly_spending_budget * 100.0).round() as i32;
                            format!("You spend {}% of monthly budget", pct)
                        } else {
                            "Track your daily spending pace".to_string()
                        }
                    }}
                </div>
            </div>

            // Right Card: Smoked Espresso Interactive Cycling Wallet
            <div
                class="bento-espresso-card"
                on:click=move |_| {
                    let count = ctx.finance.with_untracked(|s| s.bank_accounts.len());
                    if count > 1 {
                        active_idx.update(|i| *i = (*i + 1) % count);
                    } else {
                        on_open_accounts.run(());
                    }
                }
            >
                <div class="row-between">
                    <div style="width:32px;height:32px;border-radius:50%;background:rgba(229,133,69,0.22);color:#F4A86A;display:flex;align-items:center;justify-content:center;">
                        <MatIcon name="account_balance_wallet" size=17 />
                    </div>
                    <span style="font-size:10.5px;color:rgba(245,241,235,0.55);font-weight:600;">
                        {move || {
                            let n = ctx.finance.with(|s| s.bank_accounts.len());
                            if n > 1 {
                                format!("Wallet {} of {}", (active_idx.get() % n) + 1, n)
                            } else {
                                "Active wallet".to_string()
                            }
                        }}
                    </span>
                </div>
                {move || {
                    let s = ctx.finance.get();
                    let bank = if s.bank_accounts.is_empty() {
                        None
                    } else {
                        Some(&s.bank_accounts[active_idx.get() % s.bank_accounts.len()])
                    };
                    let title = bank.map(|b| b.name.clone()).unwrap_or_else(|| "Link a Wallet".into());
                    let bal_str = if s.is_net_worth_hidden {
                        "••••••".to_string()
                    } else {
                        s.format_currency(bank.map(|b| b.balance).unwrap_or(s.total_bank_balance()))
                    };
                    view! {
                        <div>
                            <div class="truncate" style="font-size:14px;font-weight:700;color:#F5F1EB;">{title}</div>
                            <div class="serif-num" style="font-size:19px;color:#F4A86A;margin-top:4px;">{bal_str}</div>
                        </div>
                    }
                }}
            </div>
        </div>
    }
}

/// 3 Stacked Subtly Tilted Editorial Cards (`BluppAccountTilesStrip`).
#[component]
pub fn BluppAccountTilesStrip(on_open_accounts: Callback<()>) -> impl IntoView {
    let ctx = use_app_ctx();
    let selected = RwSignal::new(0usize);

    view! {
        <div class="tilted-tiles-stack">
            {move || {
                let s = ctx.finance.get();
                let banks = s.total_bank_balance();
                let inv = s.total_investments_and_savings();
                let gross = (banks + inv).max(1.0);
                let bank_pct = ((banks / gross) * 100.0).round() as i32;
                let inv_pct = ((inv / gross) * 100.0).round() as i32;
                let spent = s.total_expenses_this_month();
                let pace_pct = if s.monthly_spending_budget > 0.0 {
                    ((spent / s.monthly_spending_budget) * 100.0).clamp(0.0, 999.0).round() as i32
                } else {
                    0
                };
                let hide = s.is_net_worth_hidden;
                let banks_txt = if hide { "••••".into() } else { s.format_currency(banks) };
                let inv_txt = if hide { "••••".into() } else { s.format_currency(inv) };
                let spent_txt = if hide { "••••".into() } else { s.format_currency(spent) };

                view! {
                    <div
                        class=move || if selected.get() == 0 { "tilted-tile ivory selected" } else { "tilted-tile ivory" }
                        on:click=move |_| { selected.set(0); on_open_accounts.run(()); }
                    >
                        <div>
                            <div style="font-size:15px;font-weight:800;">"Main Wallets"</div>
                            <div style="font-size:12px;opacity:0.72;margin-top:2px;">{format!("Total: {}", banks_txt)}</div>
                        </div>
                        <div class="serif-num" style="font-size:32px;">
                            {bank_pct}<span style="font-size:22px;opacity:0.55;">"%"</span>
                        </div>
                    </div>

                    <div
                        class=move || if selected.get() == 1 { "tilted-tile espresso selected" } else { "tilted-tile espresso" }
                        on:click=move |_| { selected.set(1); on_open_accounts.run(()); }
                    >
                        <div>
                            <div style="font-size:15px;font-weight:800;">"Investments"</div>
                            <div style="font-size:12px;opacity:0.72;margin-top:2px;">{format!("Total: {}", inv_txt)}</div>
                        </div>
                        <div class="serif-num" style="font-size:32px;">
                            {inv_pct}<span style="font-size:22px;opacity:0.55;">"%"</span>
                        </div>
                    </div>

                    <div
                        class=move || if selected.get() == 2 { "tilted-tile copper selected" } else { "tilted-tile copper" }
                        on:click=move |_| { selected.set(2); ctx.open_tab(AppTab::Analytics); }
                    >
                        <div>
                            <div style="font-size:15px;font-weight:800;">"Monthly Pace"</div>
                            <div style="font-size:12px;opacity:0.86;margin-top:2px;">{format!("Spent: {}", spent_txt)}</div>
                        </div>
                        <div class="serif-num" style="font-size:32px;">
                            {pace_pct}<span style="font-size:22px;opacity:0.72;">"%"</span>
                        </div>
                    </div>
                }
            }}
        </div>
    }
}

fn bank_card_gradient(name: &str, color: u32) -> (String, &'static str, &'static str, bool, bool) {
    let lower = name.to_lowercase();
    if lower.contains("rhb") {
        (
            "linear-gradient(135deg, #DDF1FA 0%, #93D1EC 60%, #4DA6D6 100%)".to_string(),
            "VISA",
            "MySISWA DEBIT",
            false,
            true,
        )
    } else if lower.contains("maybank") {
        (
            "linear-gradient(135deg, #2A2208 0%, #7C5C00 50%, #D4A100 100%)".to_string(),
            "VISA",
            "PLATINUM DEBIT",
            true,
            false,
        )
    } else if lower.contains("cimb") {
        (
            "linear-gradient(135deg, #2B090C 0%, #8E1117 55%, #C81922 100%)".to_string(),
            "MASTERCARD",
            "WORLD DEBIT",
            false,
            false,
        )
    } else if lower.contains("islam") || lower.contains("muamalat") {
        (
            "linear-gradient(135deg, #2A0B0E 0%, #6B1419 55%, #991B1B 100%)".to_string(),
            "VISA",
            "VISA DEBIT-i",
            true,
            false,
        )
    } else if lower.contains("gx") {
        (
            "linear-gradient(135deg, #1E1038 0%, #5B21B6 55%, #8B5CF6 100%)".to_string(),
            "MASTERCARD",
            "GX CARD",
            false,
            false,
        )
    } else if lower.contains("touch") || lower.contains("tng") {
        (
            "linear-gradient(135deg, #062845 0%, #0369A1 55%, #0284C7 100%)".to_string(),
            "VISA",
            "VISA PREPAID",
            false,
            false,
        )
    } else {
        let base = argb_to_css_hex(color);
        (
            format!("linear-gradient(135deg, #1B1512 0%, {} 100%)", base),
            "VISA",
            "DEBIT CARD",
            true,
            false,
        )
    }
}

/// Interactive Malaysian Bank Card Deck (`BluppBankWallet`).
#[component]
pub fn BluppBankWallet(
    on_manage: Callback<BankAccount>,
    on_add_money: Callback<BankAccount>,
    on_minus_money: Callback<BankAccount>,
    on_add_card: Callback<()>,
) -> impl IntoView {
    let ctx = use_app_ctx();
    let active_idx = RwSignal::new(0usize);

    view! {
        <div>
            {move || {
                let s = ctx.finance.get();
                let accounts = if s.bank_accounts.is_empty() {
                    vec![BankAccount {
                        id: "placeholder".into(),
                        name: "Maybank".into(),
                        account_number: "•••• 8888".into(),
                        balance: 0.0,
                        color: 0xFFFFB800,
                        icon: "account_balance".into(),
                    }]
                } else {
                    s.bank_accounts.clone()
                };
                let idx = active_idx.get() % accounts.len();
                let bank = accounts[idx].clone();
                let is_placeholder = bank.id == "placeholder";
                let (bg, network, tier, gold_chip, light_text_inv) =
                    bank_card_gradient(&bank.name, bank.color);
                let fg = if light_text_inv { "#0F172A" } else { "#FFFFFF" };
                let card_style = format!("background:{};color:{};", bg, fg);
                let holder = if s.user_name.is_empty() {
                    "BLUPP MEMBER".to_string()
                } else {
                    s.user_name.to_uppercase()
                };
                let bal_str = s.format_currency(bank.balance);

                let bank_manage = bank.clone();
                let bank_add = bank.clone();
                let bank_minus = bank.clone();

                view! {
                    <div class="bank-card-stage" style=card_style>
                        // Subtle geometric watermark
                        <svg viewBox="0 0 320 180" style="position:absolute;inset:0;width:100%;height:100%;opacity:0.12;pointer-events:none;">
                            <circle cx="260" cy="40" r="85" fill="none" stroke="currentColor" stroke-width="18" />
                            <circle cx="295" cy="145" r="65" fill="none" stroke="currentColor" stroke-width="10" />
                            <line x1="-20" y1="140" x2="180" y2="-20" stroke="currentColor" stroke-width="24" />
                        </svg>

                        // Top Row: Brand pill + palette + network
                        <div class="row-between" style="position:relative;z-index:2;">
                            <div class="row gap-8">
                                <span style="background:rgba(0,0,0,0.28);padding:5px 11px;border-radius:999px;font-size:12px;font-weight:700;backdrop-filter:blur(6px);">
                                    {bank.name.clone()}
                                </span>
                                {(!is_placeholder).then(|| {
                                    let bm = bank_manage.clone();
                                    view! {
                                        <button
                                            title="Manage card & colour"
                                            style="width:28px;height:28px;border-radius:50%;background:rgba(0,0,0,0.28);color:inherit;display:inline-flex;align-items:center;justify-content:center;"
                                            on:click=move |_| on_manage.run(bm.clone())
                                        >
                                            <MatIcon name="palette" size=15 />
                                        </button>
                                    }
                                })}
                            </div>
                            <div class="row gap-8">
                                <span class="mono" style="font-size:12px;opacity:0.85;">{bank.account_number.clone()}</span>
                                <span style="font-weight:900;font-style:italic;letter-spacing:0.06em;font-size:14px;">{network}</span>
                            </div>
                        </div>

                        // Middle Row: EMV Chip + Balance + Quick Add / Minus
                        <div class="row-between mt-12" style="position:relative;z-index:2;gap:10px;flex-wrap:wrap;">
                            <div class="row gap-12">
                                <div class=if gold_chip { "bank-card-chip" } else { "bank-card-chip silver" }></div>
                                <div>
                                    <div style="font-size:10.5px;opacity:0.75;letter-spacing:0.06em;">"AVAILABLE BALANCE"</div>
                                    <div class="serif-num" style="font-size:24px;line-height:1.15;">{bal_str}</div>
                                </div>
                            </div>

                            {(!is_placeholder).then(|| {
                                let ba = bank_add.clone();
                                let bm = bank_minus.clone();
                                view! {
                                    <div class="row gap-6">
                                        <button
                                            style="background:rgba(255,255,255,0.2);color:inherit;border:1px solid rgba(255,255,255,0.3);border-radius:999px;padding:6px 12px;font-size:11.5px;font-weight:700;"
                                            on:click=move |_| on_add_money.run(ba.clone())
                                        >
                                            "+ Add"
                                        </button>
                                        <button
                                            style="background:rgba(0,0,0,0.34);color:inherit;border:1px solid rgba(255,255,255,0.24);border-radius:999px;padding:6px 12px;font-size:11.5px;font-weight:700;"
                                            on:click=move |_| on_minus_money.run(bm.clone())
                                        >
                                            "- Minus"
                                        </button>
                                    </div>
                                }
                            })}
                        </div>

                        // Bottom Row: Holder, Expires, Tier
                        <div class="row gap-16 mt-16" style="position:relative;z-index:2;padding-right:112px;">
                            <div>
                                <div style="font-size:9px;opacity:0.68;letter-spacing:0.08em;">"CARDHOLDER"</div>
                                <div class="truncate" style="font-size:11.5px;font-weight:700;max-width:130px;">{holder}</div>
                            </div>
                            <div>
                                <div style="font-size:9px;opacity:0.68;letter-spacing:0.08em;">"TIER"</div>
                                <div style="font-size:11px;font-weight:700;">{tier}</div>
                            </div>
                        </div>

                        // Docked bottom-right Add Card pill
                        <button
                            class="bank-card-cutout-btn"
                            on:click=move |_| on_add_card.run(())
                        >
                            <MatIcon name="add" size=15 />
                            "Add Card"
                        </button>
                    </div>

                    // Horizontal bank selector chips
                    {(!s.bank_accounts.is_empty()).then(|| {
                        let list = s.bank_accounts.clone();
                        view! {
                            <div class="bank-selector-row">
                                {list.into_iter().enumerate().map(|(i, b)| {
                                    let is_active = i == idx;
                                    let dot = format!("width:8px;height:8px;border-radius:50%;background:{};", argb_to_css_hex(b.color));
                                    let bal = s.format_currency(b.balance);
                                    let b_id = b.id.clone();
                                    view! {
                                        <button
                                            class=if is_active { "bank-chip active" } else { "bank-chip" }
                                            on:click=move |_| {
                                                active_idx.set(i);
                                                ctx.finance.update(|st| st.selected_bank_id = Some(b_id.clone()));
                                            }
                                        >
                                            <span style=dot></span>
                                            <span>{b.name}</span>
                                            <span class="text-muted tabular">{bal}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    })}
                }
            }}
        </div>
    }
}
