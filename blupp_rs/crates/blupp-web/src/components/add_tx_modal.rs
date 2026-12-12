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
                "Please enter a merchant or description for this transaction.".into(),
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
                final_note = format!("{} · {}", final_note, tag);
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
            ctx.toast_success("Transaction logged!");
        }
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <form on:submit=on_submit>
                    <div class="row-between mb-12">
                        <div class="row gap-8">
                            <span style="font-size:20px;font-weight:800;">
                                {move || if is_editing {
                                    "Edit Transaction"
                                } else if is_past() {
                                    "Log Forgotten Entry"
                                } else {
                                    "New Transaction"
                                }}
                            </span>
                            {move || is_past().then(|| view! {
                                <span class="b-pill" style="background:rgba(240,162,75,0.18);color:var(--warning);">
                                    "Past / Forgotten"
                                </span>
                            })}
                        </div>
                        <button type="button" class="btn-icon" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=18 />
                        </button>
                    </div>

                    // Live Serif Amount Preview
                    <div style="text-align:center;margin:8px 0 16px;">
                        <div
                            class="serif-num"
                            style=move || if active_type.get() == TransactionType::Expense {
                                "font-size:36px;color:var(--expense);"
                            } else {
                                "font-size:36px;color:var(--accent-ink);"
                            }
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
                        <div class="b-field-error">
                            <MatIcon name="error" size=18 />
                            <div>
                                <div style="font-weight:800;">{format!("WHERE: {}", where_f)}</div>
                                <div>{why}</div>
                            </div>
                        </div>
                    })}

                    // Type Segment: Expense / Income
                    <div class="grid-2 mb-12">
                        <button
                            type="button"
                            class=move || if active_type.get() == TransactionType::Expense { "btn-danger" } else { "btn-secondary" }
                            on:click=move |_| {
                                active_type.set(TransactionType::Expense);
                                selected_cat.set("food".to_string());
                            }
                        >
                            <MatIcon name="arrow_downward" size=17 />
                            "Expense (-)"
                        </button>
                        <button
                            type="button"
                            class=move || if active_type.get() == TransactionType::Income { "btn-accent" } else { "btn-secondary" }
                            on:click=move |_| {
                                active_type.set(TransactionType::Income);
                                selected_cat.set("salary".to_string());
                            }
                        >
                            <MatIcon name="arrow_upward" size=17 />
                            "Income (+)"
                        </button>
                    </div>

                    // Date Presets + Native Date Picker
                    <div class="mb-12">
                        <label class="b-field-label">"Transaction Date"</label>
                        <div class="row gap-6 wrap mb-8">
                            <button
                                type="button"
                                class="btn-secondary btn-sm btn-pill"
                                on:click=move |_| selected_date_str.set(now_local().date().format("%Y-%m-%d").to_string())
                            >"Today"</button>
                            <button
                                type="button"
                                class="btn-secondary btn-sm btn-pill"
                                on:click=move |_| selected_date_str.set((now_local().date() - Duration::days(1)).format("%Y-%m-%d").to_string())
                            >"Yesterday"</button>
                            <button
                                type="button"
                                class="btn-secondary btn-sm btn-pill"
                                on:click=move |_| selected_date_str.set((now_local().date() - Duration::days(2)).format("%Y-%m-%d").to_string())
                            >"2 Days Ago"</button>
                        </div>
                        <input
                            type="date"
                            class="b-input"
                            prop:value=move || selected_date_str.get()
                            on:input=move |ev| selected_date_str.set(event_target_value(&ev))
                        />
                    </div>

                    // Description
                    <div class="mb-12">
                        <label class="b-field-label">"Description / Title"</label>
                        <input
                            type="text"
                            class="b-input"
                            placeholder="e.g. Nasi Lemak, Grab, Monthly Salary"
                            prop:value=move || title.get()
                            on:input=move |ev| { title.set(event_target_value(&ev)); error_msg.set(None); }
                        />
                    </div>

                    // Amount
                    <div class="mb-12">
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
                    <div class="mb-12">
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
                            <div class="mb-12">
                                <label class="b-field-label">"Account / Bank"</label>
                                <div class="bank-selector-row" style="padding:2px 0;">
                                    {banks.into_iter().map(|b| {
                                        let bid = b.id.clone();
                                        let bid_click = b.id.clone();
                                        let dot = format!("width:8px;height:8px;border-radius:50%;background:{};", argb_to_css_hex(b.color));
                                        let bal = CurrencyManager::format(b.balance, &s_cur);
                                        view! {
                                            <button
                                                type="button"
                                                class=move || if selected_bank.get() == bid { "bank-chip active" } else { "bank-chip" }
                                                on:click=move |_| selected_bank.set(bid_click.clone())
                                            >
                                                <span style=dot></span>
                                                <span>{b.name}</span>
                                                <span class="text-muted">{bal}</span>
                                            </button>
                                        }
                                    }).collect_view()}
                                </div>
                            </div>
                        })
                    }}

                    // Bank Reconciliation Switch
                    <div class="b-card row-between mb-12" style="padding:12px 14px;">
                        <div>
                            <div style="font-size:13px;font-weight:700;">
                                {move || if update_bank_balance.get() { "Update Bank Balance" } else { "Record Only (Keep Bank Balance)" }}
                            </div>
                            <div class="text-muted" style="font-size:11.5px;">
                                {move || if update_bank_balance.get() {
                                    "Adjusts your selected bank account automatically."
                                } else {
                                    "Logs history without changing bank balance."
                                }}
                            </div>
                        </div>
                        <button
                            type="button"
                            class=move || if update_bank_balance.get() { "b-switch on" } else { "b-switch" }
                            on:click=move |_| update_bank_balance.update(|v| *v = !*v)
                        >
                            <div class="b-switch-thumb"></div>
                        </button>
                    </div>

                    // More Options (Travel Currency & Note)
                    <button
                        type="button"
                        class="row-between w-full mb-12 text-sec"
                        style="padding:6px 2px;font-size:12.5px;font-weight:600;"
                        on:click=move |_| show_more.update(|v| *v = !*v)
                    >
                        <span>"More options (currency & note)"</span>
                        <MatIcon name=if show_more.get() { "expand_less" } else { "expand_more" } size=18 />
                    </button>

                    <Show when=move || show_more.get()>
                        <div class="col gap-12 mb-12">
                            <div>
                                <label class="b-field-label">"Travel Currency"</label>
                                <select
                                    class="b-select"
                                    prop:value=move || currency_code.get()
                                    on:change=move |ev| currency_code.set(event_target_value(&ev))
                                >
                                    {CurrencyManager::SUPPORTED_CURRENCIES.iter().map(|c| {
                                        view! {
                                            <option value=c.code>
                                                {format!("{} {} — {} ({})", c.flag, c.code, c.name, c.symbol)}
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
                                            <div class="mt-8" style="padding:8px 12px;border-radius:10px;background:rgba(240,162,75,0.14);color:var(--warning);font-size:12px;font-weight:600;">
                                                {format!(
                                                    "Auto-converted to {}: {} ≈ {}",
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
                                <label class="b-field-label">"Note (Optional)"</label>
                                <input
                                    type="text"
                                    class="b-input"
                                    placeholder="Receipt ref, memo, split details..."
                                    prop:value=move || note.get()
                                    on:input=move |ev| note.set(event_target_value(&ev))
                                />
                            </div>
                        </div>
                    </Show>

                    <button
                        type="submit"
                        class=move || if active_type.get() == TransactionType::Expense {
                            "btn-accent w-full btn-pill"
                        } else {
                            "btn-primary w-full btn-pill"
                        }
                    >
                        {move || if is_editing {
                            "Update Transaction"
                        } else if is_past() {
                            "Save Forgotten Entry"
                        } else {
                            "Save Transaction"
                        }}
                    </button>
                </form>
            </div>
        </div>
    }
}
