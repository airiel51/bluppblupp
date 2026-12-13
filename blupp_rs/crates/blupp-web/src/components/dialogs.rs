use crate::components::ui::{BluppAvatar, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal, ActiveOverlay, AppTab, LegalDoc};
use blupp_core::*;
use blupp_services::*;
use leptos::prelude::*;
use std::collections::HashMap;

/// Quick-Add Action Sheet.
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
                            source_label: "Pasted bank notification".into(),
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
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Add transaction"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-md">
                    <div>
                        <h2 style="font-size:var(--text-xl);font-weight:700;">"Add"</h2>
                        <div class="text-muted" style="font-size:var(--text-xs);">"Choose how to log an entry"</div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <div class="ios-group">
                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| ctx.open_modal(ActiveModal::AddTransaction {
                            preselected_date: None,
                            existing_tx: None,
                            initial_type: None,
                        })
                    >
                        <div class="ios-row-lead">
                            <div class="b-icon-badge b-icon-badge--accent">
                                <MatIcon name="add_card" size=20 />
                            </div>
                            <div class="min-w-0">
                                <div class="ios-row-title">"Add expense or income"</div>
                                <div class="ios-row-sub">"Enter details manually"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--color-accent-text)" />
                    </button>

                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiQuickLog)
                    >
                        <div class="ios-row-lead">
                            <div class="b-icon-badge">
                                <MatIcon name="bolt" size=20 color="var(--color-accent-text)" />
                            </div>
                            <div class="min-w-0">
                                <div class="ios-row-title">"Quick-log"</div>
                                <div class="ios-row-sub">"Type or speak a short sentence"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--color-muted)" />
                    </button>

                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiReceiptScanner)
                    >
                        <div class="ios-row-lead">
                            <div class="b-icon-badge">
                                <MatIcon name="document_scanner" size=20 />
                            </div>
                            <div class="min-w-0">
                                <div class="ios-row-title">"Scan a receipt"</div>
                                <div class="ios-row-sub">"Read merchant, total, and items"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--color-muted)" />
                    </button>

                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| {
                            ctx.close_modal();
                            ctx.open_overlay(ActiveOverlay::Fomo);
                        }
                    >
                        <div class="ios-row-lead">
                            <div class="b-icon-badge">
                                <MatIcon name="psychology_alt" size=20 />
                            </div>
                            <div class="min-w-0">
                                <div class="ios-row-title">"Check a purchase"</div>
                                <div class="ios-row-sub">"See how an item fits this month's budget"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--color-muted)" />
                    </button>

                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=paste_sms
                    >
                        <div class="ios-row-lead">
                            <div class="b-icon-badge">
                                <MatIcon name="content_paste" size=20 />
                            </div>
                            <div class="min-w-0">
                                <div class="ios-row-title">"Paste bank SMS"</div>
                                <div class="ios-row-sub">"Turn a copied alert into a transaction"</div>
                            </div>
                        </div>
                        <MatIcon name="chevron_right" size=20 color="var(--color-muted)" />
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Monthly Overall and Category Budget Sheet.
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
        ctx.toast_success("Budgets saved.");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Monthly and category budgets"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-md">
                    <div>
                        <h2 style="font-size:var(--text-xl);font-weight:700;">"Monthly budgets"</h2>
                        <div class="text-muted" style="font-size:var(--text-xs);">"Set your overall target and category limits"</div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <div class="b-well mb-sm">
                    <div class="row-between mb-xs">
                        <span class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Monthly target"</span>
                        <span class="tabular text-accent" style="font-size:var(--text-xs);font-weight:700;">
                            {move || {
                                let alloc: f64 = cat_vals.get().values().sum();
                                ctx.finance.with(|s| format!("Allocated: {}", s.format_currency(alloc)))
                            }}
                        </span>
                    </div>
                    <input
                        type="number"
                        step="50"
                        class="b-input serif-num mb-sm"
                        style="font-size:22px;"
                        prop:value=move || overall_str.get()
                        on:input=move |ev| overall_str.set(event_target_value(&ev))
                    />
                    <label class="row gap-xs" style="font-size:var(--text-xs);cursor:pointer;">
                        <input
                            type="checkbox"
                            prop:checked=move || sync_overall.get()
                            on:change=move |ev| sync_overall.set(event_target_checked(&ev))
                        />
                        <span>"Match overall budget to the sum of category limits"</span>
                    </label>
                </div>

                // Presets
                <div class="wrap gap-xs mb-md">
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| apply_ratios(&[
                            ("groceries", 0.20), ("utilities", 0.15), ("transport", 0.15), ("food", 0.15),
                            ("shopping", 0.10), ("entertainment", 0.05), ("health", 0.10), ("other_exp", 0.10),
                        ])
                    >"50/30/20 split"</button>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| apply_ratios(&[
                            ("food", 0.25), ("groceries", 0.20), ("utilities", 0.15), ("transport", 0.12),
                            ("shopping", 0.10), ("entertainment", 0.08), ("health", 0.05), ("other_exp", 0.05),
                        ])
                    >"Balanced"</button>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| cat_vals.set(HashMap::new())
                    >"Clear"</button>
                </div>

                // Category Rows
                <div class="ios-group mb-md">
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
                            <div class="ios-row" style="display:block;">
                                <div class="row-between gap-sm mb-xs">
                                    <div class="ios-row-lead">
                                        <div class="b-icon-badge" style=format!("background:{};color:var(--color-ivory-on-dark);", color_hex)>
                                            <MatIcon name=cat.icon size=18 />
                                        </div>
                                        <div class="min-w-0">
                                            <div class="ios-row-title truncate">{cat.name}</div>
                                            <div
                                                class=move || {
                                                    let lim = cat_vals.get().get(&cid_over).copied().unwrap_or(0.0);
                                                    if lim > 0.0 && spent > lim { "ios-row-sub text-expense" } else { "ios-row-sub" }
                                                }
                                            >
                                                {format!("Spent: {}", spent_str)}
                                            </div>
                                        </div>
                                    </div>
                                    <input
                                        type="number"
                                        step="50"
                                        min="0"
                                        class="b-input tabular"
                                        style="width:104px;min-height:38px;padding:6px 10px;text-align:right;font-weight:700;"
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
                                    style="width:100%;accent-color:var(--color-accent);"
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

                <button type="button" class="btn-accent w-full" on:click=save>
                    "Save budgets"
                </button>
            </div>
        </div>
    }
}

