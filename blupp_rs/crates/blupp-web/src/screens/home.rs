use crate::components::ai_safe_to_spend::AiSafeToSpendCard;
use crate::components::ui::{AmountText, BluppEmptyState, MatIcon};
use crate::components::wallets::{BluppAccountTilesStrip, BluppBankWallet, BluppLeatherWallet};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, AppTab};
use blupp_core::*;
use chrono::{Datelike, Duration};
use leptos::prelude::*;

/// Home Dashboard Screen.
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
            // Top Utility Bar
            <div class="row-between gap-sm mb-md">
                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Open menu"
                        on:click=move |_| ctx.open_modal(ActiveModal::MobileMenu)
                    >
                        <MatIcon name="workspaces" size=20 />
                    </button>
                    <button
                        type="button"
                        class="filter-chip"
                        on:click=move |_| ctx.open_modal(ActiveModal::NetWorthFormula)
                    >
                        <span>"All wallets"</span>
                        <MatIcon name="unfold_more" size=16 color="var(--color-muted)" />
                    </button>
                </div>

                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Search transactions"
                        on:click=move |_| ctx.open_modal(ActiveModal::Search)
                    >
                        <MatIcon name="search" size=20 />
                    </button>
                    <button
                        type="button"
                        class="kamalia-avatar-wrap"
                        style="width:44px;height:44px;"
                        aria-label="Open Kamalia advisor"
                        on:click=move |_| ctx.open_overlay(ActiveOverlay::Fomo)
                    >
                        <img
                            src="/assets/images/ai_advisor_cat.jpg"
                            alt="Kamalia advisor"
                            class="kamalia-avatar-img"
                        />
                    </button>
                </div>
            </div>

            <div class="home-grid">
                // LEFT COLUMN
                <div class="min-w-0">
                    // Net Worth Hero Card
                    {move || ctx.finance.with(|s| {
                        let hidden = s.is_net_worth_hidden;
                        let nw_fmt = if hidden {
                            "Hidden".to_string()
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
                        let mask = |v: f64| {
                            if hidden {
                                "Hidden".to_string()
                            } else {
                                s.format_currency(v)
                            }
                        };

                        view! {
                            <section class="b-card-hero mb-md" aria-label="Net worth overview">
                                <div class="row-between mb-xs">
                                    <span class="text-muted" style="font-size:var(--text-sm);font-weight:600;">
                                        "Net worth"
                                    </span>
                                    <button
                                        type="button"
                                        class="btn-icon"
                                        aria-label=if hidden { "Show net worth" } else { "Hide net worth" }
                                        on:click=toggle_net_worth
                                    >
                                        <MatIcon name=if hidden { "visibility_off" } else { "visibility" } size=19 />
                                    </button>
                                </div>

                                <div class="row-between gap-sm" style="align-items:baseline;flex-wrap:wrap;">
                                    <button
                                        type="button"
                                        style="text-align:left;"
                                        aria-label="Toggle balance visibility"
                                        on:click=toggle_net_worth
                                    >
                                        <AmountText formatted=Signal::derive(move || nw_fmt.clone()) size=36 />
                                    </button>
                                    <span class=if pos { "b-pill b-pill--accent" } else { "b-pill b-pill--expense" }>
                                        <MatIcon name=if pos { "north_east" } else { "south_east" } size=14 />
                                        <span>{format!("{:+.1}%", growth)}</span>
                                    </span>
                                </div>

                                // 4-Cell Hairline Stat Strip
                                <div class="stat-strip">
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Banks"</div>
                                        <div class="tabular truncate mt-xs" style="font-size:var(--text-sm);font-weight:700;">
                                            {mask(s.total_bank_balance())}
                                        </div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Spending left"</div>
                                        <div class="tabular truncate mt-xs" style="font-size:var(--text-sm);font-weight:700;">
                                            {mask(s.spending_balance_left())}
                                        </div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Invested"</div>
                                        <div class="tabular truncate mt-xs" style="font-size:var(--text-sm);font-weight:700;">
                                            {mask(s.total_investments_and_savings())}
                                        </div>
                                    </div>
                                    <div class="stat-cell">
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Loans"</div>
                                        <div class="tabular truncate text-expense mt-xs" style="font-size:var(--text-sm);font-weight:700;">
                                            {if hidden {
                                                "Hidden".into()
                                            } else {
                                                format!("-{}", s.format_currency(s.total_loans()))
                                            }}
                                        </div>
                                    </div>
                                </div>
                            </section>
                        }
                    })}

                    // Safe-to-Spend Daily Allowance Card
                    <AiSafeToSpendCard />

                    // 2-Column Editorial Bento Wallet
                    <BluppLeatherWallet on_open_accounts=open_wallet />

                    // 3-Tile Allocation Strip
                    <BluppAccountTilesStrip on_open_accounts=open_wallet />

                    // Quick Action Row
                    <div class="grid-2 mb-lg">
                        <button
                            type="button"
                            class="btn-secondary"
                            on:click=move |_| ctx.open_modal(ActiveModal::AiReceiptScanner)
                        >
                            <MatIcon name="document_scanner" size=18 color="var(--color-accent-text)" />
                            <span>"Scan receipt"</span>
                        </button>
                        <button
                            type="button"
                            class="btn-secondary"
                            on:click=move |_| ctx.open_overlay(ActiveOverlay::Fomo)
                        >
                            <MatIcon name="psychology_alt" size=18 color="var(--color-terracotta)" />
                            <span>"Spending check"</span>
                        </button>
                    </div>

                    // Coming Up (7-day Planned Bills)
                    <section class="mb-lg" aria-label="Upcoming bills">
                        <div class="b-section-header">
                            <h2 class="b-section-title">"Coming up"</h2>
                            <button
                                type="button"
                                class="btn-link"
                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Calendar)
                            >
                                "Open plan"
                            </button>
                        </div>
                        {move || ctx.finance.with(|s| {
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
                                    <div class="ios-group">
                                        <button
                                            type="button"
                                            class="ios-row ios-row--interactive"
                                            on:click=move |_| ctx.open_overlay(ActiveOverlay::Calendar)
                                        >
                                            <div class="ios-row-lead">
                                                <div class="b-icon-badge b-icon-badge--accent">
                                                    <MatIcon name="event_available" size=19 />
                                                </div>
                                                <div class="min-w-0">
                                                    <div class="ios-row-title">"Nothing due this week"</div>
                                                    <div class="ios-row-sub">"Schedule an upcoming bill or planned purchase."</div>
                                                </div>
                                            </div>
                                            <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                        </button>
                                    </div>
                                }.into_any()
                            } else {
                                let extra = upcoming.len().saturating_sub(3);
                                let total_wk: f64 = upcoming.iter().map(|p| p.amount).sum();
                                view! {
                                    <div class="ios-group">
                                        {upcoming.into_iter().take(3).map(|p| {
                                            let amt = s.format_currency(p.amount);
                                            let sub = format!(
                                                "{}/{}, {}",
                                                p.date.day(),
                                                p.date.month(),
                                                if p.is_recurring { "Recurring" } else { "One-off" }
                                            );
                                            view! {
                                                <div class="ios-row">
                                                    <div class="ios-row-lead">
                                                        <div class="b-icon-badge b-icon-badge--warning">
                                                            <MatIcon name="event" size=18 />
                                                        </div>
                                                        <div class="min-w-0">
                                                            <div class="ios-row-title truncate">{p.title}</div>
                                                            <div class="ios-row-sub">{sub}</div>
                                                        </div>
                                                    </div>
                                                    <span class="tabular text-warning" style="font-weight:700;font-size:var(--text-sm);">
                                                        {amt}
                                                    </span>
                                                </div>
                                            }
                                        }).collect_view()}
                                        {(extra > 0).then(|| view! {
                                            <button
                                                type="button"
                                                class="ios-row ios-row--interactive"
                                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Calendar)
                                            >
                                                <span class="text-muted" style="font-size:var(--text-sm);font-weight:600;">
                                                    {format!("{} more due this week", extra)}
                                                </span>
                                                <span class="tabular" style="font-size:var(--text-sm);font-weight:700;">
                                                    {s.format_currency(total_wk)}
                                                </span>
                                            </button>
                                        })}
                                    </div>
                                }.into_any()
                            }
                        })}
                    </section>
                </div>

                // RIGHT COLUMN
                <div class="min-w-0">
                    // Accounts Overview
                    <section class="mb-lg" aria-label="Accounts overview">
                        <div class="b-section-header">
                            <h2 class="b-section-title">"Accounts"</h2>
                            <button
                                type="button"
                                class="btn-link"
                                on:click=move |_| ctx.open_overlay(ActiveOverlay::Wallet)
                            >
                                "Manage"
                            </button>
                        </div>
                        {move || ctx.finance.with(|s| {
                            view! {
                                <button
                                    type="button"
                                    class="b-card b-card-lg b-card-interactive w-full"
                                    style="text-align:left;"
                                    on:click=move |_| ctx.open_overlay(ActiveOverlay::Wallet)
                                >
                                    <div class="row-between">
                                        <div class="row gap-sm">
                                            <div class="b-icon-badge b-icon-badge--accent" style="width:40px;height:40px;">
                                                <MatIcon name="account_balance_wallet" size=20 />
                                            </div>
                                            <div>
                                                <div class="text-muted" style="font-size:var(--text-xs);">"Cash in banks"</div>
                                                <div class="serif-num" style="font-size:22px;">
                                                    {s.format_currency(s.total_bank_balance())}
                                                </div>
                                            </div>
                                        </div>
                                        <MatIcon name="chevron_right" size=20 color="var(--color-muted)" />
                                    </div>

                                    <div class="stat-strip-3">
                                        <div class="stat-cell">
                                            <div class="tabular" style="font-size:var(--text-sm);font-weight:700;">
                                                {format!("{} banks", s.bank_accounts.len())}
                                            </div>
                                            <div class="text-muted" style="font-size:var(--text-xs);">"Linked"</div>
                                        </div>
                                        <div class="stat-cell">
                                            <div class="tabular text-positive truncate" style="font-size:var(--text-sm);font-weight:700;">
                                                {s.format_currency(s.total_investments_and_savings())}
                                            </div>
                                            <div class="text-muted" style="font-size:var(--text-xs);">"Investments"</div>
                                        </div>
                                        <div class="stat-cell">
                                            <div class="tabular text-expense truncate" style="font-size:var(--text-sm);font-weight:700;">
                                                {format!("-{}", s.format_currency(s.total_loans()))}
                                            </div>
                                            <div class="text-muted" style="font-size:var(--text-xs);">"Loans"</div>
                                        </div>
                                    </div>
                                </button>
                            }
                        })}
                    </section>

                    // Subscriptions Row
                    <div class="ios-group mb-lg">
                        <button
                            type="button"
                            class="ios-row ios-row--interactive"
                            on:click=move |_| ctx.open_overlay(ActiveOverlay::Subscriptions)
                        >
                            <div class="ios-row-lead">
                                <div class="b-icon-badge b-icon-badge--accent">
                                    <MatIcon name="event_repeat" size=20 />
                                </div>
                                <div class="min-w-0">
                                    <div class="ios-row-title">"Monthly subscriptions"</div>
                                    <div class="ios-row-sub">
                                        {move || ctx.finance.with(|s| format!(
                                            "{} active, {} per month",
                                            s.active_recurring_expenses().len(),
                                            s.format_currency(s.monthly_recurring_total())
                                        ))}
                                    </div>
                                </div>
                            </div>
                            <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                        </button>
                    </div>

                    // Latest Transactions (Top 4)
                    <section aria-label="Latest transactions">
                        <div class="b-section-header">
                            <h2 class="b-section-title">"Latest transactions"</h2>
                            <button
                                type="button"
                                class="btn-link"
                                on:click=move |_| ctx.open_tab(AppTab::Tracking)
                            >
                                "View all"
                            </button>
                        </div>
                        {move || ctx.finance.with(|s| {
                            if s.transactions.is_empty() {
                                view! {
                                    <BluppEmptyState
                                        icon="receipt_long"
                                        title="No transactions yet"
                                        description="Add your first expense or income entry to start tracking."
                                        action_label="Add transaction"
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
                                    <div class="ios-group">
                                        {top4.into_iter().map(|tx| {
                                            let cat = s.get_category_by_id(&tx.category_id);
                                            let is_tf = s.is_transfer_or_top_up(&tx);
                                            let signed = if is_tf {
                                                s.format_currency(tx.amount)
                                            } else if tx.tx_type == TransactionType::Expense {
                                                format!("-{}", s.format_currency(tx.amount))
                                            } else {
                                                format!("+{}", s.format_currency(tx.amount))
                                            };
                                            let amt_cls = if is_tf {
                                                "tabular text-transfer"
                                            } else if tx.tx_type == TransactionType::Income {
                                                "tabular text-positive"
                                            } else {
                                                "tabular"
                                            };
                                            let tx_edit = tx.clone();
                                            let tx_id_del = tx.id.clone();
                                            let color_hex = argb_to_css_hex(cat.color);
                                            view! {
                                                <div class="ios-row">
                                                    <button
                                                        type="button"
                                                        class="ios-row-lead"
                                                        style="text-align:left;"
                                                        on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                            preselected_date: None,
                                                            existing_tx: Some(tx_edit.clone()),
                                                            initial_type: None,
                                                        })
                                                    >
                                                        <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", color_hex)>
                                                            <MatIcon name=cat.icon size=18 />
                                                        </div>
                                                        <div class="min-w-0">
                                                            <div class="ios-row-title truncate">{tx.title}</div>
                                                            <div class="ios-row-sub truncate">{cat.name}</div>
                                                        </div>
                                                    </button>
                                                    <div class="row gap-xs" style="flex-shrink:0;">
                                                        <span class=amt_cls style="font-size:var(--text-sm);font-weight:700;">
                                                            {signed}
                                                        </span>
                                                        <button
                                                            type="button"
                                                            class="btn-icon"
                                                            aria-label="Delete transaction"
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
                        })}
                    </section>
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

/// Full Wallet Management Screen: Banks, Transfers, Investments and Savings, Loans and Liabilities.
#[component]
pub fn WalletScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let sub = RwSignal::new(WalletSubDialog::None);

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
        let first_b = ctx
            .finance
            .with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_default());
        let second_b = ctx
            .finance
            .with_untracked(|s| s.bank_accounts.get(1).map(|b| b.id.clone()).unwrap_or_default());
        f_bank1.set(first_b);
        f_bank2.set(second_b);
    };

    view! {
        <div class="blupp-page-narrow">
            <div class="row-between gap-sm mb-lg">
                <div class="row gap-sm min-w-0">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Back"
                        on:click=move |_| ctx.close_overlay()
                    >
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <div class="min-w-0">
                        <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;">"Wallet"</h1>
                        <p class="text-muted" style="font-size:var(--text-sm);">
                            "Banks, investments, loans, and transfers"
                        </p>
                    </div>
                </div>
                {move || (ctx.finance.with(|s| s.bank_accounts.len() >= 2)).then(|| view! {
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| { reset_fields(); sub.set(WalletSubDialog::TransferBanks); }
                    >
                        <MatIcon name="swap_horiz" size=17 color="var(--color-transfer)" />
                        <span>"Transfer"</span>
                    </button>
                })}
            </div>

            // A. Bank Accounts + Interactive Card Deck
            <section class="mb-lg" aria-label="Bank accounts">
                <div class="b-section-header">
                    <div>
                        <h2 class="b-section-title">"Bank accounts"</h2>
                        <div class="b-section-subtitle">
                            {move || ctx.finance.with(|s| format!("Total in banks: {}", s.format_currency(s.total_bank_balance())))}
                        </div>
                    </div>
                    <button
                        type="button"
                        class="btn-accent btn-sm"
                        on:click=move |_| { reset_fields(); f_color.set(0xFFFFC000); sub.set(WalletSubDialog::AddBank); }
                    >
                        <MatIcon name="add" size=16 />
                        <span>"Link bank"</span>
                    </button>
                </div>

                <BluppBankWallet
                    on_manage=Callback::new(move |b: BankAccount| { f_color.set(b.color); sub.set(WalletSubDialog::BankColor(b)); })
                    on_add_money=Callback::new(move |b: BankAccount| { reset_fields(); sub.set(WalletSubDialog::BankDeposit(b)); })
                    on_minus_money=Callback::new(move |b: BankAccount| { reset_fields(); sub.set(WalletSubDialog::BankWithdraw(b)); })
                    on_add_card=Callback::new(move |_| { reset_fields(); f_color.set(0xFFFFC000); sub.set(WalletSubDialog::AddBank); })
                />
            </section>

            // B. Investments and Savings
            <section class="mb-lg" aria-label="Investments and savings">
                <div class="b-section-header">
                    <div>
                        <h2 class="b-section-title">"Investments and savings"</h2>
                        <div class="b-section-subtitle">
                            {move || ctx.finance.with(|s| format!("Portfolio total: {}", s.format_currency(s.total_investments_and_savings())))}
                        </div>
                    </div>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| {
                            reset_fields();
                            f_bank1.set(String::new());
                            f_extra.set("5.0".into());
                            sub.set(WalletSubDialog::AddInvestment);
                        }
                    >
                        <MatIcon name="add" size=16 color="var(--color-positive)" />
                        <span>"Add"</span>
                    </button>
                </div>

                {move || ctx.finance.with(|s| {
                    if s.investments.is_empty() {
                        view! {
                            <div class="b-card text-muted" style="text-align:center;padding:var(--space-lg);">
                                "No investment or savings accounts added yet."
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="ios-group">
                                {s.investments.iter().cloned().map(|inv| {
                                    let inv_dep = inv.clone();
                                    let inv_wd = inv.clone();
                                    let inv_del = inv.id.clone();
                                    let bal = s.format_currency(inv.balance);
                                    let hex = argb_to_css_hex(inv.color);
                                    let sub_txt = if inv.institution.trim().is_empty() {
                                        format!("+{:.2}% per year", inv.return_rate_annual)
                                    } else {
                                        format!("{}, +{:.2}% per year", inv.institution, inv.return_rate_annual)
                                    };
                                    view! {
                                        <div class="ios-row" style="flex-wrap:wrap;">
                                            <div class="ios-row-lead">
                                                <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", hex)>
                                                    <MatIcon name=inv.icon.clone() size=19 />
                                                </div>
                                                <div class="min-w-0">
                                                    <div class="ios-row-title truncate">{inv.name.clone()}</div>
                                                    <div class="ios-row-sub truncate">{sub_txt}</div>
                                                </div>
                                            </div>
                                            <div class="col gap-xs" style="align-items:flex-end;">
                                                <span class="serif-num text-positive" style="font-size:var(--text-base);">{bal}</span>
                                                <div class="row gap-xs">
                                                    <button
                                                        type="button"
                                                        class="btn-secondary btn-sm"
                                                        on:click=move |_| {
                                                            reset_fields();
                                                            f_bank1.set(String::new());
                                                            sub.set(WalletSubDialog::InvDeposit(inv_dep.clone()));
                                                        }
                                                    >
                                                        "+ Add"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="btn-secondary btn-sm"
                                                        on:click=move |_| {
                                                            reset_fields();
                                                            f_bank1.set(String::new());
                                                            sub.set(WalletSubDialog::InvWithdraw(inv_wd.clone()));
                                                        }
                                                    >
                                                        "Withdraw"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="btn-icon"
                                                        aria-label="Delete investment"
                                                        on:click=move |_| {
                                                            ctx.finance.update(|st| { st.delete_investment(&inv_del); });
                                                            ctx.sync_inv_delete(inv_del.clone());
                                                            ctx.toast_info("Investment deleted.");
                                                        }
                                                    >
                                                        <MatIcon name="delete_outline" size=18 color="var(--color-expense)" />
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                })}
            </section>

            // C. Loans and Liabilities
            <section class="mb-lg" aria-label="Loans and liabilities">
                <div class="b-section-header">
                    <div>
                        <h2 class="b-section-title">"Loans and liabilities"</h2>
                        <div class="b-section-subtitle text-expense">
                            {move || ctx.finance.with(|s| format!("Deducted from net worth: -{}", s.format_currency(s.total_loans())))}
                        </div>
                    </div>
                    <button
                        type="button"
                        class="btn-danger btn-sm"
                        on:click=move |_| { reset_fields(); sub.set(WalletSubDialog::AddLoan); }
                    >
                        <MatIcon name="add" size=16 />
                        <span>"Add"</span>
                    </button>
                </div>

                {move || ctx.finance.with(|s| {
                    if s.loans.is_empty() {
                        view! {
                            <div class="b-card text-muted" style="text-align:center;padding:var(--space-lg);">
                                "No loans or liabilities recorded."
                            </div>
                        }.into_any()
                    } else {
                        view! {
                            <div class="ios-group">
                                {s.loans.iter().cloned().map(|loan| {
                                    let loan_pay = loan.clone();
                                    let loan_del = loan.id.clone();
                                    let rem = s.format_currency(loan.remaining_balance);
                                    let mo = s.format_currency(loan.monthly_installment);
                                    let hex = argb_to_css_hex(loan.color);
                                    view! {
                                        <div class="ios-row" style="flex-wrap:wrap;">
                                            <div class="ios-row-lead">
                                                <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", hex)>
                                                    <MatIcon name=loan.icon.clone() size=19 />
                                                </div>
                                                <div class="min-w-0">
                                                    <div class="ios-row-title truncate">{loan.name.clone()}</div>
                                                    <div class="ios-row-sub">
                                                        {format!("Due day {}, {}/month", loan.due_day_of_month, mo)}
                                                    </div>
                                                </div>
                                            </div>
                                            <div class="col gap-xs" style="align-items:flex-end;">
                                                <span class="serif-num text-expense" style="font-size:var(--text-base);">{rem}</span>
                                                <div class="row gap-xs">
                                                    <button
                                                        type="button"
                                                        class="btn-secondary btn-sm"
                                                        on:click=move |_| {
                                                            reset_fields();
                                                            f_bank1.set(String::new());
                                                            sub.set(WalletSubDialog::LoanPaydown(loan_pay.clone()));
                                                        }
                                                    >
                                                        "Pay down"
                                                    </button>
                                                    <button
                                                        type="button"
                                                        class="btn-icon"
                                                        aria-label="Delete loan"
                                                        on:click=move |_| {
                                                            ctx.finance.update(|st| { st.delete_loan(&loan_del); });
                                                            ctx.sync_loan_delete(loan_del.clone());
                                                            ctx.toast_info("Liability removed.");
                                                        }
                                                    >
                                                        <MatIcon name="delete_outline" size=18 color="var(--color-expense)" />
                                                    </button>
                                                </div>
                                            </div>
                                        </div>
                                    }
                                }).collect_view()}
                            </div>
                        }.into_any()
                    }
                })}
            </section>

            // Subdialogs
            {move || match sub.get() {
                WalletSubDialog::None => ().into_any(),
                WalletSubDialog::AddBank => view! {
                    <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                        <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Link bank account" on:click=|ev| ev.stop_propagation()>
                            <div class="sheet-grabber"></div>
                            <div class="row-between mb-md">
                                <h2 style="font-size:var(--text-xl);font-weight:700;">"Link bank account"</h2>
                                <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                    <MatIcon name="close" size=20 />
                                </button>
                            </div>
                            <div class="col gap-sm mb-md">
                                <div>
                                    <label class="b-field-label">"Bank or institution"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Maybank, CIMB, GXBank"
                                        prop:value=move || f_name.get()
                                        on:input=move |ev| {
                                            let v = event_target_value(&ev);
                                            f_color.set(BankAccount::guess_color(&v));
                                            f_name.set(v);
                                        } />
                                </div>
                                <div>
                                    <label class="b-field-label">"Masked account number"</label>
                                    <input type="text" class="b-input" placeholder="**** 8921"
                                        prop:value=move || f_sub.get()
                                        on:input=move |ev| f_sub.set(event_target_value(&ev)) />
                                </div>
                                <div>
                                    <label class="b-field-label">"Current balance"</label>
                                    <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                        prop:value=move || f_amount.get()
                                        on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                </div>
                                <div>
                                    <label class="b-field-label">"Card color"</label>
                                    <div class="wrap gap-xs">
                                        {BankAccount::COLOR_PRESETS.iter().map(|cp| {
                                            let c = cp.color;
                                            let st = format!("width:32px;height:32px;border-radius:50%;background:{};border:2px solid var(--color-rule);", argb_to_css_hex(c));
                                            view! {
                                                <button type="button" style=st aria-label=cp.name on:click=move |_| f_color.set(c)></button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            </div>
                            <button type="button" class="btn-accent w-full" on:click=move |_| {
                                let name = f_name.get().trim().to_string();
                                if name.is_empty() { ctx.toast_error("Enter a bank name."); return; }
                                let acc = {
                                    let raw = f_sub.get().trim().to_string();
                                    if raw.is_empty() { "**** 0000".into() } else { raw }
                                };
                                let bal: f64 = f_amount.get().parse().unwrap_or(0.0);
                                let mut created = None;
                                ctx.finance.update(|s| { created = Some(s.add_bank_account(name, acc, bal, f_color.get())); });
                                if let Some(b) = created { ctx.sync_bank_upsert(b); }
                                ctx.toast_success("Bank account linked.");
                                sub.set(WalletSubDialog::None);
                            }>"Save bank account"</button>
                        </div>
                    </div>
                }.into_any(),

                WalletSubDialog::BankColor(bank) => {
                    let bid = bank.id.clone();
                    let bid_del = bank.id.clone();
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Manage bank card" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">{format!("Manage {}", bank.name)}</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <label class="b-field-label">"Card color"</label>
                                <div class="wrap gap-xs mb-lg">
                                    {BankAccount::COLOR_PRESETS.iter().map(|cp| {
                                        let c = cp.color;
                                        let b_id = bid.clone();
                                        let st = format!("width:34px;height:34px;border-radius:50%;background:{};border:2px solid var(--color-rule);", argb_to_css_hex(c));
                                        view! {
                                            <button type="button" style=st aria-label=cp.name on:click=move |_| {
                                                ctx.finance.update(|s| { s.update_bank_account_color(&b_id, c); });
                                                ctx.sync_bank_color(b_id.clone(), c);
                                                ctx.toast_success("Card color updated.");
                                            }></button>
                                        }
                                    }).collect_view()}
                                </div>
                                <button type="button" class="btn-danger w-full" on:click=move |_| {
                                    ctx.finance.update(|s| { s.delete_bank_account(&bid_del); });
                                    ctx.sync_bank_delete(bid_del.clone());
                                    ctx.toast_info("Bank account deleted.");
                                    sub.set(WalletSubDialog::None);
                                }>"Delete bank account"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::BankDeposit(bank) => {
                    let bid = bank.id.clone();
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Add money to bank" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">{format!("Add money to {}", bank.name)}</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <div class="wrap gap-xs mb-sm">
                                    {[50, 100, 200, 500, 1000].into_iter().map(|v| view! {
                                        <button type="button" class="btn-secondary btn-sm" on:click=move |_| f_amount.set(v.to_string())>
                                            {format!("+RM {}", v)}
                                        </button>
                                    }).collect_view()}
                                </div>
                                <label class="b-field-label">"Amount (RM)"</label>
                                <input type="number" step="0.01" class="b-input mb-sm" placeholder="0.00"
                                    prop:value=move || f_amount.get()
                                    on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Note (optional)"</label>
                                <input type="text" class="b-input mb-md" placeholder="Salary top-up, transfer"
                                    prop:value=move || f_extra.get()
                                    on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                <button type="button" class="btn-accent w-full" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { ctx.toast_error("Enter an amount greater than 0."); return; }
                                    let n = { let t = f_extra.get(); if t.trim().is_empty() { None } else { Some(t) } };
                                    let mut bals = Vec::new();
                                    let mut txs = Vec::new();
                                    ctx.finance.update(|s| {
                                        let (b, t) = s.add_money_to_bank(&bid, amt, n, None);
                                        bals = b; txs = t;
                                    });
                                    for (id, b) in bals { ctx.sync_bank_balance(id, b); }
                                    for t in txs { ctx.sync_tx_upsert(t); }
                                    ctx.toast_success("Deposit saved.");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm deposit"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::BankWithdraw(bank) => {
                    let bid = bank.id.clone();
                    let cur_bal = bank.balance;
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Withdraw from bank" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">{format!("Withdraw from {}", bank.name)}</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <div class="wrap gap-xs mb-sm">
                                    {[50.0, 100.0, 500.0, cur_bal].into_iter().map(|v| {
                                        let lbl = if (v - cur_bal).abs() < 0.01 { "All".to_string() } else { format!("RM {:.0}", v) };
                                        view! {
                                            <button type="button" class="btn-secondary btn-sm" on:click=move |_| f_amount.set(format!("{:.2}", v))>
                                                {lbl}
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                                <label class="b-field-label">"Amount to deduct (RM)"</label>
                                <input type="number" step="0.01" class="b-input mb-sm" placeholder="0.00"
                                    prop:value=move || f_amount.get()
                                    on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Note (optional)"</label>
                                <input type="text" class="b-input mb-md" placeholder="ATM cash out"
                                    prop:value=move || f_extra.get()
                                    on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                <button type="button" class="btn-danger w-full" on:click=move |_| {
                                    let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if amt <= 0.0 { ctx.toast_error("Enter an amount greater than 0."); return; }
                                    let n = { let t = f_extra.get(); if t.trim().is_empty() { None } else { Some(t) } };
                                    let mut res = None;
                                    ctx.finance.update(|s| { res = s.minus_money_from_bank(&bid, amt, n, None); });
                                    if let Some((tx, b_upd)) = res {
                                        ctx.sync_tx_upsert(tx);
                                        if let Some((id, bal)) = b_upd { ctx.sync_bank_balance(id, bal); }
                                    }
                                    ctx.toast_success("Withdrawal recorded.");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm withdrawal"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::TransferBanks => {
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Transfer between banks" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">"Transfer between banks"</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <div class="b-well text-transfer mb-sm" style="font-size:var(--text-xs);font-weight:600;">
                                    "Internal transfers are excluded from monthly spending totals."
                                </div>
                                <div class="col gap-sm mb-md">
                                    <div>
                                        <label class="b-field-label">"From bank"</label>
                                        <select class="b-select" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                            {banks.clone().into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                        </select>
                                    </div>
                                    <div>
                                        <label class="b-field-label">"To bank"</label>
                                        <select class="b-select" prop:value=move || f_bank2.get() on:change=move |ev| f_bank2.set(event_target_value(&ev))>
                                            {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                        </select>
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Amount (RM)"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_amount.get()
                                            on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                    </div>
                                </div>
                                <button type="button" class="btn-accent w-full" on:click=move |_| {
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
                                        ctx.toast_success("Transfer saved.");
                                        sub.set(WalletSubDialog::None);
                                    } else {
                                        ctx.toast_error("Select two different banks with sufficient funds.");
                                    }
                                }>"Confirm transfer"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::AddInvestment => {
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Add investment" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">"Add investment or savings"</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <div class="col gap-sm mb-md">
                                    <div>
                                        <label class="b-field-label">"Account name"</label>
                                        <input type="text" class="b-input" placeholder="e.g. ASNB, StashAway, Versa Cash"
                                            prop:value=move || f_name.get() on:input=move |ev| f_name.set(event_target_value(&ev)) />
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Institution"</label>
                                        <input type="text" class="b-input" placeholder="e.g. PNB, Versa Asia"
                                            prop:value=move || f_sub.get() on:input=move |ev| f_sub.set(event_target_value(&ev)) />
                                    </div>
                                    <div class="grid-2">
                                        <div>
                                            <label class="b-field-label">"Initial balance"</label>
                                            <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                                prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                        </div>
                                        <div>
                                            <label class="b-field-label">"Return (% per year)"</label>
                                            <input type="number" step="0.1" class="b-input" placeholder="5.0"
                                                prop:value=move || f_extra.get() on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                        </div>
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Fund from bank (optional)"</label>
                                        <select class="b-select" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                            <option value="">"External funds"</option>
                                            {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                        </select>
                                    </div>
                                </div>
                                <button type="button" class="btn-accent w-full" on:click=move |_| {
                                    let name = f_name.get().trim().to_string();
                                    let bal: f64 = f_amount.get().parse().unwrap_or(0.0);
                                    if name.is_empty() || bal <= 0.0 { ctx.toast_error("Enter a name and positive balance."); return; }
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
                                    ctx.toast_success("Investment saved.");
                                    sub.set(WalletSubDialog::None);
                                }>"Save investment"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::InvDeposit(inv) => {
                    let iid = inv.id.clone();
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Deposit to investment" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">{format!("Add to {}", inv.name)}</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <label class="b-field-label">"Amount"</label>
                                <input type="number" step="0.01" class="b-input mb-sm" placeholder="0.00"
                                    prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Deduct from bank (optional)"</label>
                                <select class="b-select mb-md" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                    <option value="">"External funds"</option>
                                    {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                </select>
                                <button type="button" class="btn-accent w-full" on:click=move |_| {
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
                                    ctx.toast_success("Investment updated.");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm deposit"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::InvWithdraw(inv) => {
                    let iid = inv.id.clone();
                    let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                    view! {
                        <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Withdraw from investment" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">{format!("Withdraw from {}", inv.name)}</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <label class="b-field-label">"Amount to withdraw"</label>
                                <input type="number" step="0.01" class="b-input mb-sm" placeholder="0.00"
                                    prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Deposit into bank"</label>
                                <select class="b-select mb-md" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                    <option value="">"Cash withdrawal"</option>
                                    {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                </select>
                                <button type="button" class="btn-accent w-full" on:click=move |_| {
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
                                    ctx.toast_success("Withdrawal recorded.");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm withdrawal"</button>
                            </div>
                        </div>
                    }.into_any()
                }

                WalletSubDialog::AddLoan => view! {
                    <div class="modal-overlay" on:click=move |_| sub.set(WalletSubDialog::None)>
                        <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Add loan" on:click=|ev| ev.stop_propagation()>
                            <div class="sheet-grabber"></div>
                            <div class="row-between mb-md">
                                <h2 style="font-size:var(--text-xl);font-weight:700;">"Add loan or liability"</h2>
                                <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                    <MatIcon name="close" size=20 />
                                </button>
                            </div>
                            <div class="col gap-sm mb-md">
                                <div>
                                    <label class="b-field-label">"Loan name"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Car loan, SPayLater"
                                        prop:value=move || f_name.get() on:input=move |ev| f_name.set(event_target_value(&ev)) />
                                </div>
                                <div>
                                    <label class="b-field-label">"Provider"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Maybank, SeaMoney"
                                        prop:value=move || f_sub.get() on:input=move |ev| f_sub.set(event_target_value(&ev)) />
                                </div>
                                <div class="grid-2">
                                    <div>
                                        <label class="b-field-label">"Remaining balance"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Monthly payment"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_extra.get() on:input=move |ev| f_extra.set(event_target_value(&ev)) />
                                    </div>
                                </div>
                            </div>
                            <button type="button" class="btn-danger w-full" on:click=move |_| {
                                let name = f_name.get().trim().to_string();
                                let rem: f64 = f_amount.get().parse().unwrap_or(0.0);
                                let mo: f64 = f_extra.get().parse().unwrap_or(0.0);
                                if name.is_empty() || rem <= 0.0 { ctx.toast_error("Enter a loan name and remaining balance."); return; }
                                let mut created = None;
                                ctx.finance.update(|s| {
                                    created = Some(s.add_loan(name, f_sub.get().trim().to_string(), rem, mo, 15, None, None));
                                });
                                if let Some(l) = created { ctx.sync_loan_upsert(l); }
                                ctx.toast_success("Liability saved.");
                                sub.set(WalletSubDialog::None);
                            }>"Save liability"</button>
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
                            <div class="modal-sheet" role="dialog" aria-modal="true" aria-label="Pay down loan" on:click=|ev| ev.stop_propagation()>
                                <div class="sheet-grabber"></div>
                                <div class="row-between mb-md">
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">{format!("Pay down {}", loan.name)}</h2>
                                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| sub.set(WalletSubDialog::None)>
                                        <MatIcon name="close" size=20 />
                                    </button>
                                </div>
                                <div class="wrap gap-xs mb-sm">
                                    <button type="button" class="btn-secondary btn-sm" on:click=move |_| f_amount.set("50".into())>"RM 50"</button>
                                    <button type="button" class="btn-secondary btn-sm" on:click=move |_| f_amount.set("100".into())>"RM 100"</button>
                                    {(mo > 0.0).then(|| view! {
                                        <button type="button" class="btn-secondary btn-sm" on:click=move |_| f_amount.set(format!("{:.2}", mo))>
                                            {format!("Monthly ({:.0})", mo)}
                                        </button>
                                    })}
                                    <button type="button" class="btn-secondary btn-sm" on:click=move |_| f_amount.set(format!("{:.2}", rem))>"Full payoff"</button>
                                </div>
                                <label class="b-field-label">"Repayment amount"</label>
                                <input type="number" step="0.01" class="b-input mb-sm" placeholder="0.00"
                                    prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                <label class="b-field-label">"Deduct from bank (optional)"</label>
                                <select class="b-select mb-md" prop:value=move || f_bank1.get() on:change=move |ev| f_bank1.set(event_target_value(&ev))>
                                    <option value="">"Paid outside Blupp"</option>
                                    {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                </select>
                                <button type="button" class="btn-accent w-full" on:click=move |_| {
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
                                    ctx.toast_success("Loan balance updated.");
                                    sub.set(WalletSubDialog::None);
                                }>"Confirm repayment"</button>
                            </div>
                        </div>
                    }.into_any()
                }
            }}
        </div>
    }
}
