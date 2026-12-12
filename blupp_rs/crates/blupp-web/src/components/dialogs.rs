use crate::components::ui::{BluppAvatar, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, AppTab, LegalDoc};
use blupp_core::*;
use blupp_services::*;
use leptos::prelude::*;
use std::collections::HashMap;

/// Quick-Add Bottom Sheet launched by the `+` FAB (`main.dart`).
#[component]
pub fn QuickAddSheet() -> impl IntoView {
    let ctx = use_app_ctx();

    let paste_sms = move |_| {
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            if let Some(txt) = web_bridge::read_clipboard_text().await {
                if let Some(parsed) = ctx.finance.with_untracked(|s| AiNlpService::parse(&txt, s)) {
                    if parsed.amount > 0.0 {
                        ctx.open_modal(ActiveModal::ShortcutConfirm {
                            parsed,
                            raw_text: txt,
                            source_label: "Pasted Bank Notification".into(),
                        });
                        return;
                    }
                }
            }
            ctx.toast_info("Copy a bank SMS or receipt first.");
        });
        #[cfg(not(target_arch = "wasm32"))]
        ctx.toast_info("Copy a bank SMS or receipt first.");
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-16">
                    <div>
                        <div style="font-size:20px;font-weight:800;">"Add"</div>
                        <div class="text-muted" style="font-size:12.5px;">"What would you like to do?"</div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <div class="col gap-10">
                    <div
                        class="b-card b-card-interactive row-between"
                        style="background:var(--accent-tint);border-color:var(--accent-border);padding:14px 16px;"
                        on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                            preselected_date: None,
                            existing_tx: None,
                            initial_type: None,
                        })
                    >
                        <div class="row gap-12">
                            <div class="b-icon-tile" style="width:40px;height:40px;background:var(--accent);color:var(--ink);">
                                <MatIcon name="add_card" size=20 />
                            </div>
                            <div>
                                <div style="font-weight:700;">"Add expense or income"</div>
                                <div class="text-sec" style="font-size:12px;">"Enter a transaction manually"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--accent-ink)" />
                    </div>

                    <div
                        class="b-card b-card-interactive row-between"
                        style="padding:14px 16px;"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiQuickLog)
                    >
                        <div class="row gap-12">
                            <div class="b-icon-tile" style="width:40px;height:40px;background:rgba(200,120,96,0.18);color:var(--accent-rose);">
                                <MatIcon name="bolt" size=20 />
                            </div>
                            <div>
                                <div style="font-weight:700;">"Quick-Log"</div>
                                <div class="text-muted" style="font-size:12px;">"Describe it and let AI fill the details"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--text-muted)" />
                    </div>

                    <div
                        class="b-card b-card-interactive row-between"
                        style="padding:14px 16px;"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiReceiptScanner)
                    >
                        <div class="row gap-12">
                            <div class="b-icon-tile" style="width:40px;height:40px;background:var(--surface-light);color:var(--text-secondary);">
                                <MatIcon name="document_scanner" size=20 />
                            </div>
                            <div>
                                <div style="font-weight:700;">"Scan a receipt"</div>
                                <div class="text-muted" style="font-size:12px;">"Read the amount, merchant and date"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--text-muted)" />
                    </div>

                    <div
                        class="b-card b-card-interactive row-between"
                        style="padding:14px 16px;"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Fomo); }
                    >
                        <div class="row gap-12">
                            <div class="b-icon-tile" style="width:40px;height:40px;background:rgba(200,120,96,0.18);color:var(--accent-rose);">
                                <MatIcon name="psychology_alt" size=20 />
                            </div>
                            <div>
                                <div style="font-weight:700;">"Check a purchase"</div>
                                <div class="text-muted" style="font-size:12px;">"See if it fits your budget before you buy"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--text-muted)" />
                    </div>

                    <div
                        class="b-card b-card-interactive row-between"
                        style="padding:14px 16px;"
                        on:click=paste_sms
                    >
                        <div class="row gap-12">
                            <div class="b-icon-tile" style="width:40px;height:40px;background:var(--surface-light);color:var(--text-secondary);">
                                <MatIcon name="content_paste" size=20 />
                            </div>
                            <div>
                                <div style="font-weight:700;">"Paste bank SMS"</div>
                                <div class="text-muted" style="font-size:12px;">"Turn a copied notification into an expense"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--text-muted)" />
                    </div>
                </div>
            </div>
        </div>
    }
}

