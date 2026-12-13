use crate::components::ui::MatIcon;
use crate::state_ctx::{use_app_ctx, AppTab};
use blupp_core::*;
use leptos::prelude::*;

/// 2-Column Editorial Bento Hero (Warm Ivory Budget Sparkline + Smoked Espresso Cycling Wallet).
#[component]
pub fn BluppLeatherWallet(on_open_accounts: Callback<()>) -> impl IntoView {
    let ctx = use_app_ctx();
    let active_idx = RwSignal::new(0usize);

    view! {
        <div class="bento-wallet-wrap">
            // Left Card: Warm Ivory Pace Sparkline
            <button
                type="button"
                class="bento-spark-card"
                on:click=move |_| on_open_accounts.run(())
            >
                <div style="position:relative;width:100%;">
                    <svg viewBox="0 0 150 58" aria-hidden="true" style="width:100%;height:54px;overflow:visible;display:block;">
                        <defs>
                            <linearGradient id="sparkFill" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" style="stop-color:var(--color-accent);stop-opacity:0.26;" />
                                <stop offset="100%" style="stop-color:var(--color-accent);stop-opacity:0;" />
                            </linearGradient>
                        </defs>
                        <path
                            d="M 2 46 Q 28 38, 48 40 T 95 24 T 148 10 L 148 56 L 2 56 Z"
                            fill="url(#sparkFill)"
                        />
                        <path
                            d="M 2 46 Q 28 38, 48 40 T 95 24 T 148 10"
                            fill="none"
                            style="stroke:var(--color-accent);"
                            stroke-width="2.6"
                            stroke-linecap="round"
                        />
                        <circle cx="148" cy="10" r="4" style="fill:var(--color-accent);" />
                    </svg>
                    {move || ctx.finance.with(|s| {
                        let pct_used = if s.monthly_spending_budget > 0.0 {
                            (s.total_expenses_this_month() / s.monthly_spending_budget * 100.0)
                                .clamp(0.0, 999.0)
                        } else {
                            0.0
                        };
                        let left_pct = (100.0 - pct_used).max(0.0);
                        view! {
                            <span style="position:absolute;top:0;right:0;background:var(--color-espresso-ink);color:var(--color-cream);font-size:var(--text-xs);font-weight:700;padding:2px 8px;border-radius:var(--radius-xs);">
                                {format!("{:.0}% left", left_pct)}
                            </span>
                        }
                    })}
                </div>
                <div style="font-size:var(--text-sm);font-weight:700;line-height:1.35;color:var(--color-espresso-ink);">
                    {move || ctx.finance.with(|s| {
                        if s.monthly_spending_budget > 0.0 {
                            let pct = (s.total_expenses_this_month() / s.monthly_spending_budget * 100.0).round() as i32;
                            format!("{}% of monthly budget used", pct)
                        } else {
                            "Set a monthly budget to track pace".to_string()
                        }
                    })}
                </div>
            </button>

            // Right Card: Smoked Espresso Cycling Wallet
            <button
                type="button"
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
                <div class="row-between w-full">
                    <div style="width:32px;height:32px;border-radius:var(--radius-xs);background:var(--color-accent-tint);color:var(--color-accent-text);display:flex;align-items:center;justify-content:center;">
                        <MatIcon name="account_balance_wallet" size=18 />
                    </div>
                    <span style="font-size:var(--text-xs);color:var(--color-ivory-muted-on-dark);font-weight:600;">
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
                    let cur_idx = active_idx.get();
                    ctx.finance.with(|s| {
                        let bank = if s.bank_accounts.is_empty() {
                            None
                        } else {
                            Some(&s.bank_accounts[cur_idx % s.bank_accounts.len()])
                        };
                        let title = bank.map(|b| b.name.clone()).unwrap_or_else(|| "Link a wallet".into());
                        let bal_str = if s.is_net_worth_hidden {
                            "Hidden".to_string()
                        } else {
                            s.format_currency(bank.map(|b| b.balance).unwrap_or(s.total_bank_balance()))
                        };
                        view! {
                            <div class="w-full min-w-0">
                                <div class="truncate" style="font-size:var(--text-md);font-weight:700;color:var(--color-ivory-on-dark);">
                                    {title}
                                </div>
                                <div class="serif-num" style="font-size:20px;color:var(--color-accent-text);margin-top:4px;">
                                    {bal_str}
                                </div>
                            </div>
                        }
                    })
                }}
            </button>
        </div>
    }
}

