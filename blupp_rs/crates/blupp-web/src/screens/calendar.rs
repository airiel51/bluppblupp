use crate::components::ui::{BluppEmptyState, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay};
use blupp_core::*;
use chrono::{Datelike, NaiveDate};
use leptos::prelude::*;

/// Interactive Calendar and Planned Commitments Screen.
#[component]
pub fn CalendarScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let today = now_local().date();
    let focused_year = RwSignal::new(today.year());
    let focused_month = RwSignal::new(today.month());
    let selected_date = RwSignal::new(today);
    let show_add_plan = RwSignal::new(false);

    let p_title = RwSignal::new(String::new());
    let p_amount = RwSignal::new(String::new());
    let p_cat = RwSignal::new("transport".to_string());
    let p_cur = RwSignal::new(ctx.finance.with_untracked(|s| s.base_currency.clone()));
    let p_recurring = RwSignal::new(false);
    let p_note = RwSignal::new(String::new());

    let shift_month = move |delta: i32| {
        let total = focused_year.get() * 12 + (focused_month.get() as i32 - 1) + delta;
        focused_year.set(total.div_euclid(12));
        focused_month.set((total.rem_euclid(12) + 1) as u32);
    };

    const FULL_MONTHS: [&str; 12] = [
        "January", "February", "March", "April", "May", "June", "July", "August", "September",
        "October", "November", "December",
    ];
    const DOW: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

    view! {
        <div class="blupp-page-narrow">
            // Top Bar
            <div class="row-between gap-sm mb-md" style="flex-wrap:wrap;">
                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Back"
                        on:click=move |_| ctx.close_overlay()
                    >
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;">"Plan"</h1>
                </div>
                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| ctx.open_overlay(ActiveOverlay::Subscriptions)
                    >
                        <MatIcon name="event_repeat" size=16 color="var(--color-accent-text)" />
                        <span>"Subscriptions"</span>
                    </button>
                    <button
                        type="button"
                        class="btn-accent btn-sm"
                        on:click=move |_| {
                            p_title.set(String::new());
                            p_amount.set(String::new());
                            p_note.set(String::new());
                            p_recurring.set(false);
                            show_add_plan.set(true);
                        }
                    >
                        <MatIcon name="add_task" size=16 />
                        <span>"Plan expense"</span>
                    </button>
                </div>
            </div>

            // Next 7 Days Forecast Hero
            <div class="b-card-hero mb-md">
                <div class="row-between mb-xs">
                    <div class="row gap-xs">
                        <MatIcon name="trending_flat" size=18 color="var(--color-warning)" />
                        <span class="text-warning" style="font-size:var(--text-sm);font-weight:700;">"Next 7 days"</span>
                    </div>
                    <span class="b-pill b-pill--warning">"Upcoming"</span>
                </div>
                <div class="serif-num" style="font-size:32px;">
                    {move || ctx.finance.with(|s| s.format_currency(s.next_week_planned_spending()))}
                </div>
                <p class="text-sec mt-xs" style="font-size:var(--text-sm);">
                    "Planned commitments due in the next seven days."
                </p>
            </div>

            // Interactive Month Calendar
            <div class="b-card b-card-lg mb-lg">
                <div class="row-between mb-md">
                    <span style="font-size:var(--text-lg);font-weight:700;">
                        {move || format!("{} {}", FULL_MONTHS[(focused_month.get().saturating_sub(1) as usize).min(11)], focused_year.get())}
                    </span>
                    <div class="row gap-2xs">
                        <button type="button" class="btn-icon" aria-label="Previous month" on:click=move |_| shift_month(-1)>
                            <MatIcon name="chevron_left" size=20 />
                        </button>
                        <button type="button" class="btn-icon" aria-label="Next month" on:click=move |_| shift_month(1)>
                            <MatIcon name="chevron_right" size=20 />
                        </button>
                    </div>
                </div>

                <div class="cal-grid mb-xs" style="text-align:center;">
                    {DOW.into_iter().map(|d| view! {
                        <span class="text-muted" style="font-size:var(--text-xs);font-weight:600;">{d}</span>
                    }).collect_view()}
                </div>

                {move || {
                    let y = focused_year.get();
                    let m = focused_month.get();
                    let first = NaiveDate::from_ymd_opt(y, m, 1).unwrap_or(today);
                    let start_offset = first.weekday().num_days_from_monday() as usize;
                    let dim = days_in_month(y, m);
                    let planned_days: std::collections::HashSet<u32> = ctx.finance.with(|s| {
                        s.planned_expenses
                            .iter()
                            .filter(|p| p.date.year() == y && p.date.month() == m)
                            .map(|p| p.date.day())
                            .collect()
                    });

                    view! {
                        <div class="cal-grid">
                            {(0..start_offset).map(|_| view! { <div></div> }).collect_view()}
                            {(1..=dim).map(|day| {
                                let cell_date = NaiveDate::from_ymd_opt(y, m, day).unwrap_or(today);
                                let is_today = cell_date == today;
                                let has_plan = planned_days.contains(&day);
                                view! {
                                    <button
                                        type="button"
                                        class=move || {
                                            if selected_date.get() == cell_date {
                                                "cal-day-cell selected"
                                            } else if is_today {
                                                "cal-day-cell today"
                                            } else {
                                                "cal-day-cell"
                                            }
                                        }
                                        aria-pressed=move || selected_date.get() == cell_date
                                        on:click=move |_| selected_date.set(cell_date)
                                    >
                                        <span>{day}</span>
                                        {has_plan.then(|| view! { <span class="cal-dot" aria-hidden="true"></span> })}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }
                }}
            </div>

            // Selected Day Detail
            {move || {
                let sel = selected_date.get();
                ctx.finance.with(|s| {
                let is_past = sel < today;
                let actuals: Vec<TransactionItem> = s.get_transactions_for_date(sel).into_iter().cloned().collect();
                let plans: Vec<PlannedExpense> = s.get_planned_expenses_for_date(sel).into_iter().cloned().collect();
                let actual_spent = s.get_transactions_total_for_date(sel, TransactionType::Expense);
                let planned_tot = s.get_planned_total_for_date(sel);
                let sel_dt = sel.and_hms_opt(12, 0, 0).unwrap();

                view! {
                    <section class="mb-lg" aria-label="Selected day details">
                        <div class="row-between mb-sm" style="flex-wrap:wrap;gap:var(--space-xs);">
                            <div>
                                <h2 style="font-size:var(--text-lg);font-weight:700;">
                                    {sel.format("%a, %d %b %Y").to_string()}
                                </h2>
                                <div class="row gap-sm mt-xs" style="font-size:var(--text-xs);">
                                    {(actual_spent > 0.0).then(|| view! {
                                        <span class="text-expense" style="font-weight:600;">
                                            {format!("Spent: {}", s.format_currency(actual_spent))}
                                        </span>
                                    })}
                                    {(planned_tot > 0.0).then(|| view! {
                                        <span class="text-warning" style="font-weight:600;">
                                            {format!("Planned: {}", s.format_currency(planned_tot))}
                                        </span>
                                    })}
                                </div>
                            </div>
                            <div class="row gap-xs">
                                <button
                                    type="button"
                                    class="btn-secondary btn-sm"
                                    on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                        preselected_date: Some(sel_dt),
                                        existing_tx: None,
                                        initial_type: Some(TransactionType::Expense),
                                    })
                                >
                                    {if is_past { "Log past entry" } else { "+ Add entry" }}
                                </button>
                                <button
                                    type="button"
                                    class="btn-icon"
                                    aria-label="Plan expense for selected date"
                                    on:click=move |_| show_add_plan.set(true)
                                >
                                    <MatIcon name="add_task" size=20 color="var(--color-warning)" />
                                </button>
                            </div>
                        </div>

                        {if actuals.is_empty() && plans.is_empty() {
                            view! {
                                <BluppEmptyState
                                    icon="event_note"
                                    title=if is_past { "No records on this date" } else { "Nothing planned for this date" }
                                    description=if is_past { "Missed a receipt? Add it directly to this day." } else { "Add a planned bill or upcoming purchase commitment." }
                                    action_label=if is_past { "Log past transaction" } else { "Plan for this day" }
                                    on_action=Callback::new(move |_| {
                                        if is_past {
                                            ctx.open_modal(ActiveModal::AddTransaction {
                                                preselected_date: Some(sel_dt),
                                                existing_tx: None,
                                                initial_type: Some(TransactionType::Expense),
                                            });
                                        } else {
                                            show_add_plan.set(true);
                                        }
                                    })
                                />
                            }.into_any()
                        } else {
                            view! {
                                <div class="col gap-md">
                                    {(!actuals.is_empty()).then(|| view! {
                                        <div>
                                            <div class="section-label">
                                                {format!("Actual activity ({})", actuals.len())}
                                            </div>
                                            <div class="ios-group">
                                                {actuals.into_iter().map(|tx| {
                                                    let cat = s.get_category_by_id(&tx.category_id);
                                                    let amt = s.format_currency(tx.amount);
                                                    let tx_edit = tx.clone();
                                                    view! {
                                                        <button
                                                            type="button"
                                                            class="ios-row ios-row--interactive"
                                                            on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                                preselected_date: None,
                                                                existing_tx: Some(tx_edit.clone()),
                                                                initial_type: None,
                                                            })
                                                        >
                                                            <div class="ios-row-lead">
                                                                <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", argb_to_css_hex(cat.color))>
                                                                    <MatIcon name=cat.icon size=18 />
                                                                </div>
                                                                <div class="min-w-0">
                                                                    <div class="ios-row-title truncate">{tx.title}</div>
                                                                    <div class="ios-row-sub truncate">{cat.name}</div>
                                                                </div>
                                                            </div>
                                                            <span class="tabular text-expense" style="font-weight:700;font-size:var(--text-sm);">{amt}</span>
                                                        </button>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    })}

                                    {(!plans.is_empty()).then(|| view! {
                                        <div>
                                            <div class="section-label text-warning">
                                                {format!("Planned commitments ({})", plans.len())}
                                            </div>
                                            <div class="ios-group">
                                                {plans.into_iter().map(|plan| {
                                                    let cat = s.get_category_by_id(&plan.category_id);
                                                    let amt = s.format_currency(plan.amount);
                                                    let pid_pay = plan.id.clone();
                                                    let pid_del = plan.id.clone();
                                                    let default_bank = s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into());
                                                    view! {
                                                        <div class="ios-row" style="flex-wrap:wrap;">
                                                            <div class="ios-row-lead">
                                                                <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", argb_to_css_hex(cat.color))>
                                                                    <MatIcon name=cat.icon size=18 />
                                                                </div>
                                                                <div class="min-w-0">
                                                                    <div
                                                                        class="ios-row-title truncate"
                                                                        style=if plan.is_paid { "text-decoration:line-through;opacity:0.65;" } else { "" }
                                                                    >
                                                                        {plan.title}
                                                                    </div>
                                                                    <div class="ios-row-sub truncate">
                                                                        {plan.note.unwrap_or(cat.name)}
                                                                    </div>
                                                                </div>
                                                            </div>
                                                            <div class="row gap-xs" style="flex-shrink:0;">
                                                                <span class="tabular text-warning" style="font-weight:700;font-size:var(--text-sm);">{amt}</span>
                                                                {if plan.is_paid {
                                                                    view! {
                                                                        <span class="b-pill b-pill--positive">
                                                                            <MatIcon name="check" size=13 />
                                                                            <span>"Paid"</span>
                                                                        </span>
                                                                    }.into_any()
                                                                } else {
                                                                    view! {
                                                                        <button
                                                                            type="button"
                                                                            class="btn-secondary btn-sm"
                                                                            on:click=move |_| {
                                                                                let mut res = None;
                                                                                ctx.finance.update(|st| {
                                                                                    res = st.convert_planned_to_actual(&pid_pay, &default_bank);
                                                                                });
                                                                                if let Some((pl, tx, bank_upd)) = res {
                                                                                    ctx.sync_plan_upsert(pl);
                                                                                    ctx.sync_tx_upsert(tx);
                                                                                    if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                                                                    ctx.toast_success("Marked paid and logged expense.");
                                                                                }
                                                                            }
                                                                        >"Mark paid"</button>
                                                                    }.into_any()
                                                                }}
                                                                <button
                                                                    type="button"
                                                                    class="btn-icon"
                                                                    aria-label="Delete planned expense"
                                                                    on:click=move |_| {
                                                                        ctx.finance.update(|st| { st.delete_planned_expense(&pid_del); });
                                                                        ctx.sync_plan_delete(pid_del.clone());
                                                                        ctx.toast_info("Commitment deleted.");
                                                                    }
                                                                >
                                                                    <MatIcon name="delete_outline" size=18 color="var(--color-expense)" />
                                                                </button>
                                                            </div>
                                                        </div>
                                                    }
                                                }).collect_view()}
                                            </div>
                                        </div>
                                    })}
                                </div>
                            }.into_any()
                        }}
                    </section>
                }
                })
            }}

            // All Upcoming Unpaid Commitments
            <section aria-label="Upcoming commitments">
                <div class="b-section-header">
                    <h2 class="b-section-title">"Upcoming commitments"</h2>
                </div>
                {move || ctx.finance.with(|s| {
                    let unpaid: Vec<PlannedExpense> = s.planned_expenses.iter().filter(|p| !p.is_paid).cloned().collect();
                    let default_bank = s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into());
                    if unpaid.is_empty() {
                        view! {
                            <BluppEmptyState
                                icon="check_circle"
                                title="All commitments cleared"
                                description="Plan upcoming bills, car servicing, or trips ahead of time."
                                action_label="Plan expense"
                                on_action=Callback::new(move |_| show_add_plan.set(true))
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="ios-group">
                                {unpaid.into_iter().map(|plan| {
                                    let amt = s.format_currency(plan.amount);
                                    let pid_pay = plan.id.clone();
                                    let pid_del = plan.id.clone();
                                    let b_id = default_bank.clone();
                                    view! {
                                        <div class="ios-row" style="flex-wrap:wrap;">
                                            <div class="min-w-0 flex-1">
                                                <div class="ios-row-title truncate">{plan.title}</div>
                                                <div class="ios-row-sub">
                                                    {format!("{}/{}/{}", plan.date.day(), plan.date.month(), plan.date.year())}
                                                </div>
                                            </div>
                                            <div class="row gap-xs" style="flex-shrink:0;">
                                                <span class="tabular text-warning" style="font-weight:700;font-size:var(--text-sm);">{amt}</span>
                                                <button
                                                    type="button"
                                                    class="btn-secondary btn-sm"
                                                    on:click=move |_| {
                                                        let mut res = None;
                                                        ctx.finance.update(|st| {
                                                            res = st.convert_planned_to_actual(&pid_pay, &b_id);
                                                        });
                                                        if let Some((pl, tx, bank_upd)) = res {
                                                            ctx.sync_plan_upsert(pl);
                                                            ctx.sync_tx_upsert(tx);
                                                            if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                                            ctx.toast_success("Marked paid and logged expense.");
                                                        }
                                                    }
                                                >"Pay"</button>
                                                <button
                                                    type="button"
                                                    class="btn-icon"
                                                    aria-label="Delete commitment"
                                                    on:click=move |_| {
                                                        ctx.finance.update(|st| { st.delete_planned_expense(&pid_del); });
                                                        ctx.sync_plan_delete(pid_del.clone());
                                                        ctx.toast_info("Commitment deleted.");
                                                    }
                                                >
                                                    <MatIcon name="delete_outline" size=18 color="var(--color-expense)" />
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

            // Add Planned Expense Sheet
            <Show when=move || show_add_plan.get()>
                <div class="modal-overlay" on:click=move |_| show_add_plan.set(false)>
                    <div
                        class="modal-sheet"
                        role="dialog"
                        aria-modal="true"
                        aria-label="Plan future expense"
                        on:click=|ev| ev.stop_propagation()
                    >
                        <div class="sheet-grabber"></div>
                        <div class="row-between mb-md">
                            <h2 style="font-size:var(--text-xl);font-weight:700;">"Plan future expense"</h2>
                            <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| show_add_plan.set(false)>
                                <MatIcon name="close" size=20 />
                            </button>
                        </div>

                        <div class="b-segmented mb-md">
                            <button
                                type="button"
                                class=move || if !p_recurring.get() { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                on:click=move |_| p_recurring.set(false)
                            >"One-time bill"</button>
                            <button
                                type="button"
                                class=move || if p_recurring.get() { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                on:click=move |_| p_recurring.set(true)
                            >"Monthly recurring"</button>
                        </div>

                        <div class="col gap-sm mb-md">
                            <div>
                                <label class="b-field-label">"What are you planning for?"</label>
                                <input type="text" class="b-input" placeholder="e.g. Car insurance, flight, rent"
                                    prop:value=move || p_title.get() on:input=move |ev| p_title.set(event_target_value(&ev)) />
                            </div>
                            <div class="grid-2">
                                <div>
                                    <label class="b-field-label">"Currency"</label>
                                    <select class="b-select" prop:value=move || p_cur.get() on:change=move |ev| p_cur.set(event_target_value(&ev))>
                                        {CurrencyManager::SUPPORTED_CURRENCIES.iter().map(|c| view! {
                                            <option value=c.code>{format!("{} ({})", c.code, c.symbol)}</option>
                                        }).collect_view()}
                                    </select>
                                </div>
                                <div>
                                    <label class="b-field-label">"Estimated amount"</label>
                                    <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                        prop:value=move || p_amount.get() on:input=move |ev| p_amount.set(event_target_value(&ev)) />
                                </div>
                            </div>
                            <div>
                                <label class="b-field-label">"Category"</label>
                                <select class="b-select" prop:value=move || p_cat.get() on:change=move |ev| p_cat.set(event_target_value(&ev))>
                                    {ctx.finance.with(|s| s.categories.iter().filter(|c| c.tx_type == TransactionType::Expense).cloned().collect::<Vec<_>>())
                                        .into_iter().map(|c| view! { <option value=c.id>{c.name}</option> }).collect_view()}
                                </select>
                            </div>
                            <div>
                                <label class="b-field-label">"Notes (optional)"</label>
                                <input type="text" class="b-input" placeholder="Optional note"
                                    prop:value=move || p_note.get() on:input=move |ev| p_note.set(event_target_value(&ev)) />
                            </div>
                        </div>

                        <button type="button" class="btn-accent w-full" on:click=move |_| {
                            let title = p_title.get().trim().to_string();
                            let raw_amt: f64 = p_amount.get().parse().unwrap_or(0.0);
                            if title.is_empty() || raw_amt <= 0.0 {
                                ctx.toast_error("Enter a title and amount greater than 0.");
                                return;
                            }
                            let base = ctx.finance.with_untracked(|s| s.base_currency.clone());
                            let chosen = p_cur.get();
                            let converted = CurrencyManager::convert(raw_amt, &chosen, &base);
                            let mut note_str = p_note.get().trim().to_string();
                            if !chosen.eq_ignore_ascii_case(&base) {
                                let extra = format!("Planned in {}", CurrencyManager::format(raw_amt, &chosen));
                                note_str = if note_str.is_empty() { extra } else { format!("{}, {}", note_str, extra) };
                            }
                            let plan = PlannedExpense {
                                id: format!("plan_{}", now_epoch_millis()),
                                title,
                                amount: converted,
                                category_id: p_cat.get(),
                                date: selected_date.get().and_hms_opt(12, 0, 0).unwrap(),
                                is_recurring: p_recurring.get(),
                                is_paid: false,
                                note: if note_str.is_empty() { None } else { Some(note_str) },
                            };
                            ctx.finance.update(|s| s.add_planned_expense(plan.clone()));
                            ctx.sync_plan_upsert(plan);
                            ctx.toast_success("Planned expense saved.");
                            show_add_plan.set(false);
                        }>"Save planned expense"</button>
                    </div>
                </div>
            </Show>
        </div>
    }
}