/// Monthly Overall & Per-Category Budget Sheet (`category_budget_sheet.dart`).
#[component]
pub fn CategoryBudgetSheet() -> impl IntoView {
    let ctx = use_app_ctx();
    let (init_overall, init_map, exp_cats) = ctx.finance.with_untracked(|s| {
        let cats: Vec<CategoryItem> = s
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
        (s.monthly_spending_budget, s.category_budgets.clone(), cats)
    });

    let overall_str = RwSignal::new(if init_overall > 0.0 {
        format!("{:.0}", init_overall)
    } else {
        "3000".to_string()
    });
    let sync_overall = RwSignal::new(true);
    let cat_vals = RwSignal::new(init_map);

    let apply_ratios = move |ratios: &[(&str, f64)]| {
        let base: f64 = overall_str.get().parse().unwrap_or(3000.0);
        let base = if base > 0.0 { base } else { 3000.0 };
        let mut next = HashMap::new();
        for (k, r) in ratios {
            next.insert((*k).to_string(), (base * r).round());
        }
        cat_vals.set(next);
    };

    let save = move |_| {
        let overall: f64 = overall_str.get().parse().unwrap_or(0.0);
        let map = cat_vals.get();
        let sync = sync_overall.get();
        ctx.finance.update(|s| {
            if overall > 0.0 {
                s.set_monthly_budget(overall);
            }
            s.set_all_category_budgets(map, sync);
        });
        ctx.sync_budgets();
        ctx.toast_success("Category budgets saved!");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-16">
                    <div>
                        <div style="font-size:20px;font-weight:800;">"Monthly Category Budgets"</div>
                        <div class="text-muted" style="font-size:12px;">"Set monthly targets & category envelopes"</div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <div class="b-card mb-12" style="background:var(--surface-light);padding:14px;">
                    <div class="row-between mb-8">
                        <span class="text-muted" style="font-size:11px;font-weight:800;letter-spacing:0.06em;">"OVERALL MONTHLY TARGET"</span>
                        <span class="tabular" style="font-size:12px;font-weight:700;color:var(--accent-ink);">
                            {move || {
                                let alloc: f64 = cat_vals.get().values().sum();
                                ctx.finance.with(|s| format!("Allocated: {}", s.format_currency(alloc)))
                            }}
                        </span>
                    </div>
                    <input
                        type="number"
                        step="50"
                        class="b-input serif-num mb-10"
                        style="font-size:22px;"
                        prop:value=move || overall_str.get()
                        on:input=move |ev| overall_str.set(event_target_value(&ev))
                    />
                    <label class="row gap-8" style="font-size:12.5px;cursor:pointer;">
                        <input
                            type="checkbox"
                            prop:checked=move || sync_overall.get()
                            on:change=move |ev| sync_overall.set(event_target_checked(&ev))
                        />
                        <span>"Auto-sync overall budget = sum of category budgets"</span>
                    </label>
                </div>

                // Presets
                <div class="row gap-8 wrap mb-16">
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| apply_ratios(&[
                            ("groceries", 0.20), ("utilities", 0.15), ("transport", 0.15), ("food", 0.15),
                            ("shopping", 0.10), ("entertainment", 0.05), ("health", 0.10), ("other_exp", 0.10),
                        ])
                    >"50/30/20 Rule"</button>
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| apply_ratios(&[
                            ("food", 0.25), ("groceries", 0.20), ("utilities", 0.15), ("transport", 0.12),
                            ("shopping", 0.10), ("entertainment", 0.08), ("health", 0.05), ("other_exp", 0.05),
                        ])
                    >"Balanced"</button>
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| cat_vals.set(HashMap::new())
                    >"Clear"</button>
                </div>

                // Category Rows
                <div class="col gap-10 mb-16">
                    {exp_cats.into_iter().map(|cat| {
                        let cid = cat.id.clone();
                        let cid_in = cat.id.clone();
                        let cid_sl_val = cat.id.clone();
                        let cid_sl = cat.id.clone();
                        let cid_over = cat.id.clone();
                        let color_hex = argb_to_css_hex(cat.color);
                        let spent = ctx.finance.with_untracked(|s| s.get_category_spent_this_month(&cat.id));
                        let spent_str = ctx.finance.with_untracked(|s| s.format_currency(spent));

                        view! {
                            <div
                                class="b-card"
                                style=move || {
                                    let lim = cat_vals.get().get(&cid_over).copied().unwrap_or(0.0);
                                    if lim > 0.0 && spent > lim {
                                        "padding:12px 14px;border-color:var(--expense);"
                                    } else {
                                        "padding:12px 14px;"
                                    }
                                }
                            >
                                <div class="row-between gap-10 mb-8">
                                    <div class="row gap-10">
                                        <div class="b-icon-tile" style=format!("width:34px;height:34px;background:{};color:#fff;", color_hex)>
                                            <MatIcon name=cat.icon size=18 />
                                        </div>
                                        <div>
                                            <div style="font-size:13.5px;font-weight:700;">{cat.name}</div>
                                            <div class="text-muted" style="font-size:11.5px;">{format!("Spent: {}", spent_str)}</div>
                                        </div>
                                    </div>
                                    <input
                                        type="number"
                                        step="50"
                                        min="0"
                                        class="b-input tabular"
                                        style="width:105px;padding:8px 10px;text-align:right;font-weight:700;"
                                        prop:value=move || {
                                            let v = cat_vals.get().get(&cid).copied().unwrap_or(0.0);
                                            if v > 0.0 { format!("{:.0}", v) } else { String::new() }
                                        }
                                        on:input=move |ev| {
                                            let v: f64 = event_target_value(&ev).parse().unwrap_or(0.0);
                                            cat_vals.update(|m| {
                                                if v <= 0.0 { m.remove(&cid_in); } else { m.insert(cid_in.clone(), v); }
                                            });
                                        }
                                    />
                                </div>
                                <input
                                    type="range"
                                    min="0"
                                    max="3000"
                                    step="50"
                                    style="width:100%;accent-color:var(--accent);"
                                    prop:value=move || format!("{:.0}", cat_vals.get().get(&cid_sl_val).copied().unwrap_or(0.0).min(3000.0))
                                    on:input=move |ev| {
                                        let v: f64 = event_target_value(&ev).parse().unwrap_or(0.0);
                                        cat_vals.update(|m| {
                                            if v <= 0.0 { m.remove(&cid_sl); } else { m.insert(cid_sl.clone(), v); }
                                        });
                                    }
                                />
                            </div>
                        }
                    }).collect_view()}
                </div>

                <button class="btn-accent w-full btn-pill" on:click=save>
                    "Save Category Budgets"
                </button>
            </div>
        </div>
    }
}