/// Gemini API Key Configuration Dialog.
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
            feedback.set(Some((true, "Key saved locally.".into())));
            testing.set(false);
        }
    };

    view! {
        <div class="modal-overlay centered" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Gemini AI settings"
                style="max-width:480px;"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="row-between mb-md">
                    <div class="row gap-sm">
                        <div class="b-icon-badge b-icon-badge--positive">
                            <MatIcon name="auto_awesome" size=20 />
                        </div>
                        <div>
                            <h2 style="font-size:var(--text-lg);font-weight:700;">"Gemini AI"</h2>
                            <div class="text-positive" style="font-size:var(--text-xs);font-weight:600;">
                                {move || {
                                    let _v = ctx.gemini_version.get();
                                    if GeminiClient::has_api_key() { "Connected" } else { "Local mode" }
                                }}
                            </div>
                        </div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <label class="b-field-label">"Model"</label>
                <div class="b-segmented mb-md">
                    <button
                        type="button"
                        class=move || if model.get() == "gemini-2.5-flash" { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                        on:click=move |_| {
                            model.set("gemini-2.5-flash".into());
                            GeminiClient::set_model("gemini-2.5-flash");
                            ctx.gemini_version.update(|v| *v += 1);
                        }
                    >"Gemini 2.5 Flash"</button>
                    <button
                        type="button"
                        class=move || if model.get() == "gemini-2.5-flash-lite" { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                        on:click=move |_| {
                            model.set("gemini-2.5-flash-lite".into());
                            GeminiClient::set_model("gemini-2.5-flash-lite");
                            ctx.gemini_version.update(|v| *v += 1);
                        }
                    >"Gemini Flash-Lite"</button>
                </div>

                <label class="b-field-label">"API key"</label>
                <div class="row gap-xs mb-sm">
                    <input
                        type=move || if show_key.get() { "text" } else { "password" }
                        class="b-input mono"
                        placeholder="AIzaSy..."
                        prop:value=move || api_key.get()
                        on:input=move |ev| api_key.set(event_target_value(&ev))
                    />
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label=move || if show_key.get() { "Hide key" } else { "Show key" }
                        on:click=move |_| show_key.update(|v| *v = !*v)
                    >
                        <MatIcon name=if show_key.get() { "visibility_off" } else { "visibility" } size=19 />
                    </button>
                </div>

                <div class="b-well mb-md" style="font-size:var(--text-xs);">
                    "Get a free API key at "
                    <a href=AiConfig::GET_API_KEY_URL target="_blank" rel="noopener noreferrer">
                        {AiConfig::GET_API_KEY_URL}
                    </a>
                </div>

                {move || feedback.get().map(|(ok, msg)| view! {
                    <div
                        class=if ok { "b-well text-positive mb-md" } else { "b-well text-expense mb-md" }
                        style="font-size:var(--text-sm);font-weight:600;"
                    >
                        {msg}
                    </div>
                })}

                <div class="row gap-xs" style="justify-content:flex-end;flex-wrap:wrap;">
                    <button
                        type="button"
                        class="btn-danger btn-sm"
                        on:click=move |_| {
                            GeminiClient::set_api_key("");
                            api_key.set(String::new());
                            ctx.gemini_version.update(|v| *v += 1);
                            ctx.toast_info("Disconnected custom Gemini key.");
                        }
                    >"Disconnect"</button>
                    <button type="button" class="btn-secondary btn-sm" on:click=move |_| ctx.close_modal()>"Done"</button>
                    <button type="button" class="btn-accent btn-sm" on:click=on_verify>
                        {move || if testing.get() { "Testing..." } else { "Verify and save" }}
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Global Command-Palette Search Dialog (Ctrl+K / Cmd+K).
#[component]
pub fn BluppSearchDialog() -> impl IntoView {
    let ctx = use_app_ctx();
    let query = RwSignal::new(String::new());

    view! {
        <div class="modal-overlay centered" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Search Blupp"
                style="max-width:560px;max-height:78dvh;"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="row gap-xs mb-md">
                    <MatIcon name="search" size=20 color="var(--color-accent-text)" />
                    <input
                        type="search"
                        class="b-input"
                        aria-label="Search transactions, accounts, or screens"
                        placeholder="Search transactions, accounts, or screens"
                        autofocus=true
                        prop:value=move || query.get()
                        on:input=move |ev| query.set(event_target_value(&ev))
                    />
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                {move || {
                    let q = query.get().trim().to_lowercase();
                    ctx.finance.with(|s| {

                    let nav_items: Vec<(&str, &str, AppTab, Option<ActiveOverlay>)> = vec![
                        ("Home", "grid_view", AppTab::Home, None),
                        ("Transactions", "receipt_long", AppTab::Tracking, None),
                        ("Analytics", "pie_chart", AppTab::Analytics, None),
                        ("Profile and settings", "person", AppTab::Profile, None),
                        ("Plan and calendar", "calendar_month", AppTab::Home, Some(ActiveOverlay::Calendar)),
                        ("Monthly subscriptions", "event_repeat", AppTab::Home, Some(ActiveOverlay::Subscriptions)),
                        ("Kamalia spending check", "psychology_alt", AppTab::Home, Some(ActiveOverlay::Fomo)),
                        ("Wallet and accounts", "account_balance_wallet", AppTab::Home, Some(ActiveOverlay::Wallet)),
                    ]
                    .into_iter()
                    .filter(|(lbl, _, _, _)| q.is_empty() || lbl.to_lowercase().contains(&q))
                    .collect();

                    let tx_matches: Vec<(String, String)> = if q.is_empty() {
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
                            .map(|t| (t.title.clone(), s.format_currency(t.amount)))
                            .collect()
                    };

                    let bank_matches: Vec<(String, String, String)> = if q.is_empty() {
                        vec![]
                    } else {
                        s.bank_accounts
                            .iter()
                            .filter(|b| {
                                b.name.to_lowercase().contains(&q)
                                    || b.account_number.to_lowercase().contains(&q)
                            })
                            .map(|b| (b.id.clone(), b.name.clone(), s.format_currency(b.balance)))
                            .collect()
                    };

                    view! {
                        <div class="col gap-md">
                            {(!nav_items.is_empty()).then(|| view! {
                                <div>
                                    <div class="section-label">"Navigation"</div>
                                    <div class="ios-group">
                                        {nav_items.into_iter().map(|(label, icon, tab, ov)| view! {
                                            <button
                                                type="button"
                                                class="ios-row ios-row--interactive"
                                                on:click=move |_| {
                                                    ctx.close_modal();
                                                    if let Some(o) = ov.clone() {
                                                        ctx.open_overlay(o);
                                                    } else {
                                                        ctx.open_tab(tab);
                                                    }
                                                }
                                            >
                                                <div class="ios-row-lead">
                                                    <MatIcon name=icon size=19 color="var(--color-accent-text)" />
                                                    <span class="ios-row-title">{label}</span>
                                                </div>
                                                <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                                            </button>
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}

                            {(!tx_matches.is_empty()).then(|| view! {
                                <div>
                                    <div class="section-label">"Transactions"</div>
                                    <div class="ios-group">
                                        {tx_matches.into_iter().map(|(title, amt)| {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="ios-row ios-row--interactive"
                                                    on:click=move |_| {
                                                        ctx.close_modal();
                                                        ctx.open_tab(AppTab::Tracking);
                                                    }
                                                >
                                                    <span class="ios-row-title truncate">{title}</span>
                                                    <span class="tabular" style="font-weight:700;font-size:var(--text-sm);">{amt}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}

                            {(!bank_matches.is_empty()).then(|| view! {
                                <div>
                                    <div class="section-label">"Bank accounts"</div>
                                    <div class="ios-group">
                                        {bank_matches.into_iter().map(|(bid, bname, bal)| {
                                            view! {
                                                <button
                                                    type="button"
                                                    class="ios-row ios-row--interactive"
                                                    on:click=move |_| {
                                                        ctx.finance.update(|st| st.selected_bank_id = Some(bid.clone()));
                                                        ctx.close_modal();
                                                        ctx.open_overlay(ActiveOverlay::Wallet);
                                                    }
                                                >
                                                    <span class="ios-row-title">{bname}</span>
                                                    <span class="tabular text-accent" style="font-weight:700;font-size:var(--text-sm);">{bal}</span>
                                                </button>
                                            }
                                        }).collect_view()}
                                    </div>
                                </div>
                            })}
                        </div>
                    }
                    })
                }}
            </div>
        </div>
    }
}

/// Mobile Navigation Menu Sheet.
#[component]
pub fn BluppMobileMenu() -> impl IntoView {
    let ctx = use_app_ctx();

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Workspace menu"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="b-well row gap-sm mb-sm">
                    <BluppAvatar size=46 />
                    <div class="flex-1 min-w-0">
                        <div class="truncate" style="font-size:var(--text-md);font-weight:700;">
                            {move || ctx.finance.with(|s| if s.user_name.is_empty() { "Blupp Member".into() } else { s.user_name.clone() })}
                        </div>
                        <div class="truncate text-muted" style="font-size:var(--text-xs);">
                            {move || ctx.finance.with(|s| s.user_email.clone())}
                        </div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <button
                    type="button"
                    class="b-well row gap-sm w-full mb-md text-muted"
                    style="text-align:left;min-height:44px;"
                    on:click=move |_| ctx.open_modal(ActiveModal::Search)
                >
                    <MatIcon name="search" size=18 />
                    <span style="font-size:var(--text-sm);">"Search transactions and accounts"</span>
                </button>

                <div class="ios-group mb-md">
                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| { ctx.close_modal(); ctx.open_tab(AppTab::Home); }
                    >
                        <div class="ios-row-lead">
                            <MatIcon name="grid_view" size=20 color="var(--color-accent-text)" />
                            <span class="ios-row-title">"Home"</span>
                        </div>
                        <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                    </button>
                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| { ctx.close_modal(); ctx.open_tab(AppTab::Profile); }
                    >
                        <div class="ios-row-lead">
                            <MatIcon name="person" size=20 color="var(--color-accent-text)" />
                            <span class="ios-row-title">"Profile and settings"</span>
                        </div>
                        <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                    </button>
                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Calendar); }
                    >
                        <div class="ios-row-lead">
                            <MatIcon name="calendar_month" size=20 color="var(--color-warning)" />
                            <span class="ios-row-title">"Plan and calendar"</span>
                        </div>
                        <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                    </button>
                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Subscriptions); }
                    >
                        <div class="ios-row-lead">
                            <MatIcon name="event_repeat" size=20 color="var(--color-accent-text)" />
                            <span class="ios-row-title">"Monthly subscriptions"</span>
                        </div>
                        <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                    </button>
                    <button
                        type="button"
                        class="ios-row ios-row--interactive"
                        on:click=move |_| { ctx.close_modal(); ctx.open_overlay(ActiveOverlay::Fomo); }
                    >
                        <div class="ios-row-lead">
                            <MatIcon name="psychology_alt" size=20 color="var(--color-terracotta)" />
                            <span class="ios-row-title">"Kamalia spending check"</span>
                        </div>
                        <MatIcon name="chevron_right" size=19 color="var(--color-muted)" />
                    </button>
                </div>

                <div class="grid-2 mb-sm">
                    <button type="button" class="btn-secondary btn-sm" on:click=move |_| ctx.open_modal(ActiveModal::Contact)>
                        <MatIcon name="support_agent" size=16 />
                        <span>"Support"</span>
                    </button>
                    <button type="button" class="btn-secondary btn-sm" on:click=move |_| ctx.open_modal(ActiveModal::Legal(LegalDoc::Privacy))>
                        <MatIcon name="privacy_tip" size=16 />
                        <span>"Privacy"</span>
                    </button>
                </div>
                <div class="text-muted" style="text-align:center;font-size:var(--text-xs);">
                    "Blupp v1.2.0"
                </div>
            </div>
        </div>
    }
}

/// Avatar Studio Sheet (12 Character Presets, 8 Monograms, Device Photo/Camera).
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
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Customize avatar"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-md">
                    <div class="row gap-sm">
                        <BluppAvatar size=52 />
                        <div>
                            <h2 style="font-size:var(--text-xl);font-weight:700;">"Customize avatar"</h2>
                            <div class="text-muted" style="font-size:var(--text-xs);">"Pick a character, monogram, or photo"</div>
                        </div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <div class="section-label">"Characters"</div>
                <div class="grid-4 mb-md">
                    {CHARACTER_AVATAR_PRESETS.iter().enumerate().map(|(i, p)| {
                        let bg = format!(
                            "width:44px;height:44px;border-radius:50%;display:flex;align-items:center;justify-content:center;background:linear-gradient(135deg,{},{});color:var(--color-ivory-on-dark);",
                            argb_to_css_hex(p.colors[0]),
                            argb_to_css_hex(p.colors[1])
                        );
                        let short_lbl = p.name.split_whitespace().last().unwrap_or(p.name);
                        view! {
                            <button
                                type="button"
                                class="b-well col gap-2xs"
                                style=move || {
                                    let active = ctx.finance.with(|s| !s.has_custom_profile_image() && s.avatar_type == "preset" && s.avatar_preset_index == i);
                                    if active {
                                        "align-items:center;padding:var(--space-xs);outline:2px solid var(--color-accent);"
                                    } else {
                                        "align-items:center;padding:var(--space-xs);"
                                    }
                                }
                                on:click=move |_| {
                                    ctx.finance.update(|s| s.set_avatar_preset(i));
                                    ctx.sync_profile_image(None);
                                }
                            >
                                <div style=bg><MatIcon name=p.icon size=20 color="var(--color-ivory-on-dark)" /></div>
                                <span style="font-size:var(--text-xs);font-weight:600;">{short_lbl}</span>
                            </button>
                        }
                    }).collect_view()}
                </div>

                <div class="section-label">"Monograms"</div>
                <div class="wrap gap-xs mb-md">
                    {MONOGRAM_GRADIENTS.iter().enumerate().map(|(i, g)| {
                        let initial = ctx.finance.with(|s| {
                            s.user_name.chars().next().map(|c| c.to_uppercase().to_string()).unwrap_or_else(|| "B".into())
                        });
                        let style = format!(
                            "width:44px;height:44px;border-radius:50%;font-weight:700;font-size:17px;color:var(--color-ivory-on-dark);background:linear-gradient(135deg,{},{});display:flex;align-items:center;justify-content:center;",
                            argb_to_css_hex(g.colors[0]),
                            argb_to_css_hex(g.colors[1])
                        );
                        view! {
                            <button
                                type="button"
                                style=style
                                aria-label=g.name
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

                <div class="section-label">"Upload photo"</div>
                <div class="grid-2 mb-sm">
                    <button type="button" class="btn-secondary" on:click=move |_| pick_photo(false)>
                        <MatIcon name="photo_library" size=18 />
                        <span>"Library"</span>
                    </button>
                    <button type="button" class="btn-secondary" on:click=move |_| pick_photo(true)>
                        <MatIcon name="photo_camera" size=18 />
                        <span>"Camera"</span>
                    </button>
                </div>

                {move || ctx.finance.with(|s| s.has_custom_profile_image()).then(|| view! {
                    <button
                        type="button"
                        class="btn-danger w-full mt-xs"
                        on:click=move |_| {
                            ctx.finance.update(|s| s.remove_profile_picture());
                            ctx.sync_profile_image(None);
                            ctx.toast_info("Custom photo removed.");
                        }
                    >
                        "Remove photo"
                    </button>
                })}
            </div>
        </div>
    }
}

/// Interactive Circular 240x240 Avatar Cropper.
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
                ctx.toast_success("Profile photo updated.");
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
            <div
                class="modal-sheet col"
                role="dialog"
                aria-modal="true"
                aria-label="Adjust profile photo"
                style="max-width:380px;align-items:center;"
                on:click=|ev| ev.stop_propagation()
            >
                <h2 style="font-size:var(--text-lg);font-weight:700;">"Adjust profile photo"</h2>
                <div class="text-muted mb-md mt-xs" style="font-size:var(--text-xs);">"Zoom and center inside the circle"</div>
                <div style="width:220px;height:220px;border-radius:50%;overflow:hidden;border:2px solid var(--color-accent);background:var(--color-espresso-deep);position:relative;margin-bottom:var(--space-md);">
                    <img
                        src=data_url
                        alt="Avatar crop preview"
                        style=move || format!(
                            "width:100%;height:100%;object-fit:cover;transform:translate({:.0}px,{:.0}px) scale({:.2});",
                            offset_x.get(), offset_y.get(), zoom.get()
                        )
                    />
                </div>
                <div class="w-full col gap-xs mb-md">
                    <label class="b-field-label">{move || format!("Zoom: {:.1}x", zoom.get())}</label>
                    <input type="range" min="1" max="3.5" step="0.05" style="width:100%;accent-color:var(--color-accent);"
                        prop:value=move || format!("{:.2}", zoom.get())
                        on:input=move |ev| zoom.set(event_target_value(&ev).parse().unwrap_or(1.0)) />
                    <label class="b-field-label">"Horizontal position"</label>
                    <input type="range" min="-80" max="80" step="2" style="width:100%;accent-color:var(--color-accent);"
                        prop:value=move || format!("{:.0}", offset_x.get())
                        on:input=move |ev| offset_x.set(event_target_value(&ev).parse().unwrap_or(0.0)) />
                    <label class="b-field-label">"Vertical position"</label>
                    <input type="range" min="-80" max="80" step="2" style="width:100%;accent-color:var(--color-accent);"
                        prop:value=move || format!("{:.0}", offset_y.get())
                        on:input=move |ev| offset_y.set(event_target_value(&ev).parse().unwrap_or(0.0)) />
                </div>
                <div class="grid-2 w-full">
                    <button type="button" class="btn-secondary" on:click=move |_| ctx.close_modal()>"Cancel"</button>
                    <button type="button" class="btn-accent" on:click=on_confirm>"Use photo"</button>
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
        ctx.toast_success("Profile updated.");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Edit profile"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <form on:submit=save>
                    <div class="row-between mb-md">
                        <h2 style="font-size:var(--text-xl);font-weight:700;">"Edit profile"</h2>
                        <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=20 />
                        </button>
                    </div>
                    <div class="col gap-sm mb-md">
                        <div>
                            <label class="b-field-label">"Full name"</label>
                            <input type="text" class="b-input" prop:value=move || name.get() on:input=move |ev| name.set(event_target_value(&ev)) />
                        </div>
                        <div>
                            <label class="b-field-label">"Email"</label>
                            <input type="email" class="b-input" prop:value=move || email.get() on:input=move |ev| email.set(event_target_value(&ev)) />
                        </div>
                        <div>
                            <label class="b-field-label">"Phone"</label>
                            <input type="tel" class="b-input" prop:value=move || phone.get() on:input=move |ev| phone.set(event_target_value(&ev)) />
                        </div>
                    </div>
                    <button type="submit" class="btn-accent w-full">"Save changes"</button>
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
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Net worth breakdown"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-md">
                    <h2 style="font-size:var(--text-xl);font-weight:700;">"Net worth breakdown"</h2>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>
                {move || ctx.finance.with(|s| {
                    view! {
                        <div class="col gap-sm">
                            <div class="row-between">
                                <span class="text-sec">"Bank balances"</span>
                                <span class="tabular" style="font-weight:700;">{s.format_currency(s.total_bank_balance())}</span>
                            </div>
                            <div class="row-between">
                                <span class="text-sec">"Investments and savings"</span>
                                <span class="tabular text-positive" style="font-weight:700;">{s.format_currency(s.total_investments_and_savings())}</span>
                            </div>
                            <div class="row-between">
                                <span class="text-sec">"Loans and liabilities"</span>
                                <span class="tabular text-expense" style="font-weight:700;">{format!("-{}", s.format_currency(s.total_loans()))}</span>
                            </div>
                            <div class="divider"></div>
                            <div class="row-between">
                                <span style="font-weight:700;">"Total net worth"</span>
                                <span class="serif-num text-accent" style="font-size:22px;">{s.format_currency(s.total_net_worth())}</span>
                            </div>
                        </div>
                    }
                })}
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
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Contact support"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-md">
                    <div>
                        <h2 style="font-size:var(--text-xl);font-weight:700;">"Contact support"</h2>
                        <div class="text-muted" style="font-size:var(--text-xs);">"Reach the Blupp team directly"</div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>
                <div class="ios-group mb-md">
                    <div class="ios-row">
                        <div class="min-w-0">
                            <div class="ios-row-title">"Email"</div>
                            <div class="text-accent" style="font-size:var(--text-sm);">"support@blupp.ai"</div>
                        </div>
                        <button type="button" class="btn-secondary btn-sm" on:click=move |_| copy("support@blupp.ai")>"Copy"</button>
                    </div>
                    <div class="ios-row">
                        <div class="min-w-0">
                            <div class="ios-row-title">"Phone"</div>
                            <div class="text-accent" style="font-size:var(--text-sm);">"+60 12-345 6789"</div>
                        </div>
                        <button type="button" class="btn-secondary btn-sm" on:click=move |_| copy("+60 12-345 6789")>"Copy"</button>
                    </div>
                </div>
                <div class="b-well text-sec" style="font-size:var(--text-xs);">
                    "Support hours: Monday to Friday, 9:00 AM to 6:00 PM (GMT+8)."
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
            "Privacy policy",
            "Blupp syncs your ledger over TLS and isolates every record under your Supabase user ID. We do not sell financial data or run ad trackers. If you add a Gemini API key, it stays in your browser's local storage.",
        ),
        LegalDoc::Terms => (
            "Terms of service",
            "Blupp provides personal budgeting, expense tracking, and spending pace calculations for your own reference. It does not provide licensed financial, tax, or investment advice. You retain full ownership of the records you enter.",
        ),
        LegalDoc::Security => (
            "Security",
            "Blupp uses Supabase authentication, Row Level Security rules per user account, browser WebAuthn for Face ID or Touch ID where supported, and local parsing for pasted bank notifications.",
        ),
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label=title
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-sm">
                    <h2 style="font-size:var(--text-xl);font-weight:700;">{title}</h2>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>
                <p class="text-sec mb-lg" style="line-height:1.6;">{body}</p>
                <button type="button" class="btn-accent w-full" on:click=move |_| ctx.close_modal()>"Done"</button>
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
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="iOS Home Screen widget setup"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-sm">
                    <div>
                        <h2 style="font-size:var(--text-xl);font-weight:700;">"iOS Home Screen widget"</h2>
                        <div class="text-muted" style="font-size:var(--text-xs);">
                            {move || ctx.finance.with(|s| format!("Scriptable link for {}", if s.user_name.is_empty() { &s.user_email } else { &s.user_name }))}
                        </div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <div class="section-label">"Your widget link"</div>
                <div class="b-well mono mb-sm" style="font-size:var(--text-xs);word-break:break-all;">
                    {script_url}
                </div>

                <div class="grid-2 mb-md">
                    <button
                        type="button"
                        class="btn-secondary"
                        on:click=move |_| copy_txt(url_copy.clone(), "Widget link copied.")
                    >"Copy link"</button>
                    <button
                        type="button"
                        class="btn-accent"
                        on:click=move |_| copy_txt(loader_copy.clone(), "Scriptable loader copied.")
                    >"Copy Scriptable code"</button>
                </div>

                <div class="ios-group">
                    <div class="ios-row" style="display:block;">
                        <div class="ios-row-title">"1. Paste into Scriptable"</div>
                        <div class="ios-row-sub">"Open the Scriptable iOS app, create a new script named Blupp, and paste the loader snippet."</div>
                    </div>
                    <div class="ios-row" style="display:block;">
                        <div class="ios-row-title">"2. Add a small widget"</div>
                        <div class="ios-row-sub">"Long-press your iPhone Home Screen, add a Small Scriptable widget, and choose Blupp."</div>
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
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Apple Shortcuts setup"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-sm">
                    <div>
                        <h2 style="font-size:var(--text-xl);font-weight:700;">"Apple Shortcuts sync"</h2>
                        <div class="text-muted" style="font-size:var(--text-xs);">"Auto-log MAE, CIMB, and TNG transactions"</div>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                <div class="b-segmented mb-md">
                    <button
                        type="button"
                        class=move || if tab.get() == 0 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                        on:click=move |_| tab.set(0)
                    >"When bank closes"</button>
                    <button
                        type="button"
                        class=move || if tab.get() == 1 { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                        on:click=move |_| tab.set(1)
                    >"Email receipts"</button>
                </div>

                {move || if tab.get() == 0 {
                    let qc = q_copy.clone();
                    view! {
                        <div class="col gap-sm mb-md">
                            <div class="b-well" style="font-size:var(--text-sm);line-height:1.55;">
                                "1. Open Apple Shortcuts, go to Automation, and choose App."<br/>
                                "2. Select MAE, CIMB OCTO, or Touch 'n Go, then choose Is Closed and Run Immediately."<br/>
                                "3. Add the Open URLs action with your Blupp quick-log link:"
                            </div>
                            <div class="b-well mono" style="font-size:var(--text-xs);word-break:break-all;">{quick_url.clone()}</div>
                            <button type="button" class="btn-secondary" on:click=move |_| copy_val(qc.clone(), "Quick-log URL copied.")>
                                "Copy quick-log URL"
                            </button>
                        </div>
                    }.into_any()
                } else {
                    let lc = l_copy.clone();
                    view! {
                        <div class="col gap-sm mb-md">
                            <div class="b-well" style="font-size:var(--text-sm);line-height:1.55;">
                                "1. Create a new Email automation matching receipts from your bank."<br/>
                                "2. URL-encode the shortcut input and pass it to Open URLs with this prefix:"
                            </div>
                            <div class="b-well mono" style="font-size:var(--text-xs);word-break:break-all;">{log_prefix.clone()}</div>
                            <button type="button" class="btn-secondary" on:click=move |_| copy_val(lc.clone(), "Email URL prefix copied.")>
                                "Copy email URL prefix"
                            </button>
                        </div>
                    }.into_any()
                }}

                <button
                    type="button"
                    class="btn-accent w-full"
                    on:click=move |_| {
                        let sample = "DuitNow Transfer to STARBUCKS RM 21.50 on 19/10/2026".to_string();
                        if let Some(parsed) = ctx.finance.with_untracked(|s| AiNlpService::parse(&sample, s)) {
                            ctx.open_modal(ActiveModal::ShortcutConfirm {
                                parsed,
                                raw_text: sample,
                                source_label: "Shortcut preview".into(),
                            });
                        }
                    }
                >
                    "Test shortcut detection"
                </button>
            </div>
        </div>
    }
}
