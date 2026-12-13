use crate::components::ui::{AmountText, BluppEmptyState, MatIcon};
use crate::state_ctx::use_app_ctx;
use blupp_core::*;
use chrono::Datelike;
use leptos::prelude::*;

fn ordinal_suffix(day: u32) -> &'static str {
    match day % 100 {
        11 | 12 | 13 => "th",
        _ => match day % 10 {
            1 => "st",
            2 => "nd",
            3 => "rd",
            _ => "th",
        },
    }
}

/// Monthly Subscriptions Screen.
#[component]
pub fn SubscriptionsScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let filter = RwSignal::new(0usize); // 0=All, 1=Due, 2=Paid, 3=Paused
    let editing = RwSignal::new(Option::<Option<RecurringExpense>>::None);

    let f_title = RwSignal::new(String::new());
    let f_amount = RwSignal::new(String::new());
    let f_cat = RwSignal::new("entertainment".to_string());
    let f_bank = RwSignal::new(String::new());
    let f_day = RwSignal::new(now_local().day().clamp(1, 28));
    let f_autopost = RwSignal::new(true);
    let f_active = RwSignal::new(true);
    let f_note = RwSignal::new(String::new());

    let open_new = move || {
        let def_bank = ctx
            .finance
            .with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_default());
        f_title.set(String::new());
        f_amount.set(String::new());
        f_cat.set("entertainment".into());
        f_bank.set(def_bank);
        f_day.set(now_local().day().clamp(1, 28));
        f_autopost.set(true);
        f_active.set(true);
        f_note.set(String::new());
        editing.set(Some(None));
    };

    let open_edit = move |bill: RecurringExpense| {
        f_title.set(bill.title.clone());
        f_amount.set(format!("{:.2}", bill.amount));
        f_cat.set(bill.category_id.clone());
        f_bank.set(bill.bank_account_id.clone());
        f_day.set(bill.day_of_month);
        f_autopost.set(bill.auto_post);
        f_active.set(bill.is_active);
        f_note.set(bill.note.clone().unwrap_or_default());
        editing.set(Some(Some(bill)));
    };

    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];

    view! {
        <div class="blupp-page-narrow">
            // Header
            <div class="row-between gap-sm mb-md">
                <div class="row gap-xs min-w-0">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Back"
                        on:click=move |_| ctx.close_overlay()
                    >
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <div class="min-w-0">
                        <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;">"Subscriptions"</h1>
                        <p class="text-muted" style="font-size:var(--text-sm);">"Recurring monthly bills in one place"</p>
                    </div>
                </div>
                <button type="button" class="btn-accent btn-sm" on:click=move |_| open_new()>
                    <MatIcon name="add" size=17 />
                    <span>"Add"</span>
                </button>
            </div>

            {move || {
                let f = filter.get();
                ctx.finance.with(|s| {
                let today = now_local().date();
                let monthly_total = s.monthly_recurring_total();
                let active_count = s.active_recurring_expenses().len();
                let paid_count = s.recurring_paid_count_this_month();
                let due_count = s.recurring_due_this_month().len();
                let next_due = s.next_recurring_due().cloned();
                let ratio = if active_count == 0 {
                    0.0
                } else {
                    (paid_count as f64 / active_count as f64).clamp(0.0, 1.0)
                };
                let hero_fmt = s.format_currency(monthly_total);

                let mut list: Vec<RecurringExpense> = s
                    .recurring_expenses
                    .iter()
                    .filter(|b| match f {
                        1 => b.is_active && !b.is_paid_for(today) && b.due_date_for(today) <= today,
                        2 => b.is_active && b.is_paid_for(today),
                        3 => !b.is_active,
                        _ => true,
                    })
                    .cloned()
                    .collect();
                list.sort_by(|a, b| {
                    a.is_paid_for(today)
                        .cmp(&b.is_paid_for(today))
                        .then_with(|| a.day_of_month.cmp(&b.day_of_month))
                });

                let inc = s.total_income_this_month();
                let show_advice = inc > 0.0 && monthly_total > 0.0;
                let share = if inc > 0.0 {
                    (monthly_total / inc * 100.0).clamp(0.0, 999.0)
                } else {
                    0.0
                };
                let healthy = share <= 15.0;

                view! {
                    <div>
                        // Editorial Hero Card
                        <div class="b-card-hero mb-md">
                            <div class="row-between mb-sm">
                                <div class="row gap-sm">
                                    <div class="b-icon-badge b-icon-badge--accent" style="width:42px;height:42px;">
                                        <MatIcon name="event_repeat" size=20 />
                                    </div>
                                    <div>
                                        <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">
                                            "Monthly total"
                                        </div>
                                        <AmountText formatted=Signal::derive(move || hero_fmt.clone()) size=32 />
                                    </div>
                                </div>
                                {(due_count > 0).then(|| view! {
                                    <span class="b-pill b-pill--warning">
                                        {format!("{} due", due_count)}
                                    </span>
                                })}
                            </div>

                            <div class="b-progress-track mb-xs">
                                <div
                                    class="b-progress-fill"
                                    style=format!("transform:scaleX({:.4});", ratio)
                                ></div>
                            </div>

                            <div class="row-between text-sec" style="font-size:var(--text-xs);font-weight:600;">
                                <span>{format!("{} of {} paid this month", paid_count, active_count)}</span>
                                {next_due.map(|nd| {
                                    let dd = nd.due_date_for(today);
                                    let mon = MONTHS[(dd.month().saturating_sub(1) as usize).min(11)];
                                    view! {
                                        <span class="truncate text-muted" style="max-width:190px;">
                                            {format!("Next: {}, {} {}", nd.title, dd.day(), mon)}
                                        </span>
                                    }
                                })}
                            </div>
                        </div>

                        // 4 Filter Tabs
                        <div class="b-segmented mb-md" role="tablist" aria-label="Filter subscriptions">
                            {["All", "Due", "Paid", "Paused"].into_iter().enumerate().map(|(i, lbl)| view! {
                                <button
                                    type="button"
                                    role="tab"
                                    aria-selected=move || filter.get() == i
                                    class=move || if filter.get() == i { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                                    on:click=move |_| filter.set(i)
                                >
                                    {lbl}
                                </button>
                            }).collect_view()}
                        </div>

                        // Bills List
                        {if s.recurring_expenses.is_empty() {
                            view! {
                                <BluppEmptyState
                                    icon="event_repeat"
                                    title="No subscriptions yet"
                                    description="Add rent, phone, streaming, or gym bills to track and log them each month."
                                    action_label="Add your first bill"
                                    on_action=Callback::new(move |_| open_new())
                                />
                            }.into_any()
                        } else if list.is_empty() {
                            view! {
                                <div class="b-card text-muted" style="text-align:center;padding:var(--space-lg);">
                                    "No subscriptions match this filter."
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div>
                                    <div class="b-section-header">
                                        <div>
                                            <h2 class="b-section-title">{if f == 0 { "This month" } else { "Filtered bills" }}</h2>
                                            <div class="b-section-subtitle">"Select a row to edit, or check the button to mark paid."</div>
                                        </div>
                                    </div>
                                    <div class="ios-group">
                                        {list.into_iter().map(|bill| {
                                            let cat = s.get_category_by_id(&bill.category_id);
                                            let paid = bill.is_paid_for(today);
                                            let overdue = !paid && bill.is_active && bill.due_date_for(today) < today;
                                            let bank_name = s.get_bank_by_id_exact(&bill.bank_account_id).map(|b| b.name.clone());
                                            let subtitle = format!(
                                                "Every {}{}{}{}",
                                                bill.day_of_month,
                                                ordinal_suffix(bill.day_of_month),
                                                bank_name.map(|n| format!(", {}", n)).unwrap_or_default(),
                                                if bill.auto_post { ", Auto" } else { "" }
                                            );
                                            let amt_str = s.format_currency(bill.amount);
                                            let bill_edit = bill.clone();
                                            let bid_toggle = bill.id.clone();
                                            let hex = argb_to_css_hex(cat.color);

                                            view! {
                                                <div class="ios-row">
                                                    <button
                                                        type="button"
                                                        class="ios-row-lead"
                                                        style="text-align:left;"
                                                        on:click=move |_| open_edit(bill_edit.clone())
                                                    >
                                                        <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", hex)>
                                                            <MatIcon name=cat.icon size=18 />
                                                        </div>
                                                        <div class="min-w-0">
                                                            <div class="row gap-xs wrap">
                                                                <span class="ios-row-title truncate">{bill.title}</span>
                                                                {if !bill.is_active {
                                                                    Some(view! { <span class="b-pill b-pill--muted">"Paused"</span> })
                                                                } else if paid {
                                                                    Some(view! { <span class="b-pill b-pill--accent">"Paid"</span> })
                                                                } else if overdue {
                                                                    Some(view! { <span class="b-pill b-pill--expense">"Overdue"</span> })
                                                                } else {
                                                                    None
                                                                }}
                                                            </div>
                                                            <div class="ios-row-sub truncate">{subtitle}</div>
                                                        </div>
                                                    </button>

                                                    <div class="row gap-sm" style="flex-shrink:0;">
                                                        <span class="tabular" style="font-size:var(--text-sm);font-weight:700;">{amt_str}</span>
                                                        <button
                                                            type="button"
                                                            aria-label=if paid { "Mark unpaid" } else { "Mark paid this month" }
                                                            style=if paid {
                                                                "width:40px;height:40px;border-radius:50%;background:var(--color-accent);color:var(--color-accent-ink);display:inline-flex;align-items:center;justify-content:center;"
                                                            } else {
                                                                "width:40px;height:40px;border-radius:50%;border:1.5px solid var(--color-rule);color:var(--color-muted);display:inline-flex;align-items:center;justify-content:center;"
                                                            }
                                                            on:click=move |_| {
                                                                if paid {
                                                                    let mut res = None;
                                                                    ctx.finance.update(|st| { res = st.mark_recurring_unpaid(&bid_toggle); });
                                                                    if let Some((b, tx_id, bank_upd)) = res {
                                                                        ctx.sync_sub_upsert(b);
                                                                        ctx.sync_tx_delete(tx_id);
                                                                        if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                                                        ctx.toast_info("Payment reversed.");
                                                                    }
                                                                } else {
                                                                    let mut res = None;
                                                                    ctx.finance.update(|st| { res = st.mark_recurring_paid(&bid_toggle, None); });
                                                                    if let Some((b, tx, bank_upd)) = res {
                                                                        ctx.sync_sub_upsert(b);
                                                                        ctx.sync_tx_upsert(tx);
                                                                        if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                                                        ctx.toast_success("Subscription marked paid.");
                                                                    }
                                                                }
                                                            }
                                                        >
                                                            <MatIcon name=if paid { "check" } else { "add" } size=18 />
                                                        </button>
                                                    </div>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            }.into_any()
                        }}

                        // Health Advice Card
                        {show_advice.then(|| view! {
                            <div class="b-card row gap-sm mt-md">
                                <div class=if healthy { "b-icon-badge b-icon-badge--accent" } else { "b-icon-badge b-icon-badge--warning" }>
                                    <MatIcon name=if healthy { "verified" } else { "warning_amber" } size=20 />
                                </div>
                                <div>
                                    <div style="font-weight:700;font-size:var(--text-md);">
                                        {if healthy { "Subscriptions look manageable" } else { "Subscriptions take a large share" }}
                                    </div>
                                    <p class="text-sec mt-xs" style="font-size:var(--text-sm);">
                                        {format!(
                                            "They account for {:.0}% of this month's income. {}",
                                            share,
                                            if healthy {
                                                "Keeping fixed bills under 15% leaves room for savings."
                                            } else {
                                                "Aim under 15% and pause services you no longer use."
                                            }
                                        )}
                                    </p>
                                </div>
                            </div>
                        })}
                    </div>
                }
                })
            }}

            // Add / Edit Subscription Sheet
            {move || editing.get().map(|existing| {
                let is_edit = existing.is_some();
                let exp_cats: Vec<CategoryItem> = ctx.finance.with(|s| {
                    s.categories
                        .iter()
                        .filter(|c| c.tx_type == TransactionType::Expense && c.id != "bank_transfer" && c.id != "investment_deposit")
                        .cloned()
                        .collect()
                });
                let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                let existing_for_save = existing.clone();
                let existing_for_del = existing.clone();

                view! {
                    <div class="modal-overlay" on:click=move |_| editing.set(None)>
                        <div
                            class="modal-sheet"
                            role="dialog"
                            aria-modal="true"
                            aria-label="Subscription details"
                            on:click=|ev| ev.stop_propagation()
                        >
                            <div class="sheet-grabber"></div>
                            <div class="row-between mb-md">
                                <div>
                                    <h2 style="font-size:var(--text-xl);font-weight:700;">
                                        {if is_edit { "Edit subscription" } else { "New subscription" }}
                                    </h2>
                                    <div class="text-muted" style="font-size:var(--text-xs);">"A bill that repeats every month"</div>
                                </div>
                                <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| editing.set(None)>
                                    <MatIcon name="close" size=20 />
                                </button>
                            </div>

                            <div class="col gap-sm mb-md">
                                <div>
                                    <label class="b-field-label">"Bill name"</label>
                                    <input type="text" class="b-input" placeholder="e.g. Netflix, rent, phone plan"
                                        prop:value=move || f_title.get() on:input=move |ev| f_title.set(event_target_value(&ev)) />
                                </div>
                                <div class="grid-2">
                                    <div>
                                        <label class="b-field-label">"Amount per month"</label>
                                        <input type="number" step="0.01" class="b-input" placeholder="0.00"
                                            prop:value=move || f_amount.get() on:input=move |ev| f_amount.set(event_target_value(&ev)) />
                                    </div>
                                    <div>
                                        <label class="b-field-label">"Due day"</label>
                                        <select class="b-select" prop:value=move || f_day.get().to_string()
                                            on:change=move |ev| f_day.set(event_target_value(&ev).parse().unwrap_or(1))>
                                            {(1..=31u32).map(|d| view! { <option value=d.to_string()>{format!("Day {}", d)}</option> }).collect_view()}
                                        </select>
                                    </div>
                                </div>
                                <div>
                                    <label class="b-field-label">"Category"</label>
                                    <select class="b-select" prop:value=move || f_cat.get() on:change=move |ev| f_cat.set(event_target_value(&ev))>
                                        {exp_cats.into_iter().map(|c| view! { <option value=c.id>{c.name}</option> }).collect_view()}
                                    </select>
                                </div>
                                {(!banks.is_empty()).then(|| view! {
                                    <div>
                                        <label class="b-field-label">"Pay from"</label>
                                        <select class="b-select" prop:value=move || f_bank.get() on:change=move |ev| f_bank.set(event_target_value(&ev))>
                                            {banks.into_iter().map(|b| view! { <option value=b.id>{format!("{} ({})", b.name, b.account_number)}</option> }).collect_view()}
                                        </select>
                                    </div>
                                })}
                                <div class="b-well row-between gap-sm">
                                    <div>
                                        <div style="font-weight:700;font-size:var(--text-sm);">"Auto-log when due"</div>
                                        <div class="text-muted" style="font-size:var(--text-xs);">"Logs the expense automatically on the due date."</div>
                                    </div>
                                    <button
                                        type="button"
                                        role="switch"
                                        aria-label="Toggle auto-log"
                                        aria-checked=move || f_autopost.get()
                                        class=move || if f_autopost.get() { "b-switch on" } else { "b-switch" }
                                        on:click=move |_| f_autopost.update(|v| *v = !*v)
                                    >
                                        <span class="b-switch-thumb"></span>
                                    </button>
                                </div>
                                {is_edit.then(|| view! {
                                    <div class="b-well row-between gap-sm">
                                        <div>
                                            <div style="font-weight:700;font-size:var(--text-sm);">"Active subscription"</div>
                                            <div class="text-muted" style="font-size:var(--text-xs);">"Turn off to pause without deleting."</div>
                                        </div>
                                        <button
                                            type="button"
                                            role="switch"
                                            aria-label="Toggle active status"
                                            aria-checked=move || f_active.get()
                                            class=move || if f_active.get() { "b-switch on" } else { "b-switch" }
                                            on:click=move |_| f_active.update(|v| *v = !*v)
                                        >
                                            <span class="b-switch-thumb"></span>
                                        </button>
                                    </div>
                                })}
                                <div>
                                    <label class="b-field-label">"Note (optional)"</label>
                                    <input type="text" class="b-input" placeholder="Plan details or renewal notes"
                                        prop:value=move || f_note.get() on:input=move |ev| f_note.set(event_target_value(&ev)) />
                                </div>
                            </div>

                            <button type="button" class="btn-accent w-full" on:click=move |_| {
                                let title = f_title.get().trim().to_string();
                                let amt: f64 = f_amount.get().parse().unwrap_or(0.0);
                                if title.is_empty() || amt <= 0.0 {
                                    ctx.toast_error("Enter a bill name and positive monthly amount.");
                                    return;
                                }
                                let note_opt = { let n = f_note.get(); if n.trim().is_empty() { None } else { Some(n) } };
                                if let Some(ref prev) = existing_for_save {
                                    let updated = RecurringExpense {
                                        title,
                                        amount: amt,
                                        category_id: f_cat.get(),
                                        bank_account_id: f_bank.get(),
                                        day_of_month: f_day.get(),
                                        is_active: f_active.get(),
                                        auto_post: f_autopost.get(),
                                        note: note_opt,
                                        ..prev.clone()
                                    };
                                    ctx.finance.update(|s| { s.update_recurring_expense(updated.clone()); });
                                    ctx.sync_sub_upsert(updated);
                                    ctx.toast_success("Subscription updated.");
                                } else {
                                    let now = now_local();
                                    let bill = RecurringExpense {
                                        id: format!("sub_{}", now_epoch_millis()),
                                        title,
                                        amount: amt,
                                        category_id: f_cat.get(),
                                        bank_account_id: f_bank.get(),
                                        day_of_month: f_day.get(),
                                        start_date: now,
                                        is_active: true,
                                        auto_post: f_autopost.get(),
                                        last_paid_month: None,
                                        last_transaction_id: None,
                                        note: note_opt,
                                        created_at: now,
                                    };
                                    let mut auto_res = Vec::new();
                                    ctx.finance.update(|s| {
                                        s.add_recurring_expense(bill.clone());
                                        auto_res = s.run_subscription_automation();
                                    });
                                    ctx.sync_sub_upsert(bill);
                                    for (b, tx, bank_upd) in auto_res {
                                        ctx.sync_sub_upsert(b);
                                        ctx.sync_tx_upsert(tx);
                                        if let Some((bid, bal)) = bank_upd { ctx.sync_bank_balance(bid, bal); }
                                    }
                                    ctx.toast_success("Subscription added.");
                                }
                                editing.set(None);
                            }>
                                {if is_edit { "Save changes" } else { "Add subscription" }}
                            </button>

                            {existing_for_del.map(|b| {
                                let del_id = b.id.clone();
                                view! {
                                    <button
                                        type="button"
                                        class="btn-danger w-full mt-sm"
                                        on:click=move |_| {
                                            ctx.finance.update(|s| { s.delete_recurring_expense(&del_id); });
                                            ctx.sync_sub_delete(del_id.clone());
                                            ctx.toast_info("Subscription deleted.");
                                            editing.set(None);
                                        }
                                    >
                                        "Delete subscription"
                                    </button>
                                }
                            })}
                        </div>
                    </div>
                }
            })}
        </div>
    }
}
