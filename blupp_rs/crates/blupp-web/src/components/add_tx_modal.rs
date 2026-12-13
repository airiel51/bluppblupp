use crate::components::ui::MatIcon;
use crate::state_ctx::use_app_ctx;
use blupp_core::*;
use chrono::{Duration, NaiveDate, NaiveDateTime};
use leptos::prelude::*;

#[component]
pub fn AddTransactionModal(
    preselected_date: Option<NaiveDateTime>,
    existing_tx: Option<TransactionItem>,
    initial_type: Option<TransactionType>,
) -> impl IntoView {
    let ctx = use_app_ctx();
    let is_editing = existing_tx.is_some();

    let init_type = existing_tx
        .as_ref()
        .map(|t| t.tx_type)
        .or(initial_type)
        .unwrap_or(TransactionType::Expense);
    let init_date = existing_tx
        .as_ref()
        .map(|t| t.date)
        .or(preselected_date)
        .unwrap_or_else(now_local);
    let init_cat = existing_tx
        .as_ref()
        .map(|t| t.category_id.clone())
        .unwrap_or_else(|| {
            if init_type == TransactionType::Income {
                "salary".to_string()
            } else {
                "food".to_string()
            }
        });
    let init_bank = existing_tx
        .as_ref()
        .map(|t| t.bank_account_id.clone())
        .or_else(|| {
            ctx.finance
                .with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()))
        })
        .unwrap_or_else(|| "mb_1".to_string());
    let base_currency = ctx.finance.with_untracked(|s| s.base_currency.clone());

    let active_type = RwSignal::new(init_type);
    let title = RwSignal::new(
        existing_tx
            .as_ref()
            .map(|t| t.title.clone())
            .unwrap_or_default(),
    );
    let amount_str = RwSignal::new(
        existing_tx
            .as_ref()
            .map(|t| format!("{:.2}", t.amount))
            .unwrap_or_default(),
    );
    let selected_cat = RwSignal::new(init_cat);
    let selected_bank = RwSignal::new(init_bank);
    let selected_date_str = RwSignal::new(init_date.format("%Y-%m-%d").to_string());
    let update_bank_balance = RwSignal::new(true);
    let show_more = RwSignal::new(existing_tx.as_ref().and_then(|t| t.note.as_ref()).is_some());
    let currency_code = RwSignal::new(base_currency.clone());
    let note = RwSignal::new(
        existing_tx
            .as_ref()
            .and_then(|t| t.note.clone())
            .unwrap_or_default(),
    );
    let error_msg = RwSignal::new(Option::<(String, String)>::None);

    let parsed_date = move || {
        NaiveDate::parse_from_str(&selected_date_str.get(), "%Y-%m-%d")
            .ok()
            .and_then(|d| d.and_hms_opt(12, 0, 0))
            .unwrap_or_else(now_local)
    };
    let is_past = move || parsed_date().date() < now_local().date();

    let existing_for_save = existing_tx.clone();
    let on_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let t_clean = title.get().trim().to_string();
        if t_clean.is_empty() {
            error_msg.set(Some((
                "Description".into(),
                "Enter a merchant or short description.".into(),
            )));
            return;
        }
        let raw_amt: f64 = amount_str.get().trim().parse().unwrap_or(0.0);
        if raw_amt <= 0.0 {
            error_msg.set(Some((
                "Amount".into(),
                "Amount must be greater than zero.".into(),
            )));
            return;
        }

        let base_cur = ctx.finance.with_untracked(|s| s.base_currency.clone());
        let chosen_cur = currency_code.get();
        let final_amount = CurrencyManager::convert(raw_amt, &chosen_cur, &base_cur);

        let mut final_note = note.get().trim().to_string();
        if !chosen_cur.eq_ignore_ascii_case(&base_cur) {
            let tag = format!(
                "Paid {} {}",
                CurrencyManager::format(raw_amt, &chosen_cur),
                chosen_cur
            );
            if final_note.is_empty() {
                final_note = tag;
            } else if !final_note.contains(&tag) {
                final_note = format!("{}, {}", final_note, tag);
            }
        }

        let cat_id = selected_cat.get();
        let is_transfer = matches!(
            cat_id.as_str(),
            "bank_transfer" | "investment_deposit" | "investment" | "savings"
        );
        let dt = parsed_date();
        let bank_id = selected_bank.get();
        let do_reconcile = update_bank_balance.get();

        if let Some(ref old_tx) = existing_for_save {
            let updated = TransactionItem {
                id: old_tx.id.clone(),
                title: t_clean,
                amount: final_amount,
                tx_type: active_type.get(),
                category_id: cat_id,
                date: dt,
                bank_account_id: bank_id,
                note: if final_note.is_empty() {
                    None
                } else {
                    Some(final_note)
                },
                is_transfer,
            };
            let mut updated_banks = Vec::new();
            ctx.finance.update(|s| {
                updated_banks = s.update_transaction(old_tx, updated.clone(), do_reconcile);
            });
            ctx.sync_tx_upsert(updated);
            for (bid, bal) in updated_banks {
                ctx.sync_bank_balance(bid, bal);
            }
            ctx.toast_success("Transaction updated.");
        } else {
            let new_tx = TransactionItem {
                id: format!("tx_{}", now_epoch_millis()),
                title: t_clean,
                amount: final_amount,
                tx_type: active_type.get(),
                category_id: cat_id,
                date: dt,
                bank_account_id: bank_id,
                note: if final_note.is_empty() {
                    None
                } else {
                    Some(final_note)
                },
                is_transfer,
            };
            let mut bank_upd = None;
            ctx.finance.update(|s| {
                bank_upd = s.add_transaction(new_tx.clone(), do_reconcile);
            });
            ctx.sync_tx_upsert(new_tx);
            if let Some((bid, bal)) = bank_upd {
                ctx.sync_bank_balance(bid, bal);
            }
            ctx.toast_success("Transaction saved.");
        }
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Transaction details"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <form on:submit=on_submit>
                    <div class="row-between mb-sm">
                        <div class="row gap-xs">
                            <h2 style="font-size:var(--text-xl);font-weight:700;">
                                {move || if is_editing {
                                    "Edit transaction"
                                } else if is_past() {
                                    "Log past entry"
                                } else {
                                    "New transaction"
                                }}
                            </h2>
                            {move || is_past().then(|| view! {
                                <span class="b-pill b-pill--warning">"Past date"</span>
                            })}
                        </div>
                        <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=20 />
                        </button>
                    </div>

                    // Live Serif Amount Preview
                    <div style="text-align:center;margin:var(--space-xs) 0 var(--space-md);">
                        <div
                            class=move || if active_type.get() == TransactionType::Expense {
                                "serif-num text-expense"
                            } else {
                                "serif-num text-positive"
                            }
                            style="font-size:34px;"
                        >
                            {move || {
                                let v: f64 = amount_str.get().trim().parse().unwrap_or(0.0);
                                let sign = if active_type.get() == TransactionType::Expense { "-" } else { "+" };
                                format!("{}{}", sign, CurrencyManager::format(v, &currency_code.get()))
                            }}
                        </div>
                    </div>

                    // Validation Error
                    {move || error_msg.get().map(|(where_f, why)| view! {
                        <div class="b-field-error" role="alert">
                            <MatIcon name="error" size=18 />
                            <div>
                                <div style="font-weight:700;">{where_f}</div>
                                <div>{why}</div>
                            </div>
                        </div>
                    })}

                    // Type Segmented Switch
                    <div class="b-segmented mb-md">
                        <button
                            type="button"
                            class=move || if active_type.get() == TransactionType::Expense { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                            on:click=move |_| {
                                active_type.set(TransactionType::Expense);
                                selected_cat.set("food".to_string());
                            }
                        >
                            "Expense"
                        </button>
                        <button
                            type="button"
                            class=move || if active_type.get() == TransactionType::Income { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                            on:click=move |_| {
                                active_type.set(TransactionType::Income);
                                selected_cat.set("salary".to_string());
                            }
                        >
                            "Income"
                        </button>
                    </div>

                    <div class="col gap-sm mb-md">
                        // Date Presets + Native Date Picker
                        <div>
                            <label class="b-field-label">"Date"</label>
                            <div class="wrap gap-xs mb-xs">
                                <button
                                    type="button"
                                    class="btn-secondary btn-sm"
                                    on:click=move |_| selected_date_str.set(now_local().date().format("%Y-%m-%d").to_string())
                                >"Today"</button>
                                <button
                                    type="button"
                                    class="btn-secondary btn-sm"
                                    on:click=move |_| selected_date_str.set((now_local().date() - Duration::days(1)).format("%Y-%m-%d").to_string())
                                >"Yesterday"</button>
                                <button
                                    type="button"
                                    class="btn-secondary btn-sm"
                                    on:click=move |_| selected_date_str.set((now_local().date() - Duration::days(2)).format("%Y-%m-%d").to_string())
                                >"2 days ago"</button>
                            </div>
                            <input
                                type="date"
                                class="b-input"
                                prop:value=move || selected_date_str.get()
                                on:input=move |ev| selected_date_str.set(event_target_value(&ev))
                            />
                        </div>

                        // Description
                        <div>
                            <label class="b-field-label">"Description"</label>
                            <input
                                type="text"
                                class="b-input"
                                placeholder="e.g. Nasi lemak, Grab, Salary"
                                prop:value=move || title.get()
                                on:input=move |ev| { title.set(event_target_value(&ev)); error_msg.set(None); }
                            />
                        </div>

                        // Amount
                        <div>
                            <label class="b-field-label">
                                {move || format!("Amount ({})", CurrencyManager::get_currency(&currency_code.get()).symbol)}
                            </label>
                            <input
                                type="number"
                                step="0.01"
                                min="0"
                                class="b-input"
                                placeholder="0.00"
                                prop:value=move || amount_str.get()
                                on:input=move |ev| { amount_str.set(event_target_value(&ev)); error_msg.set(None); }
                            />
                        </div>

                        // Category
                        <div>
                            <label class="b-field-label">"Category"</label>
                            <select
                                class="b-select"
                                prop:value=move || selected_cat.get()
                                on:change=move |ev| selected_cat.set(event_target_value(&ev))
                            >
                                {move || {
                                    let t = active_type.get();
                                    ctx.finance.with(|s| {
                                        s.categories
                                            .iter()
                                            .filter(|c| c.tx_type == t)
                                            .cloned()
                                            .collect::<Vec<_>>()
                                    })
                                    .into_iter()
                                    .map(|c| {
                                        let is_sel = selected_cat.get_untracked() == c.id;
                                        view! { <option value=c.id selected=is_sel>{c.name}</option> }
                                    })
                                    .collect_view()
                                }}
                            </select>
                        </div>

                        // Bank Account Picker
                        {move || {
                            let banks = ctx.finance.with(|s| s.bank_accounts.clone());
                            let s_cur = ctx.finance.with(|s| s.base_currency.clone());
                            (!banks.is_empty()).then(|| view! {
                                <div>
                                    <label class="b-field-label">"Account"</label>
                                    <div class="chip-row">
                                        {banks.into_iter().map(|b| {
                                            let bid = b.id.clone();
                                            let bid_click = b.id.clone();
                                            let dot = format!("width:8px;height:8px;border-radius:50%;background:{};flex-shrink:0;", argb_to_css_hex(b.color));
                                            let bal = CurrencyManager::format(b.balance, &s_cur);
                                            view! {
                                                <button
                                                    type="button"
                                                    class=move || if selected_bank.get() == bid { "filter-chip active" } else { "filter-chip" }
                                                    on:click=move |_| selected_bank.set(bid_click.clone())
                                                >
                                                    <span style=dot aria-hidden="true"></span>
                                                    <span>{b.name}</span>
                                                    <span class="text-muted tabular">{bal}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            })
                        }}

                        // Bank Reconciliation Switch
                        <div class="b-well row-between gap-sm">
                            <div>
                                <div style="font-size:var(--text-sm);font-weight:700;">
                                    {move || if update_bank_balance.get() { "Update bank balance" } else { "Record only" }}
                                </div>
                                <div class="text-muted" style="font-size:var(--text-xs);">
                                    {move || if update_bank_balance.get() {
                                        "Adjusts the selected bank account automatically."
                                    } else {
                                        "Saves the entry without changing bank balance."
                                    }}
                                </div>
                            </div>
                            <button
                                type="button"
                                role="switch"
                                aria-label="Toggle bank balance update"
                                aria-checked=move || update_bank_balance.get()
                                class=move || if update_bank_balance.get() { "b-switch on" } else { "b-switch" }
                                on:click=move |_| update_bank_balance.update(|v| *v = !*v)
                            >
                                <span class="b-switch-thumb"></span>
                            </button>
                        </div>

                        // More Options (Foreign Currency and Note)
                        <button
                            type="button"
                            class="row-between w-full text-sec"
                            style="padding:var(--space-xs) 0;font-size:var(--text-sm);font-weight:600;"
                            aria-expanded=move || show_more.get()
                            on:click=move |_| show_more.update(|v| *v = !*v)
                        >
                            <span>"More options (currency and note)"</span>
                            <MatIcon name=if show_more.get() { "expand_less" } else { "expand_more" } size=18 />
                        </button>

                        <Show when=move || show_more.get()>
                            <div class="col gap-sm">
                                <div>
                                    <label class="b-field-label">"Currency"</label>
                                    <select
                                        class="b-select"
                                        prop:value=move || currency_code.get()
                                        on:change=move |ev| currency_code.set(event_target_value(&ev))
                                    >
                                        {CurrencyManager::SUPPORTED_CURRENCIES.iter().map(|c| {
                                            view! {
                                                <option value=c.code>
                                                    {format!("{} ({}) {}", c.code, c.symbol, c.name)}
                                                </option>
                                            }
                                        }).collect_view()}
                                    </select>
                                    {move || {
                                        let chosen = currency_code.get();
                                        let base = ctx.finance.with(|s| s.base_currency.clone());
                                        let raw: f64 = amount_str.get().parse().unwrap_or(0.0);
                                        (!chosen.eq_ignore_ascii_case(&base) && raw > 0.0).then(|| {
                                            let conv = CurrencyManager::convert(raw, &chosen, &base);
                                            view! {
                                                <div class="b-well text-warning mt-xs" style="font-size:var(--text-xs);font-weight:600;">
                                                    {format!(
                                                        "Converted to {}: {} = {}",
                                                        base,
                                                        CurrencyManager::format(raw, &chosen),
                                                        CurrencyManager::format(conv, &base)
                                                    )}
                                                </div>
                                            }
                                        })
                                    }}
                                </div>
                                <div>
                                    <label class="b-field-label">"Note (optional)"</label>
                                    <input
                                        type="text"
                                        class="b-input"
                                        placeholder="Receipt reference or memo"
                                        prop:value=move || note.get()
                                        on:input=move |ev| note.set(event_target_value(&ev))
                                    />
                                </div>
                            </div>
                        </Show>
                    </div>

                    <button type="submit" class="btn-accent w-full">
                        {move || if is_editing {
                            "Update transaction"
                        } else if is_past() {
                            "Save past entry"
                        } else {
                            "Save transaction"
                        }}
                    </button>
                </form>
            </div>
        </div>
    }
}