/// 3 Balanced Allocation Summary Tiles (`BluppAccountTilesStrip`).
#[component]
pub fn BluppAccountTilesStrip(on_open_accounts: Callback<()>) -> impl IntoView {
    let ctx = use_app_ctx();
    let selected = RwSignal::new(0usize);

    view! {
        <div class="allocation-stack">
            {move || ctx.finance.with(|s| {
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
                let banks_txt = if hide { "Hidden".into() } else { s.format_currency(banks) };
                let inv_txt = if hide { "Hidden".into() } else { s.format_currency(inv) };
                let spent_txt = if hide { "Hidden".into() } else { s.format_currency(spent) };

                view! {
                    <button
                        type="button"
                        class=move || if selected.get() == 0 { "alloc-tile ivory selected" } else { "alloc-tile ivory" }
                        on:click=move |_| { selected.set(0); on_open_accounts.run(()); }
                    >
                        <div class="min-w-0">
                            <div style="font-size:var(--text-sm);font-weight:700;">"Cash wallets"</div>
                            <div class="tabular truncate" style="font-size:var(--text-xs);opacity:0.75;margin-top:2px;">
                                {banks_txt}
                            </div>
                        </div>
                        <div class="serif-num" style="font-size:26px;">
                            {bank_pct}<span style="font-size:16px;opacity:0.55;">"%"</span>
                        </div>
                    </button>

                    <button
                        type="button"
                        class=move || if selected.get() == 1 { "alloc-tile espresso selected" } else { "alloc-tile espresso" }
                        on:click=move |_| { selected.set(1); on_open_accounts.run(()); }
                    >
                        <div class="min-w-0">
                            <div style="font-size:var(--text-sm);font-weight:700;">"Investments"</div>
                            <div class="tabular truncate" style="font-size:var(--text-xs);opacity:0.75;margin-top:2px;">
                                {inv_txt}
                            </div>
                        </div>
                        <div class="serif-num" style="font-size:26px;">
                            {inv_pct}<span style="font-size:16px;opacity:0.55;">"%"</span>
                        </div>
                    </button>

                    <button
                        type="button"
                        class=move || if selected.get() == 2 { "alloc-tile selected" } else { "alloc-tile" }
                        on:click=move |_| { selected.set(2); ctx.open_tab(AppTab::Analytics); }
                    >
                        <div class="min-w-0">
                            <div style="font-size:var(--text-sm);font-weight:700;">"Monthly pace"</div>
                            <div class="tabular truncate text-muted" style="font-size:var(--text-xs);margin-top:2px;">
                                {spent_txt}
                            </div>
                        </div>
                        <div class="serif-num text-accent" style="font-size:26px;">
                            {pace_pct}<span style="font-size:16px;opacity:0.65;">"%"</span>
                        </div>
                    </button>
                }
            })}
        </div>
    }
}

