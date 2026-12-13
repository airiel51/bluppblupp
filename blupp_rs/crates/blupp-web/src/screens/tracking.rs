use crate::components::charts::WeeklyIntensityBars;
use crate::components::ui::{BluppEmptyState, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_core::*;
use chrono::Datelike;
use leptos::prelude::*;

/// Full Transactions Ledger: Expenses (Daily, Weekly, Monthly), Income, and Transfers.
#[component]
pub fn TrackingScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let active_tab = RwSignal::new(0usize);
    let timeframe = RwSignal::new(0usize);
    let cat_filter = RwSignal::new(Option::<String>::None);
    let show_search = RwSignal::new(false);
    let search_query = RwSignal::new(String::new());
    let show_all_days = RwSignal::new(false);

    let render_tx_row = move |tx: TransactionItem, s: &FinanceState, show_date: bool| {
        let cat = s.get_category_by_id(&tx.category_id);
        let bank_name = s
            .get_bank_by_id(&tx.bank_account_id)
            .map(|b| b.name.clone())
            .unwrap_or_else(|| "Wallet".into());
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
        } else if tx.tx_type == TransactionType::Expense {
            "tabular text-expense"
        } else {
            "tabular text-positive"
        };
        let date_tag = format!("{}/{}", tx.date.day(), tx.date.month());
        let color_hex = argb_to_css_hex(cat.color);
        let tx_edit = tx.clone();
        let tx_del = tx.id.clone();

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
                        <div class="ios-row-sub truncate">
                            {format!("{}, {}", cat.name, bank_name)}
                        </div>
                        {tx.note.filter(|n| !n.trim().is_empty()).map(|n| view! {
                            <div class="truncate text-transfer" style="font-size:var(--text-xs);margin-top:2px;">{n}</div>
                        })}
                    </div>
                </button>
                <div class="row gap-xs" style="flex-shrink:0;">
                    <div class="col" style="align-items:flex-end;">
                        <span class=amt_cls style="font-weight:700;font-size:var(--text-sm);">
                            {signed}
                        </span>
                        {show_date.then(|| view! {
                            <span class="text-muted" style="font-size:var(--text-xs);">{date_tag}</span>
                        })}
                    </div>
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Delete transaction"
                        on:click=move |_| {
                            let mut bank_upd = None;
                            ctx.finance.update(|st| {
                                if let Some((_, b)) = st.delete_transaction(&tx_del) {
                                    bank_upd = b;
                                }
                            });
                            ctx.sync_tx_delete(tx_del.clone());
                            if let Some((bid, bal)) = bank_upd {
                                ctx.sync_bank_balance(bid, bal);
                            }
                            ctx.toast_info("Transaction deleted.");
                        }
                    >
                        <MatIcon name="delete_outline" size=18 color="var(--color-expense)" />
                    </button>
                </div>
            </div>
        }
    };

    view! {
        <div class="blupp-page-narrow">
            // Header
            <div class="row-between gap-sm mb-md">
                <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;">"Transactions"</h1>
                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Toggle search"
                        on:click=move |_| {
                            let next = !show_search.get();
                            show_search.set(next);
                            if !next { search_query.set(String::new()); }
                        }
                    >
                        <MatIcon name=if show_search.get() { "close" } else { "search" } size=20 />
                    </button>
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Category budgets"
                        on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                    >
                        <MatIcon name="tune" size=20 />
                    </button>
                </div>
            </div>

            // Segmented Tabs
            <div class="b-segmented mb-md" role="tablist" aria-label="Transaction type">
                <button
                    type="button"
                    role="tab"
                    aria-selected=move || active_tab.get() == 0
                    class=move || if active_tab.get() == 0 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                    on:click=move |_| active_tab.set(0)
                >"Expenses"</button>
                <button
                    type="button"
                    role="tab"
                    aria-selected=move || active_tab.get() == 1
                    class=move || if active_tab.get() == 1 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                    on:click=move |_| active_tab.set(1)
                >"Income"</button>
                <button
                    type="button"
                    role="tab"
                    aria-selected=move || active_tab.get() == 2
                    class=move || if active_tab.get() == 2 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                    on:click=move |_| active_tab.set(2)
                >"Transfers"</button>
            </div>

            // Search Input
            <Show when=move || show_search.get() || active_tab.get() != 0>
                <div class="mb-md">
                    <input
                        type="search"
                        class="b-input b-input-pill"
                        aria-label="Filter transactions"
                        placeholder=move || match active_tab.get() {
                            1 => "Search income entries",
                            2 => "Search transfers and investments",
                            _ => "Search expenses by title or note",
                        }
                        prop:value=move || search_query.get()
                        on:input=move |ev| search_query.set(event_target_value(&ev))
                    />
                </div>
            </Show>

            {move || {
                match active_tab.get() {
                    // TAB 0: EXPENSES (Budget header & chips isolated from search_query typing!)
                    0 => {
                        let exp_cats: Vec<CategoryItem> = ctx.finance.with(|s| {
                            s.categories
                                .iter()
                                .filter(|c| {
                                    c.tx_type == TransactionType::Expense
                                        && !matches!(
                                            c.id.as_str(),
                                            "bank_transfer" | "investment_deposit" | "investment" | "savings"
                                        )
                                })
                                .cloned()
                                .collect()
                        });

                        view! {
                            <div>
                                // Budget Summary Card (only re-runs on finance or cat_filter change, NOT search typing)
                                {move || {
                                    let sel_cat = cat_filter.get();
                                    ctx.finance.with(|s| {
                                        let (title_lbl, spent, budget, rem) = if let Some(ref cid) = sel_cat {
                                            let c = s.get_category_by_id(cid);
                                            (
                                                format!("{} budget", c.name),
                                                s.get_category_spent_this_month(cid),
                                                s.get_category_budget(cid),
                                                s.get_category_budget_remaining(cid),
                                            )
                                        } else {
                                            (
                                                "Monthly spending".to_string(),
                                                s.total_expenses_this_month(),
                                                s.monthly_spending_budget,
                                                s.spending_balance_left(),
                                            )
                                        };
                                        let ratio = if budget > 0.0 { (spent / budget).clamp(0.0, 1.0) } else { 0.0 };
                                        let pct = if budget > 0.0 { (spent / budget * 100.0).clamp(0.0, 999.0) } else { 0.0 };
                                        let is_over = budget > 0.0 && spent > budget;
                                        let fill_cls = if is_over {
                                            "b-progress-fill b-progress-fill--expense"
                                        } else if pct > 85.0 {
                                            "b-progress-fill b-progress-fill--warning"
                                        } else {
                                            "b-progress-fill"
                                        };
                                        view! {
                                            <div class="b-card b-card-lg mb-md">
                                                <div class="row-between mb-xs">
                                                    <span class="text-muted" style="font-size:var(--text-sm);font-weight:600;">
                                                        {title_lbl}
                                                    </span>
                                                    {if budget <= 0.0 {
                                                        view! {
                                                            <button
                                                                type="button"
                                                                class="b-pill b-pill--accent"
                                                                on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                                                            >"Set limit"</button>
                                                        }.into_any()
                                                    } else if is_over {
                                                        view! {
                                                            <span class="b-pill b-pill--expense">
                                                                {format!("Over by {}", s.format_currency(spent - budget))}
                                                            </span>
                                                        }.into_any()
                                                    } else {
                                                        view! {
                                                            <span class="b-pill b-pill--accent">
                                                                {format!("{:.0}% used", pct)}
                                                            </span>
                                                        }.into_any()
                                                    }}
                                                </div>
                                                <div class="row-between mb-sm">
                                                    <span class="serif-num" style="font-size:28px;">{s.format_currency(spent)}</span>
                                                    <button
                                                        type="button"
                                                        class="btn-icon"
                                                        aria-label="Edit budgets"
                                                        on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                                                    >
                                                        <MatIcon name="tune" size=19 />
                                                    </button>
                                                </div>
                                                <div class="b-progress-track mb-sm">
                                                    <div
                                                        class=fill_cls
                                                        style=format!("transform:scaleX({:.4});", ratio)
                                                    ></div>
                                                </div>
                                                <div class="row-between text-muted" style="font-size:var(--text-xs);">
                                                    <span>
                                                        {if budget <= 0.0 {
                                                            "No spending limit set".to_string()
                                                        } else if is_over {
                                                            format!("Over limit by {}", s.format_currency((spent - budget).abs()))
                                                        } else {
                                                            format!("Remaining: {}", s.format_currency(rem))
                                                        }}
                                                    </span>
                                                    <span>
                                                        {if budget > 0.0 { format!("Target: {}", s.format_currency(budget)) } else { String::new() }}
                                                    </span>
                                                </div>
                                            </div>
                                        }
                                    })
                                }}

                                // Timeframe Selector
                                <div class="b-segmented mb-sm" role="tablist" aria-label="Timeframe">
                                    <button type="button" class=move || if timeframe.get() == 0 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                        on:click=move |_| timeframe.set(0)>"Daily"</button>
                                    <button type="button" class=move || if timeframe.get() == 1 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                        on:click=move |_| timeframe.set(1)>"Weekly"</button>
                                    <button type="button" class=move || if timeframe.get() == 2 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                        on:click=move |_| timeframe.set(2)>"Monthly"</button>
                                </div>

                                // Category Filter Chips
                                <div class="chip-row mb-md">
                                    <button
                                        type="button"
                                        class=move || if cat_filter.get().is_none() { "filter-chip active" } else { "filter-chip" }
                                        on:click=move |_| cat_filter.set(None)
                                    >"All"</button>
                                    {exp_cats.into_iter().map(|c| {
                                        let cid = c.id.clone();
                                        let cid_click = c.id.clone();
                                        let short = c.name.split(" & ").next().unwrap_or(&c.name).to_string();
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if cat_filter.get().as_deref() == Some(cid.as_str()) { "filter-chip active" } else { "filter-chip" }
                                                on:click=move |_| cat_filter.set(Some(cid_click.clone()))
                                            >{short}</button>
                                        }
                                    }).collect_view()}
                                </div>

                                // Filtered Expense History (zero FinanceState clone via .with)
                                {move || {
                                    let tf = timeframe.get();
                                    let sel_cat = cat_filter.get();
                                    let q = search_query.get().trim().to_lowercase();
                                    let show_all = show_all_days.get();
                                    let today = now_local().date();

                                    ctx.finance.with(|s| {
                                        let matches_q = |tx: &TransactionItem| -> bool {
                                            q.is_empty()
                                                || tx.title.to_lowercase().contains(&q)
                                                || tx.note.as_deref().unwrap_or("").to_lowercase().contains(&q)
                                        };
                                        match tf {
                                            0 => {
                                                let mut groups = s.daily_expense_history();
                                                for g in &mut groups {
                                                    g.items.retain(|t| matches_q(t) && sel_cat.as_deref().map(|c| c == t.category_id).unwrap_or(true));
                                                    g.total_expense = g.items.iter().map(|t| t.amount).sum();
                                                }
                                                groups.retain(|g| !g.items.is_empty());
                                                let total_days = groups.len();
                                                let display_limit = if show_all { total_days } else { 3.min(total_days) };

                                                view! {
                                                    <div>
                                                        <div class="grid-2 mb-md">
                                                            <div class="b-card">
                                                                <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Today"</div>
                                                                <div class="serif-num text-expense mt-xs" style="font-size:22px;">
                                                                    {s.format_currency(s.today_expense_total())}
                                                                </div>
                                                            </div>
                                                            <div class="b-card">
                                                                <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Yesterday"</div>
                                                                <div class="serif-num mt-xs" style="font-size:22px;">
                                                                    {s.format_currency(s.yesterday_expense_total())}
                                                                </div>
                                                            </div>
                                                        </div>

                                                        {if groups.is_empty() {
                                                            view! {
                                                                <BluppEmptyState
                                                                    icon="receipt_long"
                                                                    title="No matching expenses"
                                                                    description="Clear your search or category filter, or add a new expense."
                                                                />
                                                            }.into_any()
                                                        } else {
                                                            view! {
                                                                <div class="col gap-md">
                                                                    {groups.into_iter().take(display_limit).map(|g| {
                                                                        let lbl = g.label(today);
                                                                        let cnt = g.items.len();
                                                                        let tot = s.format_currency(g.total_expense);
                                                                        let g_dt = g.date;
                                                                        view! {
                                                                            <div class="col gap-xs">
                                                                                <div class="row-between">
                                                                                    <div class="row gap-xs">
                                                                                        <span style="font-weight:700;font-size:var(--text-md);">{lbl}</span>
                                                                                        <span class="b-pill b-pill--muted">{format!("{} items", cnt)}</span>
                                                                                    </div>
                                                                                    <div class="row gap-xs">
                                                                                        <span class="tabular text-expense" style="font-weight:700;font-size:var(--text-sm);">{tot}</span>
                                                                                        <button
                                                                                            type="button"
                                                                                            class="btn-icon"
                                                                                            aria-label="Add expense for this date"
                                                                                            on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                                                                preselected_date: Some(g_dt),
                                                                                                existing_tx: None,
                                                                                                initial_type: Some(TransactionType::Expense),
                                                                                            })
                                                                                        >
                                                                                            <MatIcon name="add" size=18 />
                                                                                        </button>
                                                                                    </div>
                                                                                </div>
                                                                                <div class="ios-group">
                                                                                    {g.items.into_iter().map(|tx| render_tx_row(tx, s, false)).collect_view()}
                                                                                </div>
                                                                            </div>
                                                                        }
                                                                    }).collect_view()}

                                                                    {(total_days > 3).then(|| view! {
                                                                        <button
                                                                            type="button"
                                                                            class="btn-secondary w-full"
                                                                            on:click=move |_| show_all_days.update(|v| *v = !*v)
                                                                        >
                                                                            {if show_all {
                                                                                "Hide earlier days".to_string()
                                                                            } else {
                                                                                format!("Show {} earlier days", total_days - 3)
                                                                            }}
                                                                        </button>
                                                                    })}
                                                                </div>
                                                            }.into_any()
                                                        }}
                                                    </div>
                                                }.into_any()
                                            }
                                            1 => {
                                                let weeks = s.weekly_expense_history();
                                                view! {
                                                    <div>
                                                        <div class="grid-2 mb-md">
                                                            <div class="b-card">
                                                                <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"This week"</div>
                                                                <div class="serif-num text-accent mt-xs" style="font-size:22px;">
                                                                    {s.format_currency(s.this_week_expense_total())}
                                                                </div>
                                                            </div>
                                                            <div class="b-card">
                                                                <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Last week"</div>
                                                                <div class="serif-num mt-xs" style="font-size:22px;">
                                                                    {s.format_currency(s.last_week_expense_total())}
                                                                </div>
                                                            </div>
                                                        </div>
                                                        <div class="col gap-md">
                                                            {weeks.into_iter().map(|wk| {
                                                                let lbl = wk.label();
                                                                let range = wk.date_range_formatted();
                                                                let tot = s.format_currency(wk.total_expense);
                                                                let items: Vec<_> = wk.items.into_iter().filter(|t| matches_q(t) && sel_cat.as_deref().map(|c| c == t.category_id).unwrap_or(true)).collect();
                                                                view! {
                                                                    <div class="ios-group">
                                                                        <div style="padding:var(--space-md);">
                                                                            <div class="row-between">
                                                                                <div>
                                                                                    <div class="row gap-xs">
                                                                                        <span style="font-weight:700;">{lbl}</span>
                                                                                        {(wk.week_index == 0).then(|| view! {
                                                                                            <span class="b-pill b-pill--accent">"Current"</span>
                                                                                        })}
                                                                                    </div>
                                                                                    <div class="text-muted" style="font-size:var(--text-xs);margin-top:2px;">{range}</div>
                                                                                </div>
                                                                                <span class="serif-num text-expense" style="font-size:19px;">{tot}</span>
                                                                            </div>
                                                                            <WeeklyIntensityBars daily=wk.daily_spending />
                                                                        </div>
                                                                        {(!items.is_empty()).then(|| view! {
                                                                            <div style="border-top:1px solid var(--color-rule-soft);">
                                                                                {items.into_iter().map(|tx| render_tx_row(tx, s, true)).collect_view()}
                                                                            </div>
                                                                        })}
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            }
                                            _ => {
                                                let months = s.monthly_expense_history();
                                                view! {
                                                    <div>
                                                        <div class="grid-2 mb-md">
                                                            <div class="b-card">
                                                                <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Spent this month"</div>
                                                                <div class="serif-num text-expense mt-xs" style="font-size:22px;">
                                                                    {s.format_currency(s.total_expenses_this_month())}
                                                                </div>
                                                            </div>
                                                            <div class="b-card">
                                                                <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Budget remaining"</div>
                                                                <div class="serif-num text-accent mt-xs" style="font-size:22px;">
                                                                    {s.format_currency(s.spending_balance_left())}
                                                                </div>
                                                            </div>
                                                        </div>
                                                        <div class="col gap-md">
                                                            {months.into_iter().map(|mg| {
                                                                let lbl = mg.label();
                                                                let tot = s.format_currency(mg.total_expense);
                                                                let is_cur = mg.year == today.year() && mg.month == today.month();
                                                                let mut chips: Vec<_> = mg.category_breakdown.into_iter().collect();
                                                                chips.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                                                                let items: Vec<_> = mg.items.into_iter().filter(|t| matches_q(t) && sel_cat.as_deref().map(|c| c == t.category_id).unwrap_or(true)).collect();
                                                                view! {
                                                                    <div class="ios-group">
                                                                        <div style="padding:var(--space-md);">
                                                                            <div class="row-between mb-sm">
                                                                                <div class="row gap-xs">
                                                                                    <span style="font-weight:700;font-size:var(--text-base);">{lbl}</span>
                                                                                    {is_cur.then(|| view! {
                                                                                        <span class="b-pill b-pill--accent">"Active"</span>
                                                                                    })}
                                                                                </div>
                                                                                <span class="serif-num text-expense" style="font-size:19px;">{tot}</span>
                                                                            </div>
                                                                            <div class="wrap gap-xs">
                                                                                {chips.into_iter().map(|(cid, amt)| {
                                                                                    let c = s.get_category_by_id(&cid);
                                                                                    view! {
                                                                                        <span class="b-pill b-pill--muted">
                                                                                            {format!("{}: {}", c.name.split(" & ").next().unwrap_or(&c.name), s.format_currency(amt))}
                                                                                        </span>
                                                                                    }
                                                                                }).collect_view()}
                                                                            </div>
                                                                        </div>
                                                                        {(!items.is_empty()).then(|| view! {
                                                                            <div style="border-top:1px solid var(--color-rule-soft);">
                                                                                {items.into_iter().map(|tx| render_tx_row(tx, s, true)).collect_view()}
                                                                            </div>
                                                                        })}
                                                                    </div>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    </div>
                                                }.into_any()
                                            }
                                        }
                                    })
                                }}
                            </div>
                        }.into_any()
                    }

                    // TAB 1: INCOME
                    1 => {
                        let q = search_query.get().trim().to_lowercase();
                        ctx.finance.with(|s| {
                            let items: Vec<TransactionItem> = s
                                .transactions
                                .iter()
                                .filter(|t| {
                                    t.tx_type == TransactionType::Income
                                        && !s.is_transfer_or_top_up(t)
                                        && (q.is_empty()
                                            || t.title.to_lowercase().contains(&q)
                                            || t.note.as_deref().unwrap_or("").to_lowercase().contains(&q))
                                })
                                .cloned()
                                .collect();
                            view! {
                                <div>
                                    <div class="b-card-hero mb-md">
                                        <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Monthly income"</div>
                                        <div class="serif-num text-accent mt-xs" style="font-size:30px;">
                                            {s.format_currency(s.total_income_this_month())}
                                        </div>
                                        <div class="text-sec mt-xs" style="font-size:var(--text-sm);">
                                            "Adds directly to your bank balances and net worth."
                                        </div>
                                    </div>
                                    {if items.is_empty() {
                                        view! {
                                            <BluppEmptyState
                                                icon="account_balance_wallet"
                                                title="No income entries yet"
                                                description="Log salary, freelance payouts, or dividends."
                                                action_label="Add income"
                                                on_action=Callback::new(move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                    preselected_date: None,
                                                    existing_tx: None,
                                                    initial_type: Some(TransactionType::Income),
                                                }))
                                            />
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="ios-group">
                                                {items.into_iter().map(|tx| render_tx_row(tx, s, true)).collect_view()}
                                            </div>
                                        }.into_any()
                                    }}
                                </div>
                            }
                        }).into_any()
                    }

                    // TAB 2: TRANSFERS AND ASSETS
                    _ => {
                        let q = search_query.get().trim().to_lowercase();
                        ctx.finance.with(|s| {
                            let items: Vec<TransactionItem> = s
                                .transactions
                                .iter()
                                .filter(|t| {
                                    s.is_transfer_or_top_up(t)
                                        && (q.is_empty()
                                            || t.title.to_lowercase().contains(&q)
                                            || t.note.as_deref().unwrap_or("").to_lowercase().contains(&q))
                                })
                                .cloned()
                                .collect();
                            view! {
                                <div>
                                    <div class="b-card b-card-lg mb-md">
                                        <div class="row-between mb-xs">
                                            <span class="text-transfer" style="font-size:var(--text-sm);font-weight:600;">"Transfers and assets"</span>
                                            <span class="b-pill b-pill--transfer">"Excluded from spend"</span>
                                        </div>
                                        <div class="serif-num mt-xs" style="font-size:28px;">
                                            {s.format_currency(s.total_transfers_this_month())}
                                        </div>
                                        <p class="text-muted mt-xs" style="font-size:var(--text-sm);">
                                            "Internal bank transfers and investment deposits are tracked separately from living expenses."
                                        </p>
                                        <div class="b-well row-between mt-md">
                                            <span class="text-sec" style="font-size:var(--text-sm);">"Investments and savings"</span>
                                            <span class="tabular text-transfer" style="font-weight:700;font-size:var(--text-sm);">
                                                {s.format_currency(s.total_investments_and_savings())}
                                            </span>
                                        </div>
                                    </div>
                                    {if items.is_empty() {
                                        view! {
                                            <BluppEmptyState
                                                icon="swap_horiz"
                                                title="No transfer activity yet"
                                                description="Bank-to-bank transfers and investment deposits appear here."
                                            />
                                        }.into_any()
                                    } else {
                                        view! {
                                            <div class="ios-group">
                                                {items.into_iter().map(|tx| render_tx_row(tx, s, true)).collect_view()}
                                            </div>
                                        }.into_any()
                                    }}
                                </div>
                            }
                        }).into_any()
                    }
                }
            }}
        </div>
    }
}
