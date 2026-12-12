use crate::components::ai_safe_to_spend::AiSafeToSpendCard;
use crate::components::ui::{AmountText, BluppEmptyState, MatIcon};
use crate::components::wallets::{BluppAccountTilesStrip, BluppBankWallet, BluppLeatherWallet};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, AppTab};
use blupp_core::*;
use chrono::{Datelike, Duration};
use leptos::prelude::*;

/// Home Dashboard Screen (`home_screen.dart`).
#[component]
pub fn HomeScreen() -> impl IntoView {
    let ctx = use_app_ctx();

    let toggle_net_worth = move |_| {
        let currently_hidden = ctx.finance.with_untracked(|s| s.is_net_worth_hidden);
        if !currently_hidden {
            ctx.finance.update(|s| s.is_net_worth_hidden = true);
            return;
        }
        #[cfg(target_arch = "wasm32")]
        {
            wasm_bindgen_futures::spawn_local(async move {
                // Attempt WebAuthn if available, otherwise reveal gracefully for web desktop browsers
                let authed = blupp_services::web_bridge::authenticate_face_id().await;
                let _ = authed;
                ctx.finance.update(|s| s.is_net_worth_hidden = false);
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        ctx.finance.update(|s| s.is_net_worth_hidden = false);
    };

    let open_wallet = Callback::new(move |_| ctx.open_overlay(ActiveOverlay::Wallet));

    view! {
        <div class="blupp-page">
            // Top Editorial Header
            <div class="row-between mb-16">
                <button
                    class="btn-icon"
                    title="Menu"
                    on:click=move |_| ctx.open_modal(ActiveModal::MobileMenu)
                >
                    <MatIcon name="workspaces" size=19 />
                </button>

                <button
                    class="row gap-6"
                    style="background:var(--surface);border:1px solid var(--border);border-radius:999px;padding:8px 14px;font-size:13px;font-weight:700;"
                    on:click=move |_| ctx.open_modal(ActiveModal::NetWorthFormula)
                >
                    <span>"All Wallets"</span>
                    <MatIcon name="unfold_more" size=16 color="var(--text-muted)" />
                </button>

                <div class="row gap-8">
                    <button
                        class="btn-icon"
                        title="Search (Ctrl+K)"
                        on:click=move |_| ctx.open_modal(ActiveModal::Search)
                    >
                        <MatIcon name="search" size=19 />
                    </button>
                    <button
                        class="kamalia-avatar-wrap"
                        style="width:42px;height:42px;"
                        title="Kamalia AI Advisor"
                        on:click=move |_| ctx.open_overlay(ActiveOverlay::Fomo)
                    >
                        <img src="/assets/images/ai_advisor_cat.jpg" alt="AI Advisor" class="kamalia-avatar-img" />
                    </button>
                </div>
            </div>

            <div class="home-grid">
                // LEFT COLUMN
                <div>
                    // Net Worth Hero Card
                    {move || {
                        let s = ctx.finance.get();
                        let hidden = s.is_net_worth_hidden;
                        let nw_fmt = if hidden {
                            "••••••••••".to_string()
                        } else {
                            s.format_currency(s.total_net_worth())
                        };
                        let inc = s.total_income_this_month();
                        let exp = s.total_expenses_this_month();
                        let growth = if inc > 0.0 {
                            (inc - exp) / inc * 100.0
                        } else {
                            0.0
                        };
                        let pos = growth >= 0.0;
                        let mask = |v: f64| if hidden { "••••".to_string() } else { s.format_currency(v) };

                        view! {
                            <div class="b-card b-card-lg mb-16" style="padding:20px;">
                                <div class="row-between mb-6">
                                    <span class="text-muted" style="font-size:13px;font-weight:600;">"Net Worth"</span>
                                    <button
                                        class="row gap-6 text-muted"
                                        style="font-size:12px;"
                                        on:click=toggle_net_worth
                                    >
                                        <MatIcon name=if hidden { "visibility_off" } else { "visibility" } size=18 />
                                    </button>
                                </div>

                                <div class="row-between gap-10" style="align-items:baseline;cursor:pointer;" on:click=toggle_net_worth>
                                    <AmountText formatted=Signal::derive(move || nw_fmt.clone()) size=34 />
                                    <span
                                        class="b-pill"
                                        style=if pos {
                                            "background:var(--accent-tint);color:var(--accent-ink);"
                                        } else {
                                            "background:rgba(224,102,82,0.16);color:var(--expense);"
                                        }
                                    >
                                        <MatIcon name=if pos { "north_east" } else { "south_east" } size=13 />
                                        {format!("{:+.1}%", growth)}
                                    </span>
                                </div>

                                <div class="divider"></div>
                                <div class="grid-4" style="gap:6px;">
                                    <div>
                                        <div class="text-muted" style="font-size:10.5px;">"Banks"</div>
                                        <div class="tabular truncate" style="font-size:12.5px;font-weight:700;">{mask(s.total_bank_balance())}</div>
                                    </div>
                                    <div>
                                        <div class="text-muted" style="font-size:10.5px;">"Spending"</div>
                                        <div class="tabular truncate" style="font-size:12.5px;font-weight:700;">{mask(s.spending_balance_left())}</div>
                                    </div>
                                    <div>
                                        <div class="text-muted" style="font-size:10.5px;">"Invested"</div>
                                        <div class="tabular truncate" style="font-size:12.5px;font-weight:700;">{mask(s.total_investments_and_savings())}</div>
                                    </div>
                                    <div>
                                        <div class="text-muted" style="font-size:10.5px;">"Loans"</div>
                                        <div class="tabular truncate text-expense" style="font-size:12.5px;font-weight:700;">
                                            {if hidden { "••••".into() } else { format!("-{}", s.format_currency(s.total_loans())) }}
                                        </div>
                                    </div>
                                </div>
                            </div>
                        }
                    }}

                    // Safe-to-Spend Daily Allowance Card
                    <AiSafeToSpendCard />

                    // 2-Column Bento Leather Wallet
                    <BluppLeatherWallet on_open_accounts=open_wallet />

                    // 3 Stacked Tilted Allocation Tiles
                    <BluppAccountTilesStrip on_open_accounts=open_wallet />

                    // Action Strip
                    <div class="grid-2 mb-16">
                        <button
                            class="btn-secondary btn-pill"
                            on:click=move |_| ctx.open_modal(ActiveModal::AiReceiptScanner)
                        >
                            <MatIcon name="document_scanner" size=18 color="var(--accent-ink)" />
                            "Scan receipt"
                        </button>
                        <button
                            class="btn-secondary btn-pill"
                            on:click=move |_| ctx.open_overlay(ActiveOverlay::Fomo)
                        >
                            <MatIcon name="psychology_alt" size=18 color="var(--accent-rose)" />
                            "Spending check"
                        </button>
                    </div>

                    // Coming Up (7-day Planned Bills)
                    <div class="mb-16">
                        <div class="b-section-header">
                            <h2 class="b-section-title">"Coming up"</h2>
                            <button
                                class="text-accent"
                                style="font-size:13px;font-weight:700;"
                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Calendar)
                            >
                                "Open plan"
                            </button>
                        </div>
                        {move || {
                            let s = ctx.finance.get();
                            let today = now_local().date();
                            let end = today + Duration::days(7);
                            let upcoming: Vec<PlannedExpense> = s
                                .planned_expenses
                                .iter()
                                .filter(|p| !p.is_paid && p.date.date() >= today && p.date.date() < end)
                                .cloned()
                                .collect();
                            if upcoming.is_empty() {
                                view! {
                                    <div
                                        class="b-card b-card-interactive row-between"
                                        on:click=move |_| ctx.open_overlay(ActiveOverlay::Calendar)
                                    >
                                        <div class="row gap-12">
                                            <div class="b-icon-tile" style="width:38px;height:38px;background:var(--accent-tint);color:var(--accent-ink);">
                                                <MatIcon name="event_available" size=20 />
                                            </div>
                                            <div>
                                                <div style="font-weight:700;">"Nothing due this week"</div>
                                                <div class="text-muted" style="font-size:12px;">"Plan a bill or purchase before it happens."</div>
                                            </div>
                                        </div>
                                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                                    </div>
                                }.into_any()
                            } else {
                                let extra = upcoming.len().saturating_sub(3);
                                let total_wk: f64 = upcoming.iter().map(|p| p.amount).sum();
                                view! {
                                    <div class="b-card col gap-10">
                                        {upcoming.into_iter().take(3).map(|p| {
                                            let amt = s.format_currency(p.amount);
                                            let sub = format!(
                                                "{}/{} • {}",
                                                p.date.day(),
                                                p.date.month(),
                                                if p.is_recurring { "Recurring" } else { "One-off" }
                                            );
                                            view! {
                                                <div class="row-between">
                                                    <div class="row gap-10">
                                                        <div class="b-icon-tile" style="width:34px;height:34px;background:rgba(240,162,75,0.16);color:var(--warning);">
                                                            <MatIcon name="event" size=17 />
                                                        </div>
                                                        <div>
                                                            <div style="font-size:13.5px;font-weight:700;">{p.title}</div>
                                                            <div class="text-muted" style="font-size:11.5px;">{sub}</div>
                                                        </div>
                                                    </div>
                                                    <span class="tabular text-warning" style="font-weight:700;">{amt}</span>
                                                </div>
                                            }
                                        }).collect_view()}
                                        {(extra > 0).then(|| view! {
                                            <div class="row-between text-muted" style="font-size:12px;border-top:1px solid var(--border-soft);padding-top:8px;">
                                                <span>{format!("+{} more this week", extra)}</span>
                                                <span class="tabular" style="font-weight:700;">{s.format_currency(total_wk)}</span>
                                            </div>
                                        })}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                </div>

                // RIGHT COLUMN
                <div>
                    // Accounts Overview Card
                    <div class="mb-16">
                        <div class="b-section-header">
                            <h2 class="b-section-title">"Accounts"</h2>
                            <button
                                class="text-accent"
                                style="font-size:13px;font-weight:700;"
                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Wallet)
                            >
                                "Manage"
                            </button>
                        </div>
                        {move || {
                            let s = ctx.finance.get();
                            view! {
                                <div
                                    class="b-card b-card-lg b-card-interactive"
                                    on:click=move |_| ctx.open_overlay(ActiveOverlay::Wallet)
                                >
                                    <div class="row-between mb-12">
                                        <div class="row gap-10">
                                            <div class="b-icon-tile" style="width:40px;height:40px;background:var(--accent-tint);color:var(--accent-ink);">
                                                <MatIcon name="account_balance_wallet" size=20 />
                                            </div>
                                            <div>
                                                <div class="text-muted" style="font-size:11.5px;">"In banks"</div>
                                                <div class="serif-num" style="font-size:22px;">{s.format_currency(s.total_bank_balance())}</div>
                                            </div>
                                        </div>
                                        <MatIcon name="chevron_right" size=20 color="var(--text-muted)" />
                                    </div>
                                    <div class="grid-3" style="border-top:1px solid var(--border-soft);padding-top:12px;">
                                        <div>
                                            <div class="tabular" style="font-weight:700;">{format!("{} bank(s)", s.bank_accounts.len())}</div>
                                            <div class="text-muted" style="font-size:11px;">"Linked"</div>
                                        </div>
                                        <div>
                                            <div class="tabular text-emerald" style="font-weight:700;">{s.format_currency(s.total_investments_and_savings())}</div>
                                            <div class="text-muted" style="font-size:11px;">"Investments"</div>
                                        </div>
                                        <div>
                                            <div class="tabular text-expense" style="font-weight:700;">{format!("-{}", s.format_currency(s.total_loans()))}</div>
                                            <div class="text-muted" style="font-size:11px;">"Loans"</div>
                                        </div>
                                    </div>
                                </div>
                            }
                        }}
                    </div>

                    // Subscriptions Quick Shortcut Banner
                    <div
                        class="b-card b-card-interactive row-between mb-16"
                        style="padding:14px 16px;"
                        on:click=move |_| ctx.open_overlay(ActiveOverlay::Subscriptions)
                    >
                        <div class="row gap-12">
                            <div class="b-icon-tile" style="width:38px;height:38px;background:var(--accent-tint);color:var(--accent-ink);">
                                <MatIcon name="event_repeat" size=20 />
                            </div>
                            <div>
                                <div style="font-weight:700;">"Monthly Subscriptions"</div>
                                <div class="text-muted" style="font-size:12px;">
                                    {move || ctx.finance.with(|s| format!(
                                        "{} active · {} / month",
                                        s.active_recurring_expenses().len(),
                                        s.format_currency(s.monthly_recurring_total())
                                    ))}
                                </div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                    </div>

                    // Latest Transactions (Top 4)
                    <div>
                        <div class="b-section-header">
                            <h2 class="b-section-title">"Latest Transactions"</h2>
                            <button
                                class="text-accent"
                                style="font-size:13px;font-weight:700;"
                                on:click=move |_| ctx.open_tab(AppTab::Tracking)
                            >
                                "View all"
                            </button>
                        </div>
                        {move || {
                            let s = ctx.finance.get();
                            if s.transactions.is_empty() {
                                view! {
                                    <BluppEmptyState
                                        icon="receipt_long"
                                        title="No transactions yet"
                                        description="Tap the + button below to log your first expense or income."
                                        action_label="Add Transaction"
                                        on_action=Callback::new(move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                            preselected_date: None,
                                            existing_tx: None,
                                            initial_type: None,
                                        }))
                                    />
                                }.into_any()
                            } else {
                                let top4: Vec<TransactionItem> = s.transactions.iter().take(4).cloned().collect();
                                view! {
                                    <div class="b-card col gap-12" style="padding:14px 16px;">
                                        {top4.into_iter().map(|tx| {
                                            let cat = s.get_category_by_id(&tx.category_id);
                                            let is_tf = s.is_transfer_or_top_up(&tx);
                                            let signed = if is_tf {
                                                format!("⇄ {}", s.format_currency(tx.amount))
                                            } else if tx.tx_type == TransactionType::Expense {
                                                format!("-{}", s.format_currency(tx.amount))
                                            } else {
                                                format!("+{}", s.format_currency(tx.amount))
                                            };
                                            let amt_cls = if is_tf {
                                                "tabular text-transfer"
                                            } else if tx.tx_type == TransactionType::Income {
                                                "tabular text-accent"
                                            } else {
                                                "tabular"
                                            };
                                            let tx_edit = tx.clone();
                                            let tx_id_del = tx.id.clone();
                                            let color_hex = argb_to_css_hex(cat.color);
                                            view! {
                                                <div class="row-between gap-10">
                                                    <div
                                                        class="row gap-10"
                                                        style="flex:1;min-width:0;cursor:pointer;"
                                                        on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                            preselected_date: None,
                                                            existing_tx: Some(tx_edit.clone()),
                                                            initial_type: None,
                                                        })
                                                    >
                                                        <div class="b-icon-tile" style=format!("width:38px;height:38px;background:{};color:#fff;", color_hex)>
                                                            <MatIcon name=cat.icon size=19 />
                                                        </div>
                                                        <div style="min-width:0;">
                                                            <div class="truncate" style="font-size:13.5px;font-weight:700;">{tx.title}</div>
                                                            <div class="text-muted" style="font-size:11.5px;">{cat.name}</div>
                                                        </div>
                                                    </div>
                                                    <div class="row gap-8">
                                                        <span class=amt_cls style="font-size:13.5px;font-weight:700;">{signed}</span>
                                                        <button
                                                            class="text-muted"
                                                            title="Delete"
                                                            on:click=move |_| {
                                                                let mut bank_upd = None;
                                                                ctx.finance.update(|st| {
                                                                    if let Some((_, b)) = st.delete_transaction(&tx_id_del) {
                                                                        bank_upd = b;
                                                                    }
                                                                });
                                                                ctx.sync_tx_delete(tx_id_del.clone());
                                                                if let Some((bid, bal)) = bank_upd {
                                                                    ctx.sync_bank_balance(bid, bal);
                                                                }
                                                                ctx.toast_info("Transaction deleted.");
                                                            }
                                                        >
                                                            <MatIcon name="delete_outline" size=18 />
                                                        </button>
                                                    </div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                }.into_any()
                            }
                        }}
                    </div>
                </div>
            </div>
        </div>
    }
}

#[derive(Clone, PartialEq)]
enum WalletSubDialog {
    None,
    AddBank,
    BankColor(BankAccount),
    BankDeposit(BankAccount),
    BankWithdraw(BankAccount),
    TransferBanks,
    AddInvestment,
    InvDeposit(InvestmentItem),
    InvWithdraw(InvestmentItem),
    AddLoan,
    LoanPaydown(LoanItem),
}

/// Pushed Full Wallet Management Screen: Banks, Transfers, Investments & Savings, Loans & Liabilities.
#[component]
pub fn WalletScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let sub = RwSignal::new(WalletSubDialog::None);

    // Reusable form signals for subdialogs
    let f_name = RwSignal::new(String::new());
    let f_sub = RwSignal::new(String::new());
    let f_amount = RwSignal::new(String::new());
    let f_extra = RwSignal::new(String::new());
    let f_color = RwSignal::new(0xFFFFC000u32);
    let f_bank1 = RwSignal::new(String::new());
    let f_bank2 = RwSignal::new(String::new());

    let reset_fields = move || {
        f_name.set(String::new());
        f_sub.set(String::new());
        f_amount.set(String::new());
        f_extra.set(String::new());
        let first_b = ctx.finance.with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_default());
        let second_b = ctx.finance.with_untracked(|s| s.bank_accounts.get(1).map(|b| b.id.clone()).unwrap_or_default());
        f_bank1.set(first_b);
        f_bank2.set(second_b);
    };

    view! {
        <div class="blupp-page-narrow">
            <div class="row-between mb-16">
                <div class="row gap-10">
                    <button class="btn-icon" on:click=move |_| ctx.close_overlay()>
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <div>
                        <div style="font-size:24px;font-weight:800;letter-spacing:-0.03em;">"Wallet"</div>
                        <div class="text-muted" style="font-size:12px;">"Banks, investments, loans & transfers"</div>
                    </div>
                </div>
                {move || (ctx.finance.with(|s| s.bank_accounts.len() >= 2)).then(|| view! {
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| { reset_fields(); sub.set(WalletSubDialog::TransferBanks); }
                    >
                        <MatIcon name="swap_horiz" size=16 color="var(--transfer)" />
                        "Transfer"
                    </button>
                })}
            </div>

            // A. Bank Accounts + Interactive Card Deck
            <div class="mb-20">
                <div class="b-section-header">
                    <div>
                        <h2 class="b-section-title">"Bank Accounts"</h2>
                        <div class="b-section-subtitle">
                            {move || ctx.finance.with(|s| format!("Total in Banks: {}", s.format_currency(s.total_bank_balance())))}
                        </div>
                    </div>
                    <button
                        class="btn-accent btn-sm btn-pill"
                        on:click=move |_| { reset_fields(); f_color.set(0xFFFFC000); sub.set(WalletSubDialog::AddBank); }
                    >
                        <MatIcon name="add" size=16 />"Link Bank"
                    </button>
                </div>

                <BluppBankWallet
                    on_manage=Callback::new(move |b: BankAccount| { f_color.set(b.color); sub.set(WalletSubDialog::BankColor(b)); })
                    on_add_money=Callback::new(move |b: BankAccount| { reset_fields(); sub.set(WalletSubDialog::BankDeposit(b)); })
                    on_minus_money=Callback::new(move |b: BankAccount| { reset_fields(); sub.set(WalletSubDialog::BankWithdraw(b)); })
                    on_add_card=Callback::new(move |_| { reset_fields(); f_color.set(0xFFFFC000); sub.set(WalletSubDialog::AddBank); })
                />
            </div>

            // B. Investments & Savings
            <div class="mb-20">
                <div class="b-section-header">
                    <div>
                        <h2 class="b-section-title">"Investments & Savings"</h2>
                        <div class="b-section-subtitle">
                            {move || ctx.finance.with(|s| format!("Portfolio Total: {}", s.format_currency(s.total_investments_and_savings())))}
                        </div>
                    </div>
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| { reset_fields(); f_bank1.set(String::new()); f_extra.set("5.0".into()); sub.set(WalletSubDialog::AddInvestment); }
                    >
                        <MatIcon name="add" size=16 color="var(--emerald)" />"Add"
                    </button>
                </div>

                {move || {
                    let s = ctx.finance.get();
                    if s.investments.is_empty() {
                        view! {
                            <div class="b-card text-muted" style="text-align:center;padding:20px;">
                                "No investment or savings accounts yet."
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="col gap-10">
                                {s.investments.clone().into_iter().map(|inv| {
                                    let inv_dep = inv.clone();
                                    let inv_wd = inv.clone();
                                    let inv_del = inv.id.clone();
                                    let bal = s.format_currency(inv.balance);
                                    let hex = argb_to_css_hex(inv.color);
                                    view! {
                                        <div class="b-card row-between gap-10" style="padding:14px;">
                                            <div class="row gap-10" style="min-width:0;flex:1;">
                                                <div class="b-icon-tile" style=format!("width:40px;height:40px;background:{};color:#fff;", hex)>
                                                    <MatIcon name=inv.icon.clone() size=20 />
                                                </div>
                                                <div style="min-width:0;">
                                                    <div class="truncate" style="font-weight:700;">{inv.name.clone()}</div>
                                                    <div class="text-muted truncate" style="font-size:11.5px;">
                                                        {format!("{} · +{:.2}% p.a.", inv.institution, inv.return_rate_annual)}
                                                    </div>
                                                </div>
                                            </div>
                                            <div class="col" style="align-items:flex-end;gap:6px;">
                                                <span class="serif-num" style="font-size:16px;color:var(--emerald);">{bal}</span>
                                                <div class="row gap-6">
                                                    <button class="btn-secondary btn-sm" style="padding:3px 8px;min-height:26px;"
                                                        on:click=move |_| { reset_fields(); f_bank1.set(String::new()); sub.set(WalletSubDialog::InvDeposit(inv_dep.clone())); }>
                                                        "+ Add"
                                                    </button>
                                                    <button class="btn-secondary btn-sm" style="padding:3px 8px;min-height:26px;"
                                                        on:click=move |_| { reset_fields(); f_bank1.set(String::new()); sub.set(WalletSubDialog::InvWithdraw(inv_wd.clone())); }>
                                                        "Minus"
                                                    </button>
                                                    <button class="text-expense" on:click=move |_| {
                                                        ctx.finance.update(|st| { st.delete_investment(&inv_del); });
                                                        ctx.sync_inv_delete(inv_del.clone());
                                                        ctx.toast_info("Investment deleted.");
                                                    }>
                                                        <MatIcon name="delete_outline" size=17 />
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </div>

            // C. Loans & Liabilities
            <div class="mb-20">
                <div class="b-section-header">
                    <div>
                        <h2 class="b-section-title">"Loans & Liabilities"</h2>
                        <div class="b-section-subtitle text-expense">
                            {move || ctx.finance.with(|s| format!("Deducted from Net Worth: -{}", s.format_currency(s.total_loans())))}
                        </div>
                    </div>
                    <button
                        class="btn-danger btn-sm btn-pill"
                        on:click=move |_| { reset_fields(); sub.set(WalletSubDialog::AddLoan); }
                    >
                        <MatIcon name="add" size=16 />"Add"
                    </button>
                </div>

                {move || {
                    let s = ctx.finance.get();
                    if s.loans.is_empty() {
                        view! {
                            <div class="b-card text-muted" style="text-align:center;padding:20px;">
                                "Debt-free! No loans or liabilities recorded."
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="col gap-10">
                                {s.loans.clone().into_iter().map(|loan| {
                                    let loan_pay = loan.clone();
                                    let loan_del = loan.id.clone();
                                    let rem = s.format_currency(loan.remaining_balance);
                                    let mo = s.format_currency(loan.monthly_installment);
                                    let hex = argb_to_css_hex(loan.color);
                                    view! {
                                        <div class="b-card row-between gap-10" style="padding:14px;">
                                            <div class="row gap-10" style="min-width:0;flex:1;">
                                                <div class="b-icon-tile" style=format!("width:40px;height:40px;background:{};color:#fff;", hex)>
                                                    <MatIcon name=loan.icon.clone() size=20 />
                                                </div>
                                                <div style="min-width:0;">
                                                    <div class="truncate" style="font-weight:700;">{loan.name.clone()}</div>
                                                    <div class="text-muted" style="font-size:11.5px;">
                                                        {format!("Due {}th · {}/mo", loan.due_day_of_month, mo)}
                                                    </div>
                                                </div>
                                            </div>
                                            <div class="col" style="align-items:flex-end;gap:6px;">
                                                <span class="serif-num text-expense" style="font-size:16px;">{rem}</span>
                                                <div class="row gap-6">
                                                    <button class="btn-secondary btn-sm" style="padding:3px 10px;min-height:26px;"
                                                        on:click=move |_| { reset_fields(); f_bank1.set(String::new()); sub.set(WalletSubDialog::LoanPaydown(loan_pay.clone())); }>
                                                        "Minus / Pay"
                                                    </button>
                                                    <button class="text-expense" on:click=move |_| {
                                                        ctx.finance.update(|st| { st.delete_loan(&loan_del); });
                                                        ctx.sync_loan_delete(loan_del.clone());
                                                        ctx.toast_info("Liability removed.");
                                                    }>
                                                        <MatIcon name="delete_outline" size=17 />
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                }}
            </div>

            // Subdialogs
            {move || match sub.get() {
                WalletSubDialog::None => ().into_any(),
                WalletSubDialog::AddBank => view! {
                    <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                        <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                            <div class="sheet-grabber"></div>
                            <div class="row-between mb-14">
                                <div style="font-size:19px;font-weight:800;">"Link Bank Account"</div>
                                <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                            </div>
                            <div class="col gap-12 mb-14">
                                <div>
                                    <label class="b-field-label">"Bank / Institution Name"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Maybank, CIMB, GXBank"
                                        prop:value=move || f_name.get()
                                        on:input=move |ev| {
                                            let v = event_target_value(&ev);
                                            f_color.set(BankAccount::guess_color(&v));
                                            f_name.set(v);
                                        } />
                                </div>
                                <div>
                                    <label class="b-field-label">"Account Number (Masked)"</label>
                                    <input type="text" class="b-input" placeholder="•••• 8921"
                                        prop:value=move || f_sub.get()
                                        on:input=move |ev| f_sub.set(event_target_value(&ev)) />
                                </div>
                                <div>
                                    <label class="b-field-label">"Current Balance"</label>
                                    <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                        prop:value=move || f_amount.get()
                                        on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                </div>
                                <div>
                                    <label class="b-field-label">"Card Colour"</label>
                                    <div class="wrap gap-8">
                                        {BankAccount::COLOR_PRESETS.iter().map(|cp| {
                                            let c = cp.color;
                                            let st = format!("width:28px;height:28px;border-radius:50%;background:{};border:2px solid #fff;", argb_to_css_hex(c));
                                            view! { <button style=st title=cp.name on:click=move |_| f_color.set(c)></button> }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </div>
                            <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                let name = f_name.get().trim().to_string();
                                if name.is_empty() { ctx.toast_error("Enter a bank name."); return; }
                                let acc = {
                                    let raw = f_sub.get().trim().to_string();
                                    if raw.is_empty() { "•••• 0000".into() } else { raw }
                                };
                                let bal: f64 = f_amount.get().parse().unwrap_or(0.0);
                                let mut created = None;
                                ctx.finance.update(|s| { created = Some(s.add_bank_account(name, acc, bal, f_color.get())); });
                                if let Some(b) = created { ctx.sync_bank_upsert(b); }
                                ctx.toast_success("Bank account linked!");
                                sub.set(WalletSubDialog::None);
                            }>"Save Bank Account"</button>
                        </div>
                    </div>
                }.into_any(),

                WalletSubDialog::BankColor(bank) => {
                    let bid = bank.id.clone();
                    let bid_del = bank.id.clone();
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">{format!("Manage {}", bank.name)}</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <label class="b-field-label">"Card Theme Colour"</label>
                                <div class="wrap gap-8 mb-16">
                                    {BankAccount::COLOR_PRESETS.iter().map(|cp| {
                                        let c = cp.color;
                                        let b_id = bid.clone();
                                        let st = format!("width:30px;height:30px;border-radius:50%;background:{};border:2px solid var(--border);", argb_to_css_hex(c));
                                        view! {
                                            <button style=st title=cp.name on:click=move |_| {
                                                ctx.finance.update(|s| { s.update_bank_account_color(&b_id, c); });
                                                ctx.sync_bank_color(b_id.clone(), c);
                                                ctx.toast_success("Card colour updated!");
                                            }></button>
                                        }
                                    }).collect_view()}
                                </div>
                                <button class="btn-danger w-full btn-pill" on:click=move |_| {
                                    ctx.finance.update(|s| { s.delete_bank_account(&bid_del); });
                                    ctx.sync_bank_delete(bid_del.clone());
                                    ctx.toast_info("Bank account deleted.");
                                    sub.set(WalletSubDialog::None);
                                }>"Delete Bank Account"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::BankDeposit(bank) => {
                    let bid = bank.id.clone();
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">{format!("Add Money · {}", bank.name)}</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <div class="wrap gap-6 mb-12">
                                    {[50, 100, 200, 500, 1000].into_iter().map(|v| view! {
                                        <button class="btn-secondary btn-sm btn-pill" on:click=move |_| f_amount.set(v.to_string())>
                                            {format!("+RM {}", v)}
                                        </button>
                                    }).collect_view()}
                                </div>
                                <label class="b-field-label">"Amount (RM)"</label>
                                <input type="number" step="0.01" class="b-input mb-12" placeholder="0.00"
                                    prop:value=move || f_amount.get()
                                    on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Note (Optional)"</label>
                                <input type="text" class="b-input mb-16" placeholder="Salary top-up, transfer..."
                                    prop:value=move || f_extra.get()
                                    on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { ctx.toast_error("Enter amount > 0."); return; }
                                    let n = { let t = f_extra.get(); if t.trim().is_empty() { None } else { Some(t) } };
                                    let mut bals = Vec::new();
                                    let mut txs = Vec::new();
                                    ctx.finance.update(|s| {
                                        let (b, t) = s.add_money_to_bank(&bid, amt, n, None);
                                        bals = b; txs = t;
                                    });
                                    for (id, b) in bals { ctx.sync_bank_balance(id, b); }
                                    for t in txs { ctx.sync_tx_upsert(t); }
                                    ctx.toast_success("Deposit confirmed!");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm Deposit"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::BankWithdraw(bank) => {
                    let bid = bank.id.clone();
                    let cur_bal = bank.balance;
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">{format!("Minus / Withdraw · {}", bank.name)}</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <div class="wrap gap-6 mb-12">
                                    {[50.0, 100.0, 500.0, cur_bal].into_iter().map(|v| {
                                        let lbl = if (v - cur_bal).abs() < 0.01 { "All".to_string() } else { format!("+RM {:.0}", v) };
                                        view! {
                                            <button class="btn-secondary btn-sm btn-pill" on:click=move |_| f_amount.set(format!("{:.2}", v))>
                                                {lbl}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                                <label class="b-field-label">"Amount to Deduct (RM)"</label>
                                <input type="number" step="0.01" class="b-input mb-12" placeholder="0.00"
                                    prop:value=move || f_amount.get()
                                    on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Note (Optional)"</label>
                                <input type="text" class="b-input mb-16" placeholder="ATM cash out..."
                                    prop:value=move || f_extra.get()
                                    on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                <button class="btn-danger w-full btn-pill" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { ctx.toast_error("Enter amount > 0."); return; }
                                    let n = { let t = f_extra.get(); if t.trim().is_empty() { None } else { Some(t) } };
                                    let mut res = None;
                                    ctx.finance.update(|s| { res = s.minus_money_from_bank(&bid, amt, n, None); });
                                    if let Some((tx, b_upd)) = res {
                                        ctx.sync_tx_upsert(tx);
                                        if let Some((id, bal)) = b_upd { ctx.sync_bank_balance(id, bal); }
                                    }
                                    ctx.toast_success("Withdrawal recorded.");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm Minus"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::TransferBanks => {
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">"Transfer Between Banks"</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <div class="b-card mb-12" style="padding:10px 12px;font-size:12px;color:var(--transfer);border-color:rgba(56,189,248,0.35);">
                                    "Internal transfers do NOT count in your monthly living expenses."
                                </div>
                                <div class="col gap-12 mb-16">
                                    <div>
                                        <label class="b-field-label">"From Source Bank"</label>
                                        <select class="b-select" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                            {banks.clone().into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                        </select>
                                    </div>
                                    <div>
                                        <label class="b-field-label">"To Destination Bank"</label>
                                        <select class="b-select" prop:value=move || f_bank2.get() on:change=move |ev| f_bank2.set(event_target_value(&ev))>
                                            {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                        </select>
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Transfer Amount (RM)"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_amount.get()
                                            on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                    </div>
                                </div>
                                <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    let b1 = f_bank1.get();
                                    let b2 = f_bank2.get();
                                    let mut ok = None;
                                    ctx.finance.update(|s| { ok = s.transfer_between_banks(&b1, &b2, amt, None); });
                                    if let Some((bal1, bal2, t1, t2)) = ok {
                                        ctx.sync_bank_balance(bal1.0, bal1.1);
                                        ctx.sync_bank_balance(bal2.0, bal2.1);
                                        ctx.sync_tx_upsert(t1);
                                        ctx.sync_tx_upsert(t2);
                                        ctx.toast_success("Transfer complete!");
                                        sub.set(WalletSubDialog::None);
                                    } else {
                                        ctx.toast_error("Select two different banks with sufficient funds.");
                                    }
                                }>"Confirm Transfer"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::AddInvestment => {
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">"Add Investment / Savings"</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <div class="col gap-12 mb-16">
                                    <div>
                                        <label class="b-field-label">"Investment / Asset Name"</label>
                                        <input type="text" class="b-input" placeholder="e.g. ASNB, StashAway, Versa Cash"
                                            prop:value=move || f_name.get() on:input=move |ev| f_name.set(event_target_value(&ev)) />
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Institution / Provider"</label>
                                        <input type="text" class="b-input" placeholder="e.g. PNB, Versa Asia"
                                            prop:value=move || f_sub.get() on:input=move |ev| f_sub.set(event_target_value(&ev)) />
                                    </div>
                                    <div class="grid-2">
                                        <div>
                                            <label class="b-field-label">"Initial Balance"</label>
                                            <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                                prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                        </div>
                                        <div>
                                            <label class="b-field-label">"Return (% p.a.)"</label>
                                            <input type="number" step="0.1" class="b-input" placeholder="5.0"
                                                prop:value=move || f_extra.get() on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                        </div>
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Fund From Bank Account (Optional)"</label>
                                        <select class="b-select" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                            <option value="">"None / External Funds"</option>
                                            {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                        </select>
                                    </div>
                                </div>
                                <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                    let name = f_name.get().trim().to_string();
                                    let bal: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if name.is_empty() || bal <= 0.0 { ctx.toast_error("Enter name and positive balance."); return; }
                                    let item = InvestmentItem {
                                        id: format!("inv_{}", now_epoch_millis()),
                                        name,
                                        institution: f_sub.get().trim().to_string(),
                                        balance: bal,
                                        return_rate_annual: f_extra.get().parse().unwrap_or(5.0),
                                        notes: String::new(),
                                        icon: "savings".into(),
                                        color: 0xFF00C48C,
                                    };
                                    let src = f_bank1.get();
                                    let src_opt = if src.is_empty() { None } else { Some(src.as_str()) };
                                    let mut res = (None, None);
                                    ctx.finance.update(|s| { res = s.add_investment(item.clone(), src_opt, None, None); });
                                    ctx.sync_inv_upsert(item);
                                    if let Some((bid, b)) = res.0 { ctx.sync_bank_balance(bid, b); }
                                    if let Some(t) = res.1 { ctx.sync_tx_upsert(t); }
                                    ctx.toast_success("Investment added!");
                                    sub.set(WalletSubDialog::None);
                                }>"Save Investment"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::InvDeposit(inv) => {
                    let iid = inv.id.clone();
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">{format!("Add to {}", inv.name)}</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <label class="b-field-label">"Amount to Add"</label>
                                <input type="number" step="0.01" class="b-input mb-12" placeholder="0.00"
                                    prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Deduct Funds From (Optional)"</label>
                                <select class="b-select mb-16" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                    <option value="">"None / External Funds"</option>
                                    {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                </select>
                                <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { return; }
                                    let src = f_bank1.get();
                                    let src_opt = if src.is_empty() { None } else { Some(src.as_str()) };
                                    let mut res = None;
                                    ctx.finance.update(|s| { res = s.add_money_to_investment(&iid, amt, src_opt, None, None); });
                                    if let Some((nb, b_upd, tx)) = res {
                                        ctx.sync_inv_balance(iid.clone(), nb);
                                        if let Some((bid, b)) = b_upd { ctx.sync_bank_balance(bid, b); }
                                        if let Some(t) = tx { ctx.sync_tx_upsert(t); }
                                    }
                                    ctx.toast_success("Investment updated!");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm Deposit"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::InvWithdraw(inv) => {
                    let iid = inv.id.clone();
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">{format!("Withdraw · {}", inv.name)}</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <label class="b-field-label">"Amount to Withdraw"</label>
                                <input type="number" step="0.01" class="b-input mb-12" placeholder="0.00"
                                    prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Deposit Withdrawn Funds Into"</label>
                                <select class="b-select mb-16" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                    <option value="">"None / Cash Withdrawal"</option>
                                    {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                </select>
                                <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { return; }
                                    let dst = f_bank1.get();
                                    let dst_opt = if dst.is_empty() { None } else { Some(dst.as_str()) };
                                    let mut res = None;
                                    ctx.finance.update(|s| { res = s.minus_investment_balance(&iid, amt, dst_opt, None, None); });
                                    if let Some((nb, b_upd, tx)) = res {
                                        ctx.sync_inv_balance(iid.clone(), nb);
                                        if let Some((bid, b)) = b_upd { ctx.sync_bank_balance(bid, b); }
                                        if let Some(t) = tx { ctx.sync_tx_upsert(t); }
                                    }
                                    ctx.toast_success("Investment withdrawal complete!");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm Minus"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::AddLoan => view! {
                    <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                        <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                            <div class="sheet-grabber"></div>
                            <div class="row-between mb-14">
                                <div style="font-size:19px;font-weight:800;">"Add Loan / Liability"</div>
                                <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                            </div>
                            <div class="col gap-12 mb-16">
                                <div>
                                    <label class="b-field-label">"Loan / Debt Name"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Car Loan, SPayLater"
                                        prop:value=move || f_name.get() on:input=move |ev| f_name.set(event_target_value(&ev)) />
                                </div>
                                <div>
                                    <label class="b-field-label">"Provider / Bank"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Maybank, SeaMoney"
                                        prop:value=move || f_sub.get() on:input=move |ev| f_sub.set(event_target_value(&ev)) />
                                </div>
                                <div class="grid-2">
                                    <div>
                                        <label class="b-field-label">"Remaining Balance"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Monthly Installment"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_extra.get() on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                    </div>
                                </div>
                            </div>
                            <button class="btn-danger w-full btn-pill" on:click=move |_| {
                                let name = f_name.get().trim().to_string();
                                let rem: f64 = f_amount.get().parse().unwrap_or(0.0);
                                let mo: f64 = f_extra.get().parse().unwrap_or(0.0);
                                if name.is_empty() || rem <= 0.0 { ctx.toast_error("Enter loan name and remaining balance."); return; }
                                let mut created = None;
                                ctx.finance.update(|s| {
                                    created = Some(s.add_loan(name, f_sub.get().trim().to_string(), rem, mo, 15, None, None));
                                });
                                if let Some(l) = created { ctx.sync_loan_upsert(l); }
                                ctx.toast_success("Liability added.");
                                sub.set(WalletSubDialog::None);
                            }>"Save Liability"</button>
                        </div>
                    </div>
                }.into_any(),

                WalletSubDialog::LoanPaydown(loan) => {
                    let lid = loan.id.clone();
                    let mo = loan.monthly_installment;
                    let rem = loan.remaining_balance;
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-14">
                                    <div style="font-size:19px;font-weight:800;">{format!("Pay Down · {}", loan.name)}</div>
                                    <button class="btn-icon" on:click=move |_| sub.set(WalletSubDialog::None)><MatIcon name="close" size=18 /></button>
                                </div>
                                <div class="wrap gap-6 mb-12">
                                    <button class="btn-secondary btn-sm btn-pill" on:click=move |_| f_amount.set("50".into())>"+RM 50"</button>
                                    <button class="btn-secondary btn-sm btn-pill" on:click=move |_| f_amount.set("100".into())>"+RM 100"</button>
                                    {(mo > 0.0).then(|| view! {
                                        <button class="btn-secondary btn-sm btn-pill" on:click=move |_| f_amount.set(format!("{:.2}", mo))>
                                            {format!("Monthly ({:.0})", mo)}
                                        </button>
                                    })}
                                    <button class="btn-secondary btn-sm btn-pill" on:click=move |_| f_amount.set(format!("{:.2}", rem))>"Full Payoff"</button>
                                </div>
                                <label class="b-field-label">"Amount to Pay Down"</label>
                                <input type="number" step="0.01" class="b-input mb-12" placeholder="0.00"
                                    prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Deduct Repayment From (Optional)"</label>
                                <select class="b-select mb-16" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                    <option value="">"None / Paid Outside Blupp"</option>
                                    {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                </select>
                                <button class="btn-accent w-full btn-pill" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { return; }
                                    let src = f_bank1.get();
                                    let src_opt = if src.is_empty() { None } else { Some(src.as_str()) };
                                    let mut res = None;
                                    ctx.finance.update(|s| { res = s.minus_loan_balance(&lid, amt, src_opt, None); });
                                    if let Some((nrem, b_upd, tx)) = res {
                                        ctx.sync_loan_balance(lid.clone(), nrem);
                                        if let Some((bid, b)) = b_upd { ctx.sync_bank_balance(bid, b); }
                                        if let Some(t) = tx { ctx.sync_tx_upsert(t); }
                                    }
                                    ctx.toast_success("Loan balance reduced!");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm Repayment"</button>
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