fn bank_card_gradient(name: &str, color: u32) -> (String, &'static str, &'static str, bool, bool) {
    let lower = name.to_lowercase();
    if lower.contains("rhb") {
        (
            "linear-gradient(135deg, #DDF1FA 0%, #93D1EC 60%, #4DA6D6 100%)".to_string(),
            "Visa",
            "MySiswa Debit",
            false,
            true,
        )
    } else if lower.contains("maybank") {
        (
            "linear-gradient(135deg, #2A2208 0%, #7C5C00 50%, #B88A00 100%)".to_string(),
            "Visa",
            "Platinum Debit",
            true,
            false,
        )
    } else if lower.contains("cimb") {
        (
            "linear-gradient(135deg, #2B090C 0%, #8E1117 55%, #B71820 100%)".to_string(),
            "Mastercard",
            "World Debit",
            false,
            false,
        )
    } else if lower.contains("islam") || lower.contains("muamalat") {
        (
            "linear-gradient(135deg, #2A0B0E 0%, #6B1419 55%, #991B1B 100%)".to_string(),
            "Visa",
            "Visa Debit-i",
            true,
            false,
        )
    } else if lower.contains("gx") {
        (
            "linear-gradient(135deg, #1E1038 0%, #5B21B6 55%, #7C3AED 100%)".to_string(),
            "Mastercard",
            "GX Card",
            false,
            false,
        )
    } else if lower.contains("touch") || lower.contains("tng") {
        (
            "linear-gradient(135deg, #062845 0%, #0369A1 55%, #0284C7 100%)".to_string(),
            "Visa",
            "Visa Prepaid",
            false,
            false,
        )
    } else {
        let base = argb_to_css_hex(color);
        (
            format!("linear-gradient(135deg, #1B1512 0%, {} 100%)", base),
            "Visa",
            "Debit Card",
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
                let cur_idx = active_idx.get();
                ctx.finance.with(|s| {
                let accounts = if s.bank_accounts.is_empty() {
                    vec![BankAccount {
                        id: "placeholder".into(),
                        name: "Maybank".into(),
                        account_number: "**** 8888".into(),
                        balance: 0.0,
                        color: 0xFFFFB800,
                        icon: "account_balance".into(),
                    }]
                } else {
                    s.bank_accounts.clone()
                };
                let idx = cur_idx % accounts.len();
                let bank = accounts[idx].clone();
                let is_placeholder = bank.id == "placeholder";
                let (bg, network, tier, gold_chip, light_text_inv) =
                    bank_card_gradient(&bank.name, bank.color);
                let fg = if light_text_inv {
                    "var(--color-espresso-ink)"
                } else {
                    "var(--color-ivory-on-dark)"
                };
                let card_style = format!("background:{};color:{};", bg, fg);
                let holder = if s.user_name.is_empty() {
                    "Blupp Member".to_string()
                } else {
                    s.user_name.clone()
                };
                let bal_str = s.format_currency(bank.balance);

                let bank_manage = bank.clone();
                let bank_add = bank.clone();
                let bank_minus = bank.clone();

                view! {
                    <div class="bank-card-stage" style=card_style>
                        <svg viewBox="0 0 320 180" aria-hidden="true" style="position:absolute;inset:0;width:100%;height:100%;opacity:0.10;pointer-events:none;">
                            <circle cx="260" cy="40" r="85" fill="none" stroke="currentColor" stroke-width="18" />
                            <circle cx="295" cy="145" r="65" fill="none" stroke="currentColor" stroke-width="10" />
                            <line x1="-20" y1="140" x2="180" y2="-20" stroke="currentColor" stroke-width="24" />
                        </svg>

                        // Top Row: Brand pill + edit button + network
                        <div class="row-between" style="position:relative;z-index:2;">
                            <div class="row gap-xs">
                                <span class="bank-card-overlay-pill">{bank.name.clone()}</span>
                                {(!is_placeholder).then(|| {
                                    let bm = bank_manage.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class="bank-card-action-dark"
                                            aria-label="Edit card details"
                                            style="width:36px;padding:0;display:inline-flex;align-items:center;justify-content:center;"
                                            on:click=move |_| on_manage.run(bm.clone())
                                        >
                                            <MatIcon name="palette" size=16 />
                                        </button>
                                    }
                                })}
                            </div>
                            <div class="row gap-xs">
                                <span class="mono" style="font-size:var(--text-xs);opacity:0.86;">{bank.account_number.clone()}</span>
                                <span style="font-weight:700;font-style:italic;font-size:var(--text-sm);">{network}</span>
                            </div>
                        </div>

                        // Middle Row: EMV Chip + Balance + Quick Add / Minus
                        <div class="row-between mt-md" style="position:relative;z-index:2;gap:var(--space-sm);flex-wrap:wrap;">
                            <div class="row gap-sm">
                                <div class=if gold_chip { "bank-card-chip" } else { "bank-card-chip silver" }></div>
                                <div>
                                    <div style="font-size:var(--text-xs);opacity:0.80;">"Available balance"</div>
                                    <div class="serif-num" style="font-size:24px;line-height:1.15;">{bal_str}</div>
                                </div>
                            </div>

                            {(!is_placeholder).then(|| {
                                let ba = bank_add.clone();
                                let bm = bank_minus.clone();
                                view! {
                                    <div class="row gap-xs">
                                        <button
                                            type="button"
                                            class="bank-card-action-light"
                                            on:click=move |_| on_add_money.run(ba.clone())
                                        >
                                            "+ Add"
                                        </button>
                                        <button
                                            type="button"
                                            class="bank-card-action-dark"
                                            on:click=move |_| on_minus_money.run(bm.clone())
                                        >
                                            "- Subtract"
                                        </button>
                                    </div>
                                }
                            })}
                        </div>

                        // Bottom Row: Holder and Tier
                        <div class="row gap-md mt-md" style="position:relative;z-index:2;padding-right:116px;">
                            <div class="min-w-0">
                                <div style="font-size:var(--text-xs);opacity:0.74;">"Cardholder"</div>
                                <div class="truncate" style="font-size:var(--text-xs);font-weight:700;max-width:140px;">{holder}</div>
                            </div>
                            <div>
                                <div style="font-size:var(--text-xs);opacity:0.74;">"Tier"</div>
                                <div style="font-size:var(--text-xs);font-weight:700;">{tier}</div>
                            </div>
                        </div>

                        // Bottom-right Add Card control
                        <button
                            type="button"
                            class="bank-card-action-corner"
                            on:click=move |_| on_add_card.run(())
                        >
                            <MatIcon name="add" size=15 />
                            <span>"Add card"</span>
                        </button>
                    </div>

                    // Bank selector chips
                    {(!s.bank_accounts.is_empty()).then(|| {
                        let list = s.bank_accounts.clone();
                        view! {
                            <div class="chip-row mt-sm">
                                {list.into_iter().enumerate().map(|(i, b)| {
                                    let is_active = i == idx;
                                    let dot = format!(
                                        "width:8px;height:8px;border-radius:50%;background:{};flex-shrink:0;",
                                        argb_to_css_hex(b.color)
                                    );
                                    let bal = s.format_currency(b.balance);
                                    let b_id = b.id.clone();
                                    view! {
                                        <button
                                            type="button"
                                            class=if is_active { "filter-chip active" } else { "filter-chip" }
                                            on:click=move |_| {
                                                active_idx.set(i);
                                                ctx.finance.update(|st| st.selected_bank_id = Some(b_id.clone()));
                                            }
                                        >
                                            <span style=dot aria-hidden="true"></span>
                                            <span>{b.name}</span>
                                            <span class="text-muted tabular">{bal}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        }
                    })}
                }
                })
            }}
        </div>
    }
}
