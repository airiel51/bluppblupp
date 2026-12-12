use crate::components::charts::WeeklyIntensityBars;
use crate::components::ui::{BluppEmptyState, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_core::*;
use chrono::Datelike;
use leptos::prelude::*;

/// Full Transactions Ledger: Expenses (Daily/Weekly/Monthly + filters), Income, Transfers (`tracking_screen.dart`).
#[component]
pub fn TrackingScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let active_tab = RwSignal::new(0usize); // 0=Expenses, 1=Income, 2=Transfers
    let timeframe = RwSignal::new(0usize); // 0=Daily, 1=Weekly, 2=Monthly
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
            format!("⇄ {}", s.format_currency(tx.amount))
        } else if tx.tx_type == TransactionType::Expense {
            format!("-{}", s.format_currency(tx.amount))
        } else {
            format!("+{}", s.format_currency(tx.amount))
        };
        let amt_color = if is_tf {
            "var(--transfer)"
        } else if tx.tx_type == TransactionType::Expense {
            "var(--expense)"
        } else {
            "var(--accent-ink)"
        };
        let date_tag = format!("{}/{}", tx.date.day(), tx.date.month());
        let color_hex = argb_to_css_hex(cat.color);
        let tx_edit = tx.clone();
        let tx_del = tx.id.clone();

        view! {
            <div class="b-card row-between gap-10" style="padding:12px 14px;">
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
                        <div class="text-muted truncate" style="font-size:11.5px;">
                            {format!("{} • {}", cat.name, bank_name)}
                        </div>
                        {tx.note.filter(|n| !n.trim().is_empty()).map(|n| view! {
                            <div class="truncate text-transfer" style="font-size:11px;font-style:italic;">{n}</div>
                        })}
                    </div>
                </div>
                <div class="row gap-8">
                    <div class="col" style="align-items:flex-end;">
                        <span class="tabular" style=format!("font-weight:800;font-size:13.5px;color:{};", amt_color)>
                            {signed}
                        </span>
                        {show_date.then(|| view! {
                            <span class="text-muted" style="font-size:10.5px;">{date_tag}</span>
                        })}
                    </div>
                    <button
                        class="text-expense"
                        title="Delete transaction"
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
                            ctx.toast_info("Transaction deleted & balance restored.");
                        }
                    >
                        <MatIcon name="delete_outline" size=18 />
                    </button>
                </div>
            </div>
        }
    };

    view! {
        <div class="blupp-page-narrow">
            // Header
            <div class="row-between mb-16">
                <h1 style="margin:0;font-size:26px;font-weight:800;letter-spacing:-0.03em;">"Transactions"</h1>
                <div class="row gap-8">
                    <button
                        class="btn-icon"
                        title="Search"
                        on:click=move |_| {
                            let next = !show_search.get();
                            show_search.set(next);
                            if !next { search_query.set(String::new()); }
                        }
                    >
                        <MatIcon name=if show_search.get() { "close" } else { "search" } size=19 />
                    </button>
                    <button
                        class="btn-icon"
                        title="Category Budgets"
                        on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                    >
                        <MatIcon name="tune" size=19 />
                    </button>
                </div>
            </div>

            // Top Segmented Tabs: Expenses | Income | Transfers
            <div class="b-segmented mb-16">
                <button class=move || if active_tab.get() == 0 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                    on:click=move |_| active_tab.set(0)>"Expenses"</button>
                <button class=move || if active_tab.get() == 1 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                    on:click=move |_| active_tab.set(1)>"Income"</button>
                <button class=move || if active_tab.get() == 2 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                    on:click=move |_| active_tab.set(2)>"Transfers"</button>
            </div>

            // Collapsible or Always-on Search
            <Show when=move || show_search.get() || active_tab.get() != 0>
                <div class="mb-14">
                    <input
                        type="text"
                        class="b-input b-input-pill"
                        placeholder=move || match active_tab.get() {
                            1 => "Search income entries (e.g. Salary, Freelance, Bonus)...",
                            2 => "Search transfers & investments (e.g. ASNB, CIMB)...",
                            _ => "Search expenses (e.g. Starbucks, Groceries, Grab)...",
                        }
                        prop:value=move || search_query.get()
                        on:input=move |ev| search_query.set(event_target_value(&ev))
                    />
                </div>
            </Show>

            {move || {
                let s = ctx.finance.get();
                let q = search_query.get().trim().to_lowercase();
                let matches_q = |tx: &TransactionItem| -> bool {
                    q.is_empty()
                        || tx.title.to_lowercase().contains(&q)
                        || tx.note.as_deref().unwrap_or("").to_lowercase().contains(&q)
                };

                match active_tab.get() {
                    // =====================================================
                    // TAB 0: EXPENSES
                    // =====================================================
                    0 => {
                        let sel_cat = cat_filter.get();
                        let (title_lbl, spent, budget, rem) = if let Some(ref cid) = sel_cat {
                            let c = s.get_category_by_id(cid);
                            (
                                format!("{} BUDGET", c.name.to_uppercase()),
                                s.get_category_spent_this_month(cid),
                                s.get_category_budget(cid),
                                s.get_category_budget_remaining(cid),
                            )
                        } else {
                            (
                                "TOTAL EXPENSE THIS MONTH".to_string(),
                                s.total_expenses_this_month(),
                                s.monthly_spending_budget,
                                s.spending_balance_left(),
                            )
                        };
                        let pct = if budget > 0.0 { (spent / budget * 100.0).clamp(0.0, 999.0) } else { 0.0 };
                        let is_over = budget > 0.0 && spent > budget;
                        let bar_color = if is_over {
                            "var(--expense)"
                        } else if pct > 85.0 {
                            "var(--warning)"
                        } else {
                            "var(--accent)"
                        };

                        let exp_cats: Vec<CategoryItem> = s
                            .categories
                            .iter()
                            .filter(|c| {
                                c.tx_type == TransactionType::Expense
                                    && !matches!(
                                        c.id.as_str(),
                                        "bank_transfer" | "investment_deposit" | "investment" | "savings"
                                    )
                            })
                            .cloned()
                            .collect();

                        let tf = timeframe.get();
                        let today = now_local().date();

                        view! {
                            <div>
                                // Adaptive Budget Summary Card
                                <div class="b-card b-card-lg mb-14" style="padding:18px;">
                                    <div class="row-between mb-6">
                                        <span class="text-muted" style="font-size:11px;font-weight:800;letter-spacing:0.06em;">{title_lbl}</span>
                                        {if budget <= 0.0 {
                                            view! {
                                                <button
                                                    class="b-pill"
                                                    style="background:var(--accent-tint);color:var(--accent-ink);"
                                                    on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)
                                                >"+ Set Limit"</button>
                                            }.into_any()
                                        } else if is_over {
                                            view! {
                                                <span class="b-pill" style="background:rgba(224,102,82,0.16);color:var(--expense);">
                                                    {format!("Over by {}", s.format_currency(spent - budget))}
                                                </span>
                                            }.into_any()
                                        } else {
                                            view! {
                                                <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">
                                                    {format!("{:.0}% Used", pct)}
                                                </span>
                                            }.into_any()
                                        }}
                                    </div>
                                    <div class="row-between mb-10">
                                        <span class="serif-num" style="font-size:26px;">{s.format_currency(spent)}</span>
                                        <button class="btn-icon" on:click=move |_| ctx.open_modal(ActiveModal::CategoryBudgets)>
                                            <MatIcon name="tune" size=17 />
                                        </button>
                                    </div>
                                    <div class="b-progress-track mb-10">
                                        <div class="b-progress-fill" style=format!("width:{:.1}%;background:{};", pct.min(100.0), bar_color)></div>
                                    </div>
                                    <div class="row-between text-muted" style="font-size:12px;">
                                        <span>
                                            {if budget <= 0.0 {
                                                "No spending limit configured".to_string()
                                            } else if is_over {
                                                format!("Over budget: {}", s.format_currency((spent - budget).abs()))
                                            } else {
                                                format!("Spending Balance Left: {}", s.format_currency(rem))
                                            }}
                                        </span>
                                        <span>{if budget > 0.0 { format!("Budget: {}", s.format_currency(budget)) } else { String::new() }}</span>
                                    </div>
                                </div>

                                // Timeframe Selector: Daily | Weekly | Monthly
                                <div class="b-segmented mb-12">
                                    <button class=move || if timeframe.get() == 0 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                        on:click=move |_| timeframe.set(0)>"Daily"</button>
                                    <button class=move || if timeframe.get() == 1 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                        on:click=move |_| timeframe.set(1)>"Weekly"</button>
                                    <button class=move || if timeframe.get() == 2 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                        on:click=move |_| timeframe.set(2)>"Monthly"</button>
                                </div>

                                // Category Filter Chips
                                <div class="b-segmented mb-16">
                                    <button
                                        class=move || if cat_filter.get().is_none() { "b-seg-btn active" } else { "b-seg-btn" }
                                        on:click=move |_| cat_filter.set(None)
                                    >"All"</button>
                                    {exp_cats.into_iter().map(|c| {
                                        let cid = c.id.clone();
                                        let cid_click = c.id.clone();
                                        let short = c.name.split(" & ").next().unwrap_or(&c.name).to_string();
                                        view! {
                                            <button
                                                class=move || if cat_filter.get().as_deref() == Some(cid.as_str()) { "b-seg-btn active" } else { "b-seg-btn" }
                                                on:click=move |_| cat_filter.set(Some(cid_click.clone()))
                                            >{short}</button>
                                        }
                                    }).collect_view()}
                                </div>

                                // Timeframe Content
                                {match tf {
                                    0 => {
                                        let mut groups = s.daily_expense_history();
                                        for g in &mut groups {
                                            g.items.retain(|t| matches_q(t) && sel_cat.as_deref().map(|c| c == t.category_id).unwrap_or(true));
                                            g.total_expense = g.items.iter().map(|t| t.amount).sum();
                                        }
                                        groups.retain(|g| !g.items.is_empty());
                                        let total_days = groups.len();
                                        let display_limit = if show_all_days.get() { total_days } else { 3.min(total_days) };

                                        view! {
                                            <div>
                                                <div class="grid-2 mb-14">
                                                    <div class="b-card" style="padding:14px;">
                                                        <div class="text-muted" style="font-size:10.5px;font-weight:700;">"TODAY'S SPENT"</div>
                                                        <div class="serif-num text-expense mt-8" style="font-size:20px;">{s.format_currency(s.today_expense_total())}</div>
                                                    </div>
                                                    <div class="b-card" style="padding:14px;">
                                                        <div class="text-muted" style="font-size:10.5px;font-weight:700;">"YESTERDAY"</div>
                                                        <div class="serif-num mt-8" style="font-size:20px;">{s.format_currency(s.yesterday_expense_total())}</div>
                                                    </div>
                                                </div>

                                                {if groups.is_empty() {
                                                    view! {
                                                        <BluppEmptyState
                                                            icon="receipt_long"
                                                            title="No matching expenses"
                                                            description="Adjust your search/category filter or log a new expense."
                                                        />
                                                    }.into_any()
                                                } else {
                                                    view! {
                                                        <div class="col gap-12">
                                                            {groups.into_iter().take(display_limit).map(|g| {
                                                                let lbl = g.label(today);
                                                                let cnt = g.items.len();
                                                                let tot = s.format_currency(g.total_expense);
                                                                let g_dt = g.date;
                                                                view! {
                                                                    <div class="col gap-8">
                                                                        <div class="row-between" style="padding:2px 4px;">
                                                                            <div class="row gap-8">
                                                                                <span style="font-weight:800;font-size:14px;">{lbl}</span>
                                                                                <span class="b-pill" style="background:var(--surface-light);color:var(--text-muted);">
                                                                                    {format!("{} tx", cnt)}
                                                                                </span>
                                                                            </div>
                                                                            <div class="row gap-8">
                                                                                <span class="tabular text-expense" style="font-weight:800;">{tot}</span>
                                                                                <button
                                                                                    class="btn-icon"
                                                                                    style="width:28px;height:28px;"
                                                                                    title="Log entry for this day"
                                                                                    on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                                                        preselected_date: Some(g_dt),
                                                                                        existing_tx: None,
                                                                                        initial_type: Some(TransactionType::Expense),
                                                                                    })
                                                                                >
                                                                                    <MatIcon name="add" size=15 />
                                                                                </button>
                                                                            </div>
                                                                        </div>
                                                                        {g.items.into_iter().map(|tx| render_tx_row(tx, &s, false)).collect_view()}
                                                                    </div>
                                                                }
                                                            }).collect_view()}

                                                            {(total_days > 3).then(|| view! {
                                                                <button
                                                                    class="btn-secondary btn-pill"
                                                                    on:click=move |_| show_all_days.update(|v| *v = !*v)
                                                                >
                                                                    {if show_all_days.get() {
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
                                                <div class="grid-2 mb-14">
                                                    <div class="b-card" style="padding:14px;">
                                                        <div class="text-muted" style="font-size:10.5px;font-weight:700;">"THIS WEEK"</div>
                                                        <div class="serif-num text-accent mt-8" style="font-size:20px;">{s.format_currency(s.this_week_expense_total())}</div>
                                                    </div>
                                                    <div class="b-card" style="padding:14px;">
                                                        <div class="text-muted" style="font-size:10.5px;font-weight:700;">"LAST WEEK"</div>
                                                        <div class="serif-num mt-8" style="font-size:20px;">{s.format_currency(s.last_week_expense_total())}</div>
                                                    </div>
                                                </div>
                                                <div class="col gap-12">
                                                    {weeks.into_iter().map(|wk| {
                                                        let lbl = wk.label();
                                                        let range = wk.date_range_formatted();
                                                        let tot = s.format_currency(wk.total_expense);
                                                        let items: Vec<_> = wk.items.into_iter().filter(|t| matches_q(t) && sel_cat.as_deref().map(|c| c == t.category_id).unwrap_or(true)).collect();
                                                        view! {
                                                            <div class="b-card">
                                                                <div class="row-between">
                                                                    <div>
                                                                        <div class="row gap-8">
                                                                            <span style="font-weight:800;">{lbl}</span>
                                                                            {(wk.week_index == 0).then(|| view! {
                                                                                <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">"CURRENT"</span>
                                                                            })}
                                                                        </div>
                                                                        <div class="text-muted" style="font-size:11.5px;">{range}</div>
                                                                    </div>
                                                                    <span class="serif-num text-expense" style="font-size:18px;">{tot}</span>
                                                                </div>
                                                                <WeeklyIntensityBars daily=wk.daily_spending />
                                                                <div class="col gap-8">
                                                                    {items.into_iter().map(|tx| render_tx_row(tx, &s, true)).collect_view()}
                                                                </div>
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
                                                <div class="grid-2 mb-14">
                                                    <div class="b-card" style="padding:14px;">
                                                        <div class="text-muted" style="font-size:10.5px;font-weight:700;">"THIS MONTH SPENT"</div>
                                                        <div class="serif-num text-expense mt-8" style="font-size:20px;">{s.format_currency(s.total_expenses_this_month())}</div>
                                                    </div>
                                                    <div class="b-card" style="padding:14px;">
                                                        <div class="text-muted" style="font-size:10.5px;font-weight:700;">"SPENDING POOL LEFT"</div>
                                                        <div class="serif-num text-accent mt-8" style="font-size:20px;">{s.format_currency(s.spending_balance_left())}</div>
                                                    </div>
                                                </div>
                                                <div class="col gap-12">
                                                    {months.into_iter().map(|mg| {
                                                        let lbl = mg.label();
                                                        let tot = s.format_currency(mg.total_expense);
                                                        let is_cur = mg.year == today.year() && mg.month == today.month();
                                                        let mut chips: Vec<_> = mg.category_breakdown.into_iter().collect();
                                                        chips.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
                                                        let items: Vec<_> = mg.items.into_iter().filter(|t| matches_q(t) && sel_cat.as_deref().map(|c| c == t.category_id).unwrap_or(true)).collect();
                                                        view! {
                                                            <div class="b-card">
                                                                <div class="row-between mb-10">
                                                                    <div class="row gap-8">
                                                                        <span style="font-weight:800;font-size:15px;">{lbl}</span>
                                                                        {is_cur.then(|| view! {
                                                                            <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">"ACTIVE"</span>
                                                                        })}
                                                                    </div>
                                                                    <span class="serif-num text-expense" style="font-size:18px;">{tot}</span>
                                                                </div>
                                                                <div class="wrap gap-6 mb-12">
                                                                    {chips.into_iter().map(|(cid, amt)| {
                                                                        let c = s.get_category_by_id(&cid);
                                                                        view! {
                                                                            <span class="b-pill" style=format!("background:{};color:#fff;", argb_to_css_hex(c.color))>
                                                                                {format!("{}: {}", c.name.split(" & ").next().unwrap_or(&c.name), s.format_currency(amt))}
                                                                            </span>
                                                                        }
                                                                    }).collect_view()}
                                                                </div>
                                                                <div class="col gap-8">
                                                                    {items.into_iter().map(|tx| render_tx_row(tx, &s, true)).collect_view()}
                                                                </div>
                                                            </div>
                                                        }
                                                    }).collect_view()}
                                                </div>
                                            </div>
                                        }.into_any()
                                    }
                                }}
                            </div>
                        }.into_any()
                    }

                    // =====================================================
                    // TAB 1: INCOME
                    // =====================================================
                    1 => {
                        let items: Vec<TransactionItem> = s
                            .transactions
                            .iter()
                            .filter(|t| t.tx_type == TransactionType::Income && !s.is_transfer_or_top_up(t) && matches_q(t))
                            .cloned()
                            .collect();
                        view! {
                            <div>
                                <div class="b-card b-card-hero mb-16">
                                    <div class="text-muted" style="font-size:11px;font-weight:800;letter-spacing:0.06em;">"TOTAL INCOME THIS MONTH"</div>
                                    <div class="serif-num text-accent mt-8" style="font-size:30px;">{s.format_currency(s.total_income_this_month())}</div>
                                    <div class="text-sec mt-8" style="font-size:12px;">"Directly boosts your Net Worth & Bank Balance"</div>
                                </div>
                                {if items.is_empty() {
                                    view! {
                                        <BluppEmptyState
                                            icon="account_balance_wallet"
                                            title="No income entries yet"
                                            description="Log your salary, freelance payouts, or dividends."
                                            action_label="Add Income"
                                            on_action=Callback::new(move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                preselected_date: None,
                                                existing_tx: None,
                                                initial_type: Some(TransactionType::Income),
                                            }))
                                        />
                                    }.into_any()
                                } else {
                                    view! {
                                        <div class="col gap-8">
                                            {items.into_iter().map(|tx| render_tx_row(tx, &s, true)).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }

                    // =====================================================
                    // TAB 2: TRANSFERS & ASSETS
                    // =====================================================
                    _ => {
                        let items: Vec<TransactionItem> = s
                            .transactions
                            .iter()
                            .filter(|t| s.is_transfer_or_top_up(t) && matches_q(t))
                            .cloned()
                            .collect();
                        view! {
                            <div>
                                <div class="b-card mb-16" style="border-color:rgba(56,189,248,0.4);">
                                    <div class="row-between mb-6">
                                        <span class="text-transfer" style="font-size:11px;font-weight:800;letter-spacing:0.06em;">"TRANSFERS & ASSETS"</span>
                                        <span class="b-pill" style="background:rgba(56,189,248,0.16);color:var(--transfer);">"ASSETS"</span>
                                    </div>
                                    <div class="serif-num mt-6" style="font-size:28px;">{s.format_currency(s.total_transfers_this_month())}</div>
                                    <div class="text-muted mt-8" style="font-size:12px;">
                                        "Internal bank transfers & investment deposits. Never counted as consumer expenses."
                                    </div>
                                    <div class="b-card row-between mt-12" style="padding:10px 12px;background:var(--surface-light);">
                                        <span class="text-sec" style="font-size:12px;">"Total Investments & Savings Portfolio"</span>
                                        <span class="tabular text-transfer" style="font-weight:800;">{s.format_currency(s.total_investments_and_savings())}</span>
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
                                        <div class="col gap-8">
                                            {items.into_iter().map(|tx| render_tx_row(tx, &s, true)).collect_view()}
                                        </div>
                                    }.into_any()
                                }}
                            </div>
                        }.into_any()
                    }
                }
            }}
        </div>
    }
}