/// Gemini API Key Configuration & Live Ping Dialog (`gemini_api_key_dialog.dart`).
#[component]
pub fn GeminiApiKeyDialog() -> impl IntoView {
    let ctx = use_app_ctx();
    let api_key = RwSignal::new(GeminiClient::api_key());
    let model = RwSignal::new(GeminiClient::selected_model());
    let show_key = RwSignal::new(false);
    let testing = RwSignal::new(false);
    let feedback = RwSignal::new(Option::<(bool, String)>::None);

    let on_verify = move |_| {
        let k = api_key.get().trim().to_string();
        let m = model.get();
        testing.set(true);
        feedback.set(None);
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let (ok, msg) = GeminiClient::test_api_key(&k, &m).await;
            if ok {
                GeminiClient::set_api_key(&k);
                GeminiClient::set_model(&m);
                ctx.gemini_version.update(|v| *v += 1);
            }
            feedback.set(Some((ok, msg)));
            testing.set(false);
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            GeminiClient::set_api_key(&k);
            GeminiClient::set_model(&m);
            feedback.set(Some((true, "Saved key locally.".into())));
            testing.set(false);
        }
    };

    view! {
        <div class="modal-overlay centered" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" style="max-width:480px;" on:click=|ev| ev.stop_propagation()>
                <div class="row-between mb-16">
                    <div class="row gap-10">
                        <div class="b-icon-tile" style="width:38px;height:38px;background:rgba(16,185,129,0.16);color:var(--emerald);">
                            <MatIcon name="auto_awesome" size=20 />
                        </div>
                        <div>
                            <div style="font-size:18px;font-weight:800;">"Google Gemini AI Engine"</div>
                            <div style="font-size:12px;color:var(--emerald);font-weight:600;">
                                {move || {
                                    let _v = ctx.gemini_version.get();
                                    if GeminiClient::has_api_key() { "Real Gemini AI Connected" } else { "Offline Heuristic Mode" }
                                }}
                            </div>
                        </div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <label class="b-field-label">"Select Model"</label>
                <div class="grid-2 mb-12">
                    <button
                        class=move || if model.get() == "gemini-2.5-flash" { "btn-accent btn-sm" } else { "btn-secondary btn-sm" }
                        on:click=move |_| {
                            model.set("gemini-2.5-flash".into());
                            GeminiClient::set_model("gemini-2.5-flash");
                            ctx.gemini_version.update(|v| *v += 1);
                        }
                    >"Gemini 2.5 Flash"</button>
                    <button
                        class=move || if model.get() == "gemini-2.5-flash-lite" { "btn-accent btn-sm" } else { "btn-secondary btn-sm" }
                        on:click=move |_| {
                            model.set("gemini-2.5-flash-lite".into());
                            GeminiClient::set_model("gemini-2.5-flash-lite");
                            ctx.gemini_version.update(|v| *v += 1);
                        }
                    >"Gemini Flash-Lite"</button>
                </div>

                <label class="b-field-label">"Gemini API Key"</label>
                <div class="row gap-8 mb-12">
                    <input
                        type=move || if show_key.get() { "text" } else { "password" }
                        class="b-input mono"
                        placeholder="AIzaSy..."
                        prop:value=move || api_key.get()
                        on:input=move |ev| api_key.set(event_target_value(&ev))
                    />
                    <button class="btn-icon" on:click=move |_| show_key.update(|v| *v = !*v)>
                        <MatIcon name=if show_key.get() { "visibility_off" } else { "visibility" } size=18 />
                    </button>
                </div>

                <div class="b-card mb-12" style="padding:10px 12px;font-size:12px;background:var(--surface-light);">
                    "Get a free API key at: "
                    <a href=AiConfig::GET_API_KEY_URL target="_blank" style="color:var(--accent-ink);font-weight:700;">
                        {AiConfig::GET_API_KEY_URL}
                    </a>
                </div>

                {move || feedback.get().map(|(ok, msg)| view! {
                    <div
                        class="b-card mb-12"
                        style=if ok {
                            "padding:10px 12px;border-color:var(--emerald);color:var(--emerald);font-size:12.5px;font-weight:600;"
                        } else {
                            "padding:10px 12px;border-color:var(--expense);color:var(--expense);font-size:12.5px;font-weight:600;"
                        }
                    >
                        {msg}
                    </div>
                })}

                <div class="row gap-8" style="justify-content:flex-end;">
                    <button
                        class="btn-danger btn-sm"
                        on:click=move |_| {
                            GeminiClient::set_api_key("");
                            api_key.set(String::new());
                            ctx.gemini_version.update(|v| *v += 1);
                            ctx.toast_info("Disconnected custom Gemini key.");
                        }
                    >"Disconnect"</button>
                    <button class="btn-secondary btn-sm" on:click=move |_| ctx.close_modal()>"Done"</button>
                    <button class="btn-accent btn-sm" on:click=on_verify>
                        {move || if testing.get() { "Testing..." } else { "Verify & Connect" }}
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Global Command-Palette Search Dialog (`blupp_search_dialog.dart`, Ctrl+K / Cmd+K).
#[component]
pub fn BluppSearchDialog() -> impl IntoView {
    let ctx = use_app_ctx();
    let query = RwSignal::new(String::new());

    view! {
        <div class="modal-overlay centered" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" style="max-width:560px;max-height:78vh;" on:click=|ev| ev.stop_propagation()>
                <div class="row gap-10 mb-14">
                    <MatIcon name="search" size=20 color="var(--accent-ink)" />
                    <input
                        type="text"
                        class="b-input"
                        placeholder="Search transactions, accounts, budgets, or navigation..."
                        autofocus=true
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                    />
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                {move || {
                    let q = query.get().trim().to_lowercase();
                    let s = ctx.finance.get();

                    let nav_items: Vec<(&str, &str, AppTab, Option<ActiveOverlay>)> = vec![
                        ("Home Overview", "grid_view", AppTab::Home, None),
                        ("Activity & Transactions", "swap_vert", AppTab::Tracking, None),
                        ("Analytics & Insights", "pie_chart", AppTab::Analytics, None),
                        ("Profile & Settings", "person", AppTab::Profile, None),
                        ("Plan & Calendar", "calendar_month", AppTab::Home, Some(ActiveOverlay::Calendar)),
                        ("Monthly Subscriptions", "event_repeat", AppTab::Home, Some(ActiveOverlay::Subscriptions)),
                        ("Spending Check (Kamalia AI)", "psychology_alt", AppTab::Home, Some(ActiveOverlay::Fomo)),
                        ("Wallet & Accounts", "account_balance_wallet", AppTab::Home, Some(ActiveOverlay::Wallet)),
                    ]
                    .into_iter()
                    .filter(|(lbl, _, _, _)| q.is_empty() || lbl.to_lowercase().contains(&q))
                    .collect();

                    let tx_matches: Vec<TransactionItem> = if q.is_empty() {
                        vec![]
                    } else {
                        s.transactions
                            .iter()
                            .filter(|t| {
                                t.title.to_lowercase().contains(&q)
                                    || t.note.as_deref().unwrap_or("").to_lowercase().contains(&q)
                                    || s.get_category_by_id(&t.category_id).name.to_lowercase().contains(&q)
                                    || format!("{:.2}", t.amount).contains(&q)
                            })
                            .take(6)
                            .cloned()
                            .collect()
                    };

                    let bank_matches: Vec<BankAccount> = if q.is_empty() {
                        vec![]
                    } else {
                        s.bank_accounts
                            .iter()
                            .filter(|b| {
                                b.name.to_lowercase().contains(&q)
                                    || b.account_number.to_lowercase().contains(&q)
                            })
                            .cloned()
                            .collect()
                    };

                    view! {
                        <div class="col gap-12">
                            {(!nav_items.is_empty()).then(|| view! {
                                <div>
                                    <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"NAVIGATION"</div>
                                    <div class="col gap-6">
                                        {nav_items.into_iter().map(|(label, icon, tab, ov)| view! {
                                            <div
                                                class="b-card b-card-interactive row-between"
                                                style="padding:10px 14px;"
                                                on:click=move |_| {
                                                    ctx.close_modal();
                                                    if let Some(o) = ov.clone() {
                                                        ctx.open_overlay(o);
                                                    } else {
                                                        ctx.open_tab(tab);
                                                    }
                                                }
                                            >
                                                <div class="row gap-10">
                                                    <MatIcon name=icon size=18 color="var(--accent-ink)" />
                                                    <span style="font-weight:600;">{label}</span>
                                                </div>
                                                <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                                            </div>
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}

                            {(!tx_matches.is_empty()).then(|| view! {
                                <div>
                                    <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"TRANSACTIONS"</div>
                                    <div class="col gap-6">
                                        {tx_matches.into_iter().map(|tx| {
                                            let amt = s.format_currency(tx.amount);
                                            view! {
                                                <div
                                                    class="b-card b-card-interactive row-between"
                                                    style="padding:10px 14px;"
                                                    on:click=move |_| {
                                                        ctx.close_modal();
                                                        ctx.open_tab(AppTab::Tracking);
                                                    }
                                                >
                                                    <span style="font-weight:600;">{tx.title}</span>
                                                    <span class="tabular" style="font-weight:700;">{amt}</span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}

                            {(!bank_matches.is_empty()).then(|| view! {
                                <div>
                                    <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"BANK ACCOUNTS"</div>
                                    <div class="col gap-6">
                                        {bank_matches.into_iter().map(|b| {
                                            let bal = s.format_currency(b.balance);
                                            let bid = b.id.clone();
                                            view! {
                                                <div
                                                    class="b-card b-card-interactive row-between"
                                                    style="padding:10px 14px;"
                                                    on:click=move |_| {
                                                        ctx.finance.update(|st| st.selected_bank_id = Some(bid.clone()));
                                                        ctx.close_modal();
                                                        ctx.open_overlay(ActiveOverlay::Wallet);
                                                    }
                                                >
                                                    <span style="font-weight:600;">{b.name}</span>
                                                    <span class="tabular" style="font-weight:700;color:var(--accent-ink);">{bal}</span>
                                                </div>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}
                        </div>
                    }
                }}
            </div>
        </div>
    }
}

/// Mobile Navigation Menu Bottom Sheet (`blupp_mobile_menu.dart`).
#[component]
pub fn BluppMobileMenu() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="b-card row gap-12 mb-12" style="padding:14px;">
                    <BluppAvatar size=48 />
                    <div style="flex:1;min-width:0;">
                        <div class="truncate" style="font-size:15px;font-weight:700;">
                            {move || ctx.finance.with(|s| if s.user_name.is_empty() { "Blupp Member".into() } else { s.user_name.clone() })}
                        </div>
                        <div class="truncate text-muted" style="font-size:12px;">
                            {move || ctx.finance.with(|s| s.user_email.clone())}
                        </div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <button
                    class="b-card b-card-interactive row gap-10 w-full mb-12 text-muted"
                    style="padding:12px 14px;"
                    on:click=move |_| ctx.open_modal(ActiveModal::Search)
                >
                    <MatIcon name="search" size=18 />
                    <span>"Search transactions, wallets, budgets... (Ctrl+K)"</span>
                </button>

                <div class="col gap-8 mb-14">
                    <div class="b-card b-card-interactive row-between" style="padding:12px 14px;"
                        on:click=move |_| { ctx.close_modal(); ctx.open_tab(AppTab::Home); }>
                        <div class="row gap-10"><MatIcon name="grid_view" size=20 color="var(--accent-ink)" /><b>"Home"</b></div>
                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                    </div>
                    <div class="b-card b-card-interactive row-between" style="padding:12px 14px;"
                        on:click=move |_| { ctx.close_modal(); ctx.open_tab(AppTab::Profile); }>
                        <div class="row gap-10"><MatIcon name="person" size=20 color="var(--accent-ink)" /><b>"Profile & Settings"</b></div>
                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                    </div>
                    <div class="b-card b-card-interactive row-between" style="padding:12px 14px;"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Calendar); }>
                        <div class="row gap-10"><MatIcon name="calendar_month" size=20 color="var(--warning)" /><b>"Plan & Calendar"</b></div>
                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                    </div>
                    <div class="b-card b-card-interactive row-between" style="padding:12px 14px;"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Subscriptions); }>
                        <div class="row gap-10"><MatIcon name="event_repeat" size=20 color="var(--accent-ink)" /><b>"Monthly Subscriptions"</b></div>
                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                    </div>
                    <div class="b-card b-card-interactive row-between" style="padding:12px 14px;"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Fomo); }>
                        <div class="row gap-10"><MatIcon name="psychology_alt" size=20 color="var(--accent-rose)" /><b>"Spending Check (Kamalia AI)"</b></div>
                        <MatIcon name="chevron_right" size=18 color="var(--text-muted)" />
                    </div>
                </div>

                <div class="grid-2 mb-12">
                    <button class="btn-secondary btn-sm" on:click=move |_| ctx.open_modal(ActiveModal::Contact)>
                        <MatIcon name="support_agent" size=16 />"Help & Support"
                    </button>
                    <button class="btn-secondary btn-sm" on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Privacy))>
                        <MatIcon name="privacy_tip" size=16 />"Privacy Policy"
                    </button>
                </div>
                <div class="text-muted" style="text-align:center;font-size:11px;">
                    "Blupp v1.2.0 (Rust WASM) · Built by ApekDragon"
                </div>
            </div>
        </div>
    }
}

/// Avatar Studio Sheet (12 Character Presets, 8 Monograms, Device Photo/Camera -> Cropper).
#[component]
pub fn AvatarStudioModal() -> impl IntoView {
    let ctx = use_app_ctx();

    let pick_photo = move |is_camera: bool| {
        #[cfg(target_arch = "wasm32")]
        web_bridge::pick_image_with_callback(is_camera, move |picked| {
            ctx.open_modal(ActiveModal::AvatarCrop {
                data_url: picked.data_url,
            });
        });
        #[cfg(not(target_arch = "wasm32"))]
        let _ = is_camera;
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-16">
                    <div class="row gap-12">
                        <BluppAvatar size=52 />
                        <div>
                            <div style="font-size:19px;font-weight:800;">"Avatar Studio"</div>
                            <div class="text-muted" style="font-size:12px;">"Choose a character, monogram, or custom photo"</div>
                        </div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"12 CHARACTER PRESETS"</div>
                <div class="grid-4 mb-16">
                    {CHARACTER_AVATAR_PRESETS.iter().enumerate().map(|(i, p)| {
                        let bg = format!(
                            "width:44px;height:44px;border-radius:50%;display:flex;align-items:center;justify-content:center;background:linear-gradient(135deg,{},{});color:#fff;",
                            argb_to_css_hex(p.colors[0]),
                            argb_to_css_hex(p.colors[1])
                        );
                        let short_lbl = p.name.split_whitespace().last().unwrap_or(p.name);
                        view! {
                            <button
                                class="b-card col"
                                style=move || {
                                    let active = ctx.finance.with(|s| !s.has_custom_profile_image() && s.avatar_type == "preset" && s.avatar_preset_index == i);
                                    if active { "align-items:center;gap:6px;padding:10px 6px;border-color:var(--accent);" }
                                    else { "align-items:center;gap:6px;padding:10px 6px;" }
                                }
                                on:click=move |_| {
                                    ctx.finance.update(|s| s.set_avatar_preset(i));
                                    ctx.sync_profile_image(None);
                                }
                            >
                                <div style=bg><MatIcon name=p.icon size=20 color="#ffffff" /></div>
                                <span style="font-size:10.5px;font-weight:600;">{short_lbl}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"MONOGRAM GRADIENTS"</div>
                <div class="row gap-10 wrap mb-16">
                    {MONOGRAM_GRADIENTS.iter().enumerate().map(|(i, g)| {
                        let initial = ctx.finance.with(|s| {
                            s.user_name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "B".into())
                        });
                        let style = format!(
                            "width:44px;height:44px;border-radius:50%;font-weight:800;font-size:17px;color:#fff;background:linear-gradient(135deg,{},{});display:flex;align-items:center;justify-content:center;",
                            argb_to_css_hex(g.colors[0]),
                            argb_to_css_hex(g.colors[1])
                        );
                        view! {
                            <button
                                style=style
                                title=g.name
                                on:click=move |_| {
                                    ctx.finance.update(|s| s.set_monogram_color(i));
                                    ctx.sync_profile_image(None);
                                }
                            >
                                {initial}
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"DEVICE PHOTO & CAMERA"</div>
                <div class="grid-2 mb-12">
                    <button class="btn-secondary btn-pill" on:click=move |_| pick_photo(false)>
                        <MatIcon name="photo_library" size=18 />"Gallery"
                    </button>
                    <button class="btn-secondary btn-pill" on:click=move |_| pick_photo(true)>
                        <MatIcon name="photo_camera" size=18 />"Camera"
                    </button>
                </div>

                {move || ctx.finance.with(|s| s.has_custom_profile_image()).then(|| view! {
                    <button
                        class="btn-danger w-full btn-pill"
                        on:click=move |_| {
                            ctx.finance.update(|s| s.remove_profile_picture());
                            ctx.sync_profile_image(None);
                            ctx.toast_info("Custom photo removed.");
                        }
                    >
                        "Remove Custom Photo & Use Preset"
                    </button>
                })}
            </div>
        </div>
    }
}

/// Interactive Circular 240x240 Avatar Cropper (`blupp_avatar_crop_dialog.dart`).
#[component]
pub fn AvatarCropModal(data_url: String) -> impl IntoView {
    let ctx = use_app_ctx();
    let zoom = RwSignal::new(1.0_f64);
    let offset_x = RwSignal::new(0.0_f64);
    let offset_y = RwSignal::new(0.0_f64);
    let url_for_save = data_url.clone();

    let on_confirm = move |_| {
        #[cfg(target_arch = "wasm32")]
        web_bridge::crop_avatar_to_base64(
            &url_for_save,
            zoom.get(),
            offset_x.get(),
            offset_y.get(),
            move |b64| {
                ctx.finance.update(|s| s.set_profile_image(b64.clone()));
                ctx.sync_profile_image(Some(b64));
                ctx.toast_success("Profile photo updated!");
                ctx.close_modal();
            },
        );
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = &url_for_save;
            ctx.close_modal();
        }
    };

    view! {
        <div class="modal-overlay centered">
            <div class="modal-sheet col" style="max-width:380px;align-items:center;" on:click=|ev| ev.stop_propagation()>
                <div style="font-size:18px;font-weight:800;">"Adjust Profile Picture"</div>
                <div class="text-muted mb-16" style="font-size:12px;">"Zoom and pan to fit inside the circle"</div>
                <div style="width:220px;height:220px;border-radius:50%;overflow:hidden;border:2.5px solid var(--accent);background:#000;position:relative;margin-bottom:16px;">
                    <img
                        src=data_url
                        style=move || format!(
                            "width:100%;height:100%;object-fit:cover;transform:translate({:.0}px,{:.0}px) scale({:.2});",
                            offset_x.get(), offset_y.get(), zoom.get()
                        )
                    />
                </div>
                <div class="w-full col gap-8 mb-16">
                    <label class="b-field-label">{move || format!("Zoom: {:.1}x", zoom.get())}</label>
                    <input type="range" min="1" max="3.5" step="0.05" style="width:100%;accent-color:var(--accent);"
                        prop:value=move || format!("{:.2}", zoom.get())
                        on:input=move |ev| zoom.set(event_target_value(&ev).parse().unwrap_or(1.0)) />
                    <label class="b-field-label">"Horizontal Pan"</label>
                    <input type="range" min="-80" max="80" step="2" style="width:100%;accent-color:var(--accent);"
                        prop:value=move || format!("{:.0}", offset_x.get())
                        on:input=move |ev| offset_x.set(event_target_value(&ev).parse().unwrap_or(0.0)) />
                    <label class="b-field-label">"Vertical Pan"</label>
                    <input type="range" min="-80" max="80" step="2" style="width:100%;accent-color:var(--accent);"
                        prop:value=move || format!("{:.0}", offset_y.get())
                        on:input=move |ev| offset_y.set(event_target_value(&ev).parse().unwrap_or(0.0)) />
                </div>
                <div class="grid-2 w-full">
                    <button class="btn-secondary btn-pill" on:click=move |_| ctx.close_modal()>"Cancel"</button>
                    <button class="btn-accent btn-pill" on:click=on_confirm>"Use Photo"</button>
                </div>
            </div>
        </div>
    }
}

/// Edit Profile Information Sheet.
#[component]
pub fn EditProfileModal() -> impl IntoView {
    let ctx = use_app_ctx();
    let (init_n, init_e, init_p) = ctx
        .finance
        .with_untracked(|s| (s.user_name.clone(), s.user_email.clone(), s.user_phone.clone()));
    let name = RwSignal::new(init_n);
    let email = RwSignal::new(init_e);
    let phone = RwSignal::new(init_p);

    let save = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        if name.get().trim().is_empty() || !email.get().contains('@') {
            ctx.toast_error("Enter a valid name and email.");
            return;
        }
        ctx.finance.update(|s| {
            s.update_profile(&name.get(), &email.get(), Some(&phone.get()));
        });
        ctx.sync_profile();
        ctx.toast_success("Profile updated!");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <form on:submit=save>
                    <div class="row-between mb-16">
                        <div style="font-size:19px;font-weight:800;">"Edit Profile Information"</div>
                        <button type="button" class="btn-icon" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=18 />
                        </button>
                    </div>
                    <div class="col gap-12 mb-16">
                        <div>
                            <label class="b-field-label">"Full Name"</label>
                            <input type="text" class="b-input" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                        </div>
                        <div>
                            <label class="b-field-label">"Email Address"</label>
                            <input type="email" class="b-input" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                        </div>
                        <div>
                            <label class="b-field-label">"Phone Number"</label>
                            <input type="tel" class="b-input" prop:value=move || phone.get() on:input=move |ev| phone.set(event_target_value(&ev)) />
                        </div>
                    </div>
                    <button type="submit" class="btn-accent w-full btn-pill">"Save Changes"</button>
                </form>
            </div>
        </div>
    }
}

#[component]
pub fn NetWorthFormulaModal() -> impl IntoView {
    let ctx = use_app_ctx();
    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-16">
                    <div style="font-size:19px;font-weight:800;">"Net Worth Formula"</div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>
                {move || {
                    let s = ctx.finance.get();
                    view! {
                        <div class="col gap-10">
                            <div class="row-between">
                                <span class="text-sec">"All Banks Balance (+)"</span>
                                <span class="tabular" style="font-weight:700;">{s.format_currency(s.total_bank_balance())}</span>
                            </div>
                            <div class="row-between">
                                <span class="text-sec">"Investments & ASNB (+)"</span>
                                <span class="tabular" style="font-weight:700;color:var(--emerald);">{s.format_currency(s.total_investments_and_savings())}</span>
                            </div>
                            <div class="row-between">
                                <span class="text-sec">"Loans & Liabilities (-)"</span>
                                <span class="tabular" style="font-weight:700;color:var(--expense);">{format!("-{}", s.format_currency(s.total_loans()))}</span>
                            </div>
                            <div class="divider"></div>
                            <div class="row-between">
                                <span style="font-weight:800;">"TOTAL NET WORTH"</span>
                                <span class="serif-num" style="font-size:22px;color:var(--accent-ink);">{s.format_currency(s.total_net_worth())}</span>
                            </div>
                        </div>
                    }
                }}
            </div>
        </div>
    }
}

#[component]
pub fn ContactSupportModal() -> impl IntoView {
    let ctx = use_app_ctx();
    let copy = move |val: &'static str| {
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let _ = web_bridge::copy_to_clipboard(val).await;
        });
        ctx.toast_success(format!("Copied {}", val));
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-16">
                    <div>
                        <div style="font-size:19px;font-weight:800;">"Customer Support"</div>
                        <div class="text-muted" style="font-size:12px;">"Direct assistance from the Blupp team"</div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>
                <div class="col gap-10 mb-14">
                    <div class="b-card row-between" style="padding:14px;">
                        <div>
                            <div style="font-weight:700;">"Email Us Directly"</div>
                            <div class="text-accent" style="font-size:13px;">"support@blupp.ai"</div>
                        </div>
                        <button class="btn-secondary btn-sm btn-pill" on:click=move |_| copy("support@blupp.ai")>"Copy"</button>
                    </div>
                    <div class="b-card row-between" style="padding:14px;">
                        <div>
                            <div style="font-weight:700;">"Customer Hotline"</div>
                            <div class="text-accent" style="font-size:13px;">"+60 12-345 6789"</div>
                        </div>
                        <button class="btn-secondary btn-sm btn-pill" on:click=move |_| copy("+60 12-345 6789")>"Copy"</button>
                    </div>
                </div>
                <div class="b-card" style="padding:12px 14px;background:var(--surface-light);font-size:12px;color:var(--text-secondary);">
                    "Live Support Hours: Mon - Fri, 9:00 AM - 6:00 PM (GMT+8). Average response time: < 15 mins."
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn LegalDocumentModal(doc: LegalDoc) -> impl IntoView {
    let ctx = use_app_ctx();
    let (title, body) = match doc {
        LegalDoc::Privacy => (
            "Privacy Policy",
            "Blupp AI Finance encrypts all cloud communications over TLS 1.3 and stores your personal ledger under your isolated Supabase user ID. We never sell financial records, never run ad trackers, and your optional Gemini API key stays strictly inside your device's local browser storage.",
        ),
        LegalDoc::Terms => (
            "Terms of Service",
            "Blupp provides personal budgeting, cashflow analytics, and AI behavioral coaching for informational purposes only and does not constitute licensed financial, tax, or investment advice. You retain full ownership of all entries you log.",
        ),
        LegalDoc::Security => (
            "Security Whitepaper",
            "Blupp uses Supabase GoTrue authentication, Row Level Security policies, client-side WebAuthn Face ID / Touch ID verification, and zero-storage local processing for Apple Shortcuts SMS detection.",
        ),
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-14">
                    <div style="font-size:19px;font-weight:800;">{title}</div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>
                <p class="text-sec" style="line-height:1.65;margin:0 0 18px;">{body}</p>
                <button class="btn-accent w-full btn-pill" on:click=move |_| ctx.close_modal()>"Close"</button>
            </div>
        </div>
    }
}

#[component]
pub fn ScriptableWidgetModal() -> impl IntoView {
    let ctx = use_app_ctx();
    let uid = ctx.active_user_id();
    let script_url = FinanceState::scriptable_widget_url(&uid);
    let loader_code = FinanceState::scriptable_loader_code(&uid);
    let url_copy = script_url.clone();
    let loader_copy = loader_code.clone();

    let copy_txt = move |val: String, label: &'static str| {
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let _ = web_bridge::copy_to_clipboard(&val).await;
        });
        #[cfg(not(target_arch = "wasm32"))]
        let _ = val;
        ctx.toast_success(label);
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-12">
                    <div>
                        <div style="font-size:19px;font-weight:800;">"iOS Square Widget (Scriptable)"</div>
                        <div class="text-muted" style="font-size:12px;">
                            {move || ctx.finance.with(|s| format!("Unique link for {}", if s.user_name.is_empty() { &s.user_email } else { &s.user_name }))}
                        </div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <div class="text-muted mb-6" style="font-size:11px;font-weight:700;">"YOUR UNIQUE WIDGET LINK"</div>
                <div class="b-card mono mb-12" style="padding:10px 12px;font-size:11px;word-break:break-all;background:var(--surface-light);">
                    {script_url}
                </div>

                <div class="grid-2 mb-16">
                    <button
                        class="btn-secondary btn-pill"
                        on:click=move |_| copy_txt(url_copy.clone(), "Copied unique widget link!")
                    >"Copy Link"</button>
                    <button
                        class="btn-accent btn-pill"
                        on:click=move |_| copy_txt(loader_copy.clone(), "Copied Scriptable loader code!")
                    >"Copy for Scriptable"</button>
                </div>

                <div class="col gap-8">
                    <div class="b-card" style="padding:12px 14px;">
                        <div style="font-weight:700;font-size:13px;">"1. Paste into Scriptable"</div>
                        <div class="text-muted" style="font-size:12px;">"Open the Scriptable iOS app, create a new script named Blupp, and paste the copied loader snippet."</div>
                    </div>
                    <div class="b-card" style="padding:12px 14px;">
                        <div style="font-weight:700;font-size:13px;">"2. Add Small (Square) Widget"</div>
                        <div class="text-muted" style="font-size:12px;">"Long-press your iPhone Home Screen, add a Small Scriptable widget, and choose your Blupp script."</div>
                    </div>
                </div>
            </div>
        </div>
    }
}

#[component]
pub fn IosShortcutsGuideModal() -> impl IntoView {
    let ctx = use_app_ctx();
    let tab = RwSignal::new(0usize);
    let origin = web_bridge::current_origin();
    let quick_url = format!("{}/?action=add", origin);
    let log_prefix = format!("{}/?log=", origin);
    let q_copy = quick_url.clone();
    let l_copy = log_prefix.clone();

    let copy_val = move |val: String, msg: &'static str| {
        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let _ = web_bridge::copy_to_clipboard(&val).await;
        });
        #[cfg(not(target_arch = "wasm32"))]
        let _ = val;
        ctx.toast_success(msg);
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-14">
                    <div>
                        <div style="font-size:19px;font-weight:800;">"iOS Bank Automation"</div>
                        <div class="text-muted" style="font-size:12px;">"Apple Shortcuts auto-sync for MAE, CIMB & TNG"</div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                <div class="b-segmented mb-14">
                    <button class=move || if tab.get() == 0 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                        on:click=move |_| tab.set(0)>"⚡ When Bank Closes"</button>
                    <button class=move || if tab.get() == 1 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                        on:click=move |_| tab.set(1)>"✉️ Gmail / Mail Sync"</button>
                </div>

                {move || if tab.get() == 0 {
                    let qc = q_copy.clone();
                    view! {
                        <div class="col gap-10 mb-14">
                            <div class="b-card" style="padding:12px 14px;font-size:12.5px;">
                                "1. Open Apple Shortcuts → Automation → App."<br/>
                                "2. Select MAE, CIMB OCTO, or Touch 'n Go → Is Closed → Run Immediately."<br/>
                                "3. Add action Open URLs with your Blupp Quick-Log URL:"
                            </div>
                            <div class="b-card mono" style="padding:10px 12px;font-size:11.5px;background:var(--surface-light);">{quick_url.clone()}</div>
                            <button class="btn-secondary btn-pill" on:click=move |_| copy_val(qc.clone(), "Copied Blupp Quick-Log URL!")>
                                "Copy Blupp Quick-Log URL"
                            </button>
                        </div>
                    }.into_any()
                } else {
                    let lc = l_copy.clone();
                    view! {
                        <div class="col gap-10 mb-14">
                            <div class="b-card" style="padding:12px 14px;font-size:12.5px;">
                                "1. New Automation → Email from your bank."<br/>
                                "2. Add URL Encode (Shortcut Input) → Open URLs with prefix:"
                            </div>
                            <div class="b-card mono" style="padding:10px 12px;font-size:11.5px;background:var(--surface-light);">{log_prefix.clone()}</div>
                            <button class="btn-secondary btn-pill" on:click=move |_| copy_val(lc.clone(), "Copied Email URL Prefix!")>
                                "Copy Email URL Prefix"
                            </button>
                        </div>
                    }.into_any()
                }}

                <button
                    class="btn-accent w-full btn-pill"
                    on:click=move |_| {
                        let sample = "DuitNow Transfer to STARBUCKS RM 21.50 on 19/10/2026".to_string();
                        if let Some(parsed) = ctx.finance.with_untracked(|s| AiNlpService::parse(&sample, s)) {
                            ctx.open_modal(ActiveModal::ShortcutConfirm {
                                parsed,
                                raw_text: sample,
                                source_label: "Apple Shortcut Simulation".into(),
                            });
                        }
                    }
                >
                    "Test Shortcut Simulation"
                </button>
            </div>
        </div>
    }
}
