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

/// Monthly Subscriptions Screen (`subscriptions_screen.dart`).
#[component]
pub fn SubscriptionsScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let filter = RwSignal::new(0usize); // 0=All, 1=Due, 2=Paid, 3=Paused
    let editing = RwSignal::new(Option::<Option<RecurringExpense>>::None); // None=closed, Some(None)=new, Some(Some(b))=edit

    // Form fields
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
            <div class="row-between mb-16">
                <div class="row gap-10">
                    <button class="btn-icon" on:click=move |_| ctx.close_overlay()>
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <div>
                        <h1 style="margin:0;font-size:24px;font-weight:800;letter-spacing:-0.03em;">"Subscriptions"</h1>
                        <div class="text-muted" style="font-size:12px;">"Every monthly bill in one place"</div>
                    </div>
                </div>
                <button class="btn-primary btn-sm btn-pill" on:click=move |_| open_new()>
                    <MatIcon name="add" size=17 />"Add"
                </button>
            </div>

            {move || {
                let s = ctx.finance.get();
                let today = now_local().date();
                let monthly_total = s.monthly_recurring_total();
                let active_count = s.active_recurring_expenses().len();
                let paid_count = s.recurring_paid_count_this_month();
                let due_count = s.recurring_due_this_month().len();
                let next_due = s.next_recurring_due().cloned();
                let pct = if active_count == 0 {
                    0.0
                } else {
                    (paid_count as f64 / active_count as f64 * 100.0).clamp(0.0, 100.0)
                };
                let hero_fmt = s.format_currency(monthly_total);

                // Filter & sort bills
                let f = filter.get();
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
                        // Burnt Copper Monthly Hero Card
                        <div
                            style="background:var(--accent);color:#0B0B0D;border-radius:22px;padding:22px;margin-bottom:16px;"
                        >
                            <div class="row-between mb-14">
                                <div class="row gap-12">
                                    <div style="width:40px;height:40px;border-radius:50%;background:rgba(11,11,13,0.12);display:flex;align-items:center;justify-content:center;">
                                        <MatIcon name="event_repeat" size=20 color="#0B0B0D" />
                                    </div>
                                    <div>
                                        <div style="font-size:10.5px;font-weight:800;letter-spacing:0.08em;opacity:0.72;">"MONTHLY SUBSCRIPTIONS"</div>
                                        <AmountText formatted=Signal::derive(move || hero_fmt.clone()) size=30 color="#0B0B0D" />
                                    </div>
                                </div>
                                {(due_count > 0).then(|| view! {
                                    <span class="b-pill" style="background:#0B0B0D;color:var(--accent);">
                                        {format!("{} due", due_count)}
                                    </span>
                                })}
                            </div>
                            <div style="width:100%;height:6px;border-radius:999px;background:rgba(11,11,13,0.16);overflow:hidden;margin-bottom:10px;">
                                <div style=format!("height:100%;width:{:.1}%;background:#0B0B0D;", pct)></div>
                            </div>
                            <div class="row-between" style="font-size:12px;font-weight:700;">
                                <span>{format!("{} of {} paid this month", paid_count, active_count)}</span>
                                {next_due.map(|nd| {
                                    let dd = nd.due_date_for(today);
                                    let mon = MONTHS[(dd.month().saturating_sub(1) as usize).min(11)];
                                    view! {
                                        <span class="truncate" style="opacity:0.72;max-width:170px;">
                                            {format!("Next: {} · {} {}", nd.title, dd.day(), mon)}
                                        </span>
                                    }
                                })}
                            </div>
                        </div>

                        // 4 Filter Tabs
                        <div class="b-segmented mb-16">
                            {["All", "Due", "Paid", "Paused"].into_iter().enumerate().map(|(i, lbl)| view! {
                                <button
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
                                    description="Add rent, phone, streaming, or gym bills to track and auto-post them every month."
                                    action_label="Add your first bill"
                                    on_action=Callback::new(move |_| open_new())
                                />
                            }.into_any()
                        } else if list.is_empty() {
                            view! {
                                <div class="b-card text-muted" style="text-align:center;padding:24px;">
                                    "Nothing here right now."
                                </div>
                            }.into_any()
                        } else {
                            view! {
                                <div>
                                    <div class="b-section-header">
                                        <div>
                                            <h2 class="b-section-title">{if f == 0 { "This month" } else { "Filtered bills" }}</h2>
                                            <div class="b-section-subtitle">"Tap to edit, or check to mark paid."</div>
                                        </div>
                                    </div>
                                    <div class="col gap-10">
                                        {list.into_iter().map(|bill| {
                                            let cat = s.get_category_by_id(&bill.category_id);
                                            let paid = bill.is_paid_for(today);
                                            let overdue = !paid && bill.is_active && bill.due_date_for(today) < today;
                                            let bank_name = s.get_bank_by_id_exact(&bill.bank_account_id).map(|b| b.name.clone());
                                            let subtitle = format!(
                                                "Every {}{}{}{}",
                                                bill.day_of_month,
                                                ordinal_suffix(bill.day_of_month),
                                                bank_name.map(|n| format!(" · {}", n)).unwrap_or_default(),
                                                if bill.auto_post { " · Auto" } else { "" }
                                            );
                                            let amt_str = s.format_currency(bill.amount);
                                            let bill_edit = bill.clone();
                                            let bid_toggle = bill.id.clone();
                                            let hex = argb_to_css_hex(cat.color);

                                            view! {
                                                <div
                                                    class="b-card row-between gap-10"
                                                    style=if overdue {
                                                        "padding:13px 14px;border-color:rgba(224,102,82,0.5);"
                                                    } else {
                                                        "padding:13px 14px;"
                                                    }
                                                >
                                                    <div
                                                        class="row gap-10"
                                                        style="flex:1;min-width:0;cursor:pointer;"
                                                        on:click=move |_| open_edit(bill_edit.clone())
                                                    >
                                                        <div class="b-icon-tile" style=format!("width:42px;height:42px;background:{};color:#fff;", hex)>
                                                            <MatIcon name=cat.icon size=20 />
                                                        </div>
                                                        <div style="min-width:0;">
                                                            <div class="row gap-6 wrap">
                                                                <span style="font-size:14px;font-weight:700;">{bill.title}</span>
                                                                {if !bill.is_active {
                                                                    Some(view! { <span class="b-pill" style="background:var(--surface-light);color:var(--text-muted);">"Paused"</span> })
                                                                } else if paid {
                                                                    Some(view! { <span class="b-pill" style="background:var(--accent-tint);color:var(--accent-ink);">"Paid"</span> })
                                                                } else if overdue {
                                                                    Some(view! { <span class="b-pill" style="background:rgba(224,102,82,0.16);color:var(--expense);">"Overdue"</span> })
                                                                } else {
                                                                    None
                                                                }}
                                                            </div>
                                                            <div class="text-muted truncate" style="font-size:11.5px;margin-top:2px;">{subtitle}</div>
                                                        </div>
                                                    </div>

                                                    <div class="col" style="align-items:flex-end;gap:6px;">
                                                        <span class="tabular" style="font-size:14px;font-weight:800;">{amt_str}</span>
                                                        <button
                                                            title=if paid { "Mark unpaid" } else { "Mark paid this month" }
                                                            style=if paid {
                                                                "width:28px;height:28px;border-radius:50%;background:var(--accent);color:var(--ink);display:flex;align-items:center;justify-content:center;"
                                                            } else {
                                                                "width:28px;height:28px;border-radius:50%;border:1.5px solid var(--border);color:var(--text-muted);display:flex;align-items:center;justify-content:center;"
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
                                                                        ctx.toast_success("Subscription marked paid & logged!");
                                                                    }
                                                                }
                                                            }
                                                        >
                                                            <MatIcon name=if paid { "check" } else { "add" } size=16 />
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
                            <div class="b-card row gap-12 mt-16" style="padding:16px;">
                                <div
                                    class="b-icon-tile"
                                    style=if healthy {
                                        "width:40px;height:40px;background:var(--accent-tint);color:var(--accent-ink);"
                                    } else {
                                        "width:40px;height:40px;background:rgba(240,162,75,0.18);color:var(--warning);"
                                    }
                                >
                                    <MatIcon name=if healthy { "verified" } else { "warning_amber" } size=20 />
                                </div>
                                <div>
                                    <div style="font-weight:700;">
                                        {if healthy { "Subscriptions look healthy" } else { "Subscriptions are heavy" }}
                                    </div>
                                    <div class="text-sec" style="font-size:12px;margin-top:2px;">
                                        {format!(
                                            "They take {:.0}% of this month's income. {}",
                                            share,
                                            if healthy {
                                                "Under 15% keeps room for savings."
                                            } else {
                                                "Aim under 15% and pause what you do not use."
                                            }
                                        )}
                                    </div>
                                </div>
                            </div>
                        })}
                    </div>
                }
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
                        <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                            <div class="sheet-grabber"></div>
                            <div class="row-between mb-14">
                                <div>
                                    <div style="font-size:19px;font-weight:800;">
                                        {if is_edit { "Edit subscription" } else { "New subscription" }}
                                    </div>
                                    <div class="text-muted" style="font-size:12px;">"A bill that repeats every month"</div>
                                </div>
                                <button class="btn-icon" on:click=move |_| editing.set(None)>
                                    <MatIcon name="close" size=18 />
                                </button>
                            </div>

                            <div class="col gap-12 mb-16">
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
                                        <label class="b-field-label">"Due day of month"</label>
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
                                            {banks.into_iter().map(|b| view! { <option value=b.id>{format!("{} · {}", b.name, b.account_number)}</option> }).collect_view()}
                                        </select>
                                    </div>
                                })}
                                <div class="b-card row-between" style="padding:12px 14px;">
                                    <div>
                                        <div style="font-weight:700;font-size:13px;">"Auto-log when due"</div>
                                        <div class="text-muted" style="font-size:11.5px;">"Adds the expense automatically on the due date."</div>
                                    </div>
                                    <button type="button" class=move || if f_autopost.get() { "b-switch on" } else { "b-switch" }
                                        on:click=move |_| f_autopost.update(|v| *v = !*v)>
                                        <div class="b-switch-thumb"></div>
                                    </button>
                                </div>
                                {is_edit.then(|| view! {
                                    <div class="b-card row-between" style="padding:12px 14px;">
                                        <div>
                                            <div style="font-weight:700;font-size:13px;">"Active subscription"</div>
                                            <div class="text-muted" style="font-size:11.5px;">"Turn off to pause without deleting."</div>
                                        </div>
                                        <button type="button" class=move || if f_active.get() { "b-switch on" } else { "b-switch" }
                                            on:click=move |_| f_active.update(|v| *v = !*v)>
                                            <div class="b-switch-thumb"></div>
                                        </button>
                                    </div>
                                })}
                                <div>
                                    <label class="b-field-label">"Note (optional)"</label>
                                    <input type="text" class="b-input" placeholder="Plan details, cancellation info..."
                                        prop:value=move || f_note.get() on:input=move |ev| f_note.set(event_target_value(&ev)) />
                                </div>
                            </div>

                            <button class="btn-accent w-full btn-pill" on:click=move |_| {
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
                                    ctx.toast_success("Subscription added!");
                                }
                                editing.set(None);
                            }>
                                {if is_edit { "Save changes" } else { "Add subscription" }}
                            </button>

                            {existing_for_del.map(|b| {
                                let del_id = b.id.clone();
                                view! {
                                    <button
                                        class="btn-danger w-full btn-pill mt-10"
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
