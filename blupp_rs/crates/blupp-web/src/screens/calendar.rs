use crate::components::ui::{BluppEmptyState, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay};
use blupp_core::*;
use chrono::{Datelike, NaiveDate};
use leptos::prelude::*;

/// Interactive Calendar & Planned Commitments Screen (`calendar_screen.dart`).
#[component]
pub fn CalendarScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let today = now_local().date();
    let focused_year = RwSignal::new(today.year());
    let focused_month = RwSignal::new(today.month());
    let selected_date = RwSignal::new(today);
    let show_add_plan = RwSignal::new(false);

    // Add Plan Form signals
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
            // AppBar
            <div class="row-between mb-16">
                <div class="row gap-10">
                    <button class="btn-icon" on:click=move |_| ctx.close_overlay()>
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <h1 style="margin:0;font-size:26px;font-weight:800;letter-spacing:-0.03em;">"Plan"</h1>
                </div>
                <div class="row gap-8">
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| ctx.open_overlay(ActiveOverlay::Subscriptions)
                    >
                        <MatIcon name="event_repeat" size=16 color="var(--accent-ink)" />
                        "Subscriptions"
                    </button>
                    <button
                        class="btn-accent btn-sm btn-pill"
                        on:click=move |_| {
                            p_title.set(String::new());
                            p_amount.set(String::new());
                            p_note.set(String::new());
                            p_recurring.set(false);
                            show_add_plan.set(true);
                        }
                    >
                        <MatIcon name="add_task" size=16 />"Plan Expense"
                    </button>
                </div>
            </div>

            // Next Week Forecast Hero Card
            <div class="b-card-hero mb-16" style="border-color:rgba(240,162,75,0.35);">
                <div class="row-between mb-8">
                    <div class="row gap-8">
                        <MatIcon name="trending_flat" size=18 color="var(--warning)" />
                        <span class="text-warning" style="font-size:11px;font-weight:800;letter-spacing:0.08em;">"NEXT WEEK"</span>
                    </div>
                    <span class="b-pill" style="background:rgba(240,162,75,0.18);color:var(--warning);">"7 days"</span>
                </div>
                <div class="serif-num" style="font-size:32px;">
                    {move || ctx.finance.with(|s| s.format_currency(s.next_week_planned_spending()))}
                </div>
                <div class="text-sec mt-6" style="font-size:12px;">
                    "Forecasted commitments for the coming week to keep your budget safe."
                </div>
            </div>

            // Interactive Month Calendar Card
            <div class="b-card b-card-lg mb-16">
                <div class="row-between mb-14">
                    <span style="font-size:17px;font-weight:700;">
                        {move || format!("{} {}", FULL_MONTHS[(focused_month.get().saturating_sub(1) as usize).min(11)], focused_year.get())}
                    </span>
                    <div class="row gap-6">
                        <button class="btn-icon" on:click=move |_| shift_month(-1)><MatIcon name="chevron_left" size=20 /></button>
                        <button class="btn-icon" on:click=move |_| shift_month(1)><MatIcon name="chevron_right" size=20 /></button>
                    </div>
                </div>

                <div class="cal-grid mb-8" style="text-align:center;">
                    {DOW.into_iter().map(|d| view! {
                        <span class="text-muted" style="font-size:11px;font-weight:600;">{d}</span>
                    }).collect_view()}
                </div>

                {move || {
                    let y = focused_year.get();
                    let m = focused_month.get();
                    let sel = selected_date.get();
                    let first = NaiveDate::from_ymd_opt(y, m, 1).unwrap_or(today);
                    let start_offset = first.weekday().num_days_from_monday() as usize;
                    let dim = days_in_month(y, m);
                    let s = ctx.finance.get();

                    view! {
                        <div class="cal-grid">
                            {(0..start_offset).map(|_| view! { <div></div> }).collect_view()}
                            {(1..=dim).map(|day| {
                                let cell_date = NaiveDate::from_ymd_opt(y, m, day).unwrap_or(today);
                                let is_sel = cell_date == sel;
                                let is_today = cell_date == today;
                                let has_plan = !s.get_planned_expenses_for_date(cell_date).is_empty();
                                let cls = if is_sel {
                                    "cal-day-cell selected"
                                } else if is_today {
                                    "cal-day-cell today"
                                } else {
                                    "cal-day-cell"
                                };
                                view! {
                                    <button class=cls on:click=move |_| selected_date.set(cell_date)>
                                        <span>{day}</span>
                                        {has_plan.then(|| view! { <span class="cal-dot"></span> })}
                                    </button>
                                }
                            }).collect_view()}
                        </div>
                    }
                }}
            </div>

            // Selected Day Detail Section
            {move || {
                let s = ctx.finance.get();
                let sel = selected_date.get();
                let is_past = sel < today;
                let actuals: Vec<TransactionItem> = s.get_transactions_for_date(sel).into_iter().cloned().collect();
                let plans: Vec<PlannedExpense> = s.get_planned_expenses_for_date(sel).into_iter().cloned().collect();
                let actual_spent = s.get_transactions_total_for_date(sel, TransactionType::Expense);
                let planned_tot = s.get_planned_total_for_date(sel);
                let sel_dt = sel.and_hms_opt(12, 0, 0).unwrap();

                view! {
                    <div class="mb-20">
                        <div class="row-between mb-12" style="flex-wrap:wrap;gap:8px;">
                            <div>
                                <div style="font-size:17px;font-weight:700;">
                                    {sel.format("%a, %d %b %Y").to_string()}
                                </div>
                                <div class="row gap-10" style="font-size:12px;">
                                    {(actual_spent > 0.0).then(|| view! {
                                        <span class="text-expense" style="font-weight:600;">
                                            {format!("Actual Spent: {}", s.format_currency(actual_spent))}
                                        </span>
                                    })}
                                    {(planned_tot > 0.0).then(|| view! {
                                        <span class="text-warning" style="font-weight:600;">
                                            {format!("Planned: {}", s.format_currency(planned_tot))}
                                        </span>
                                    })}
                                </div>
                            </div>
                            <div class="row gap-6">
                                <button
                                    class="btn-secondary btn-sm btn-pill"
                                    on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                        preselected_date: Some(sel_dt),
                                        existing_tx: None,
                                        initial_type: Some(TransactionType::Expense),
                                    })
                                >
                                    {if is_past { "Log Past Entry" } else { "+ Add Entry" }}
                                </button>
                                <button
                                    class="btn-icon"
                                    title="Plan Expense for this Day"
                                    on:click=move |_| show_add_plan.set(true)
                                >
                                    <MatIcon name="add_task" size=18 color="var(--warning)" />
                                </button>
                            </div>
                        </div>

                        {if actuals.is_empty() && plans.is_empty() {
                            view! {
                                <BluppEmptyState
                                    icon="event_note"
                                    title=if is_past { "No past records" } else { "No plans set for this day" }
                                    description=if is_past { "Forgot a receipt? Log it directly onto this date." } else { "Add a planned bill or future purchase commitment." }
                                    action_label=if is_past { "Log Forgotten Transaction" } else { "Plan for this Day" }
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
                                <div class="col gap-10">
                                    {(!actuals.is_empty()).then(|| view! {
                                        <div class="col gap-8">
                                            <div class="text-muted" style="font-size:11.5px;font-weight:700;">
                                                {format!("ACTUAL ACTIVITY ({})", actuals.len())}
                                            </div>
                                            {actuals.into_iter().map(|tx| {
                                                let cat = s.get_category_by_id(&tx.category_id);
                                                let amt = s.format_currency(tx.amount);
                                                let tx_edit = tx.clone();
                                                view! {
                                                    <div
                                                        class="b-card b-card-interactive row-between"
                                                        style="padding:12px 14px;"
                                                        on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                                                            preselected_date: None,
                                                            existing_tx: Some(tx_edit.clone()),
                                                            initial_type: None,
                                                        })
                                                    >
                                                        <div class="row gap-10">
                                                            <div class="b-icon-tile" style=format!("width:34px;height:34px;background:{};color:#fff;", argb_to_css_hex(cat.color))>
                                                                <MatIcon name=cat.icon size=18 />
                                                            </div>
                                                            <div>
                                                                <div style="font-weight:700;">{tx.title}</div>
                                                                <div class="text-muted" style="font-size:11.5px;">{cat.name}</div>
                                                            </div>
                                                        </div>
                                                        <span class="tabular text-expense" style="font-weight:700;">{amt}</span>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    })}

                                    {(!plans.is_empty()).then(|| view! {
                                        <div class="col gap-8">
                                            <div class="text-warning" style="font-size:11.5px;font-weight:700;">
                                                {format!("PLANNED COMMITMENTS ({})", plans.len())}
                                            </div>
                                            {plans.into_iter().map(|plan| {
                                                let cat = s.get_category_by_id(&plan.category_id);
                                                let amt = s.format_currency(plan.amount);
                                                let pid_pay = plan.id.clone();
                                                let pid_del = plan.id.clone();
                                                let default_bank = s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into());
                                                view! {
                                                    <div class="b-card row-between gap-10" style="padding:12px 14px;">
                                                        <div class="row gap-10" style="min-width:0;flex:1;">
                                                            <div class="b-icon-tile" style=format!("width:34px;height:34px;background:{};color:#fff;", argb_to_css_hex(cat.color))>
                                                                <MatIcon name=cat.icon size=18 />
                                                            </div>
                                                            <div style="min-width:0;">
                                                                <div style=if plan.is_paid { "font-weight:700;text-decoration:line-through;opacity:0.65;" } else { "font-weight:700;" }>
                                                                    {plan.title}
                                                                </div>
                                                                <div class="text-muted" style="font-size:11.5px;">
                                                                    {plan.note.unwrap_or(cat.name)}
                                                                </div>
                                                            </div>
                                                        </div>
                                                        <div class="col" style="align-items:flex-end;gap:6px;">
                                                            <span class="tabular text-warning" style="font-weight:800;">{amt}</span>
                                                            <div class="row gap-6">
                                                                {if plan.is_paid {
                                                                    view! { <span class="text-accent" style="font-size:11px;font-weight:700;">"Paid ✅"</span> }.into_any()
                                                                } else {
                                                                    view! {
                                                                        <button
                                                                            class="b-pill"
                                                                            style="background:var(--accent-tint);color:var(--accent-ink);"
                                                                            on:click=move |_| {
                                                                                let mut res = None;
                                                                                ctx.finance.update(|st| {
                                                                                    res = st.convert_planned_to_actual(&pid_pay, &default_bank);
                                                                                });
                                                                                if let Some((pl, tx, bank_upd)) = res {
                                                                                    ctx.sync_plan_upsert(pl);
                                                                                    ctx.sync_tx_upsert(tx);
                                                                                    if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                                                                    ctx.toast_success("Marked paid & logged expense!");
                                                                                }
                                                                            }
                                                                        >"Mark Paid"</button>
                                                                    }.into_any()
                                                                }}
                                                                <button class="text-expense" on:click=move |_| {
                                                                    ctx.finance.update(|st| { st.delete_planned_expense(&pid_del); });
                                                                    ctx.sync_plan_delete(pid_del.clone());
                                                                    ctx.toast_info("Commitment deleted.");
                                                                }>
                                                                    <MatIcon name="delete_outline" size=17 />
                                                                </button>
                                                            </div>
                                                        </div>
                                                    </div>
                                                }
                                            }).collect_view()}
                                        </div>
                                    })}
                                </div>
                            }.into_any()
                        }}
                    </div>
                }
            }}

            // Upcoming Commitments This Month
            <div>
                <div class="b-section-header">
                    <h2 class="b-section-title">"Upcoming Commitments This Month"</h2>
                </div>
                {move || {
                    let s = ctx.finance.get();
                    let unpaid: Vec<PlannedExpense> = s.planned_expenses.iter().filter(|p| !p.is_paid).cloned().collect();
                    let default_bank = s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into());
                    if unpaid.is_empty() {
                        view! {
                            <BluppEmptyState
                                icon="check_circle"
                                title="All commitments cleared"
                                description="Plan upcoming car services, bills, or trips ahead of time."
                                action_label="Plan Future Expense"
                                on_action=Callback::new(move |_| show_add_plan.set(true))
                            />
                        }.into_any()
                    } else {
                        view! {
                            <div class="col gap-8">
                                {unpaid.into_iter().map(|plan| {
                                    let amt = s.format_currency(plan.amount);
                                    let pid_pay = plan.id.clone();
                                    let pid_del = plan.id.clone();
                                    let b_id = default_bank.clone();
                                    view! {
                                        <div class="b-card row-between gap-10" style="padding:12px 14px;">
                                            <div>
                                                <div style="font-weight:700;">{plan.title}</div>
                                                <div class="text-muted" style="font-size:11.5px;">
                                                    {format!("{}/{}/{}", plan.date.day(), plan.date.month(), plan.date.year())}
                                                </div>
                                            </div>
                                            <div class="row gap-8">
                                                <span class="tabular text-warning" style="font-weight:800;">{amt}</span>
                                                <button
                                                    class="b-pill"
                                                    style="background:var(--accent-tint);color:var(--accent-ink);"
                                                    on:click=move |_| {
                                                        let mut res = None;
                                                        ctx.finance.update(|st| {
                                                            res = st.convert_planned_to_actual(&pid_pay, &b_id);
                                                        });
                                                        if let Some((pl, tx, bank_upd)) = res {
                                                            ctx.sync_plan_upsert(pl);
                                                            ctx.sync_tx_upsert(tx);
                                                            if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                                            ctx.toast_success("Marked paid & logged expense!");
                                                        }
                                                    }
                                                >"Pay"</button>
                                                <button class="text-expense" on:click=move |_| {
                                                    ctx.finance.update(|st| { st.delete_planned_expense(&pid_del); });
                                                    ctx.sync_plan_delete(pid_del.clone());
                                                    ctx.toast_info("Commitment deleted.");
                                                }>
                                                    <MatIcon name="delete_outline" size=17 />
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

            // Add Planned Expense Modal
            <Show when=move || show_add_plan.get()>
                <div class="modal-overlay" on:click=move |_| show_add_plan.set(false)>
                    <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                        <div class="sheet-grabber"></div>
                        <div class="row-between mb-14">
                            <div style="font-size:19px;font-weight:800;">"Plan Future Expense"</div>
                            <button class="btn-icon" on:click=move |_| show_add_plan.set(false)><MatIcon name="close" size=18 /></button>
                        </div>

                        <div class="grid-2 mb-12">
                            <button
                                class=move || if !p_recurring.get() { "btn-accent btn-sm" } else { "btn-secondary btn-sm" }
                                on:click=move |_| p_recurring.set(false)
                            >"One-Time Bill"</button>
                            <button
                                class=move || if p_recurring.get() { "btn-accent btn-sm" } else { "btn-secondary btn-sm" }
                                on:click=move |_| p_recurring.set(true)
                            >"Monthly Recurring"</button>
                        </div>

                        <div class="col gap-12 mb-16">
                            <div>
                                <label class="b-field-label">"What are you planning for?"</label>
                                <input type="text" class="b-input" placeholder="e.g. Car Insurance, Flight, Rent"
                                    prop:value=move || p_title.get() on:input=move |ev| p_title.set(event_target_value(&ev)) />
                            </div>
                            <div class="grid-2">
                                <div>
                                    <label class="b-field-label">"Currency"</label>
                                    <select class="b-select" prop:value=move || p_cur.get() on:change=move |ev| p_cur.set(event_target_value(&ev))>
                                        {CurrencyManager::SUPPORTED_CURRENCIES.iter().map(|c| view! {
                                            <option value=c.code>{format!("{} {} ({})", c.flag, c.code, c.symbol)}</option>
                                        }).collect_view()}
                                    </select>
                                </div>
                                <div>
                                    <label class="b-field-label">"Estimated Amount"</label>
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
                                <label class="b-field-label">"Notes / Priority"</label>
                                <input type="text" class="b-input" placeholder="Optional note"
                                    prop:value=move || p_note.get() on:input=move |ev| p_note.set(event_target_value(&ev)) />
                            </div>
                        </div>

                        <button class="btn-accent w-full btn-pill" on:click=move |_| {
                            let title = p_title.get().trim().to_string();
                            let raw_amt: f64 = p_amount.get().parse().unwrap_or(0.0);
                            if title.is_empty() || raw_amt <= 0.0 {
                                ctx.toast_error("Enter title and amount > 0.");
                                return;
                            }
                            let base = ctx.finance.with_untracked(|s| s.base_currency.clone());
                            let chosen = p_cur.get();
                            let converted = CurrencyManager::convert(raw_amt, &chosen, &base);
                            let mut note_str = p_note.get().trim().to_string();
                            if !chosen.eq_ignore_ascii_case(&base) {
                                let extra = format!("Planned in {}", CurrencyManager::format(raw_amt, &chosen));
                                note_str = if note_str.is_empty() { extra } else { format!("{} · {}", note_str, extra) };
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
                            ctx.toast_success("Planned expense saved!");
                            show_add_plan.set(false);
                        }>"Save Planned Expense"</button>
                    </div>
                </div>
            </Show>
        </div>
    }
}
