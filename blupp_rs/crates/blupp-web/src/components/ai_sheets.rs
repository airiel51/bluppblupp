use crate::components::ui::{FormattedText, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_core::*;
use blupp_services::*;
use leptos::prelude::*;

/// Natural Language and Voice Quick-Log Sheet.
#[component]
pub fn AiQuickLogSheet() -> impl IntoView {
    let ctx = use_app_ctx();
    let prompt = RwSignal::new(String::new());
    let is_listening = RwSignal::new(false);
    let speech_handle = StoredValue::new_local(Option::<SpeechHandle>::None);

    let presets = [
        "Ramen RM 28 using Maybank",
        "Shell Petrol RM 50",
        "Earned RM 650 Freelance UI project",
        "Cinema ticket RM 26 CIMB",
        "Lotus groceries RM 92 yesterday",
        "Panadol pharmacy RM 14",
        "TNB electric bill RM 125",
    ];

    let parsed = Signal::derive(move || {
        let text = prompt.get();
        ctx.finance.with(|s| AiNlpService::parse(&text, s))
    });

    let toggle_voice = move |_| {
        #[cfg(target_arch = "wasm32")]
        {
            if is_listening.get() {
                speech_handle.with_value(|opt| {
                    if let Some(h) = opt {
                        web_bridge::stop_speech_listening(h);
                    }
                });
                is_listening.set(false);
            } else {
                let h = web_bridge::start_speech_listening(
                    move |txt, _is_final| {
                        prompt.set(txt);
                    },
                    move |listening, err| {
                        is_listening.set(listening);
                        if let Some(e) = err {
                            ctx.toast_error(e);
                        }
                    },
                );
                speech_handle.set_value(Some(h));
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = speech_handle;
            is_listening.set(false);
            ctx.toast_info("Voice input runs in web browsers.");
        }
    };

    let confirm_log = move |_| {
        let Some(p) = parsed.get_untracked() else {
            ctx.toast_error("Describe an expense or income first.");
            return;
        };
        if p.amount <= 0.0 {
            ctx.toast_error("Could not detect an amount (e.g. RM 25).");
            return;
        }
        let bank_id = p.bank_account_id.unwrap_or_else(|| {
            ctx.finance.with_untracked(|s| {
                s.bank_accounts
                    .first()
                    .map(|b| b.id.clone())
                    .unwrap_or_else(|| "mb_1".into())
            })
        });
        let tx = TransactionItem {
            id: format!("tx_nlp_{}", now_epoch_millis()),
            title: p.title,
            amount: p.amount,
            tx_type: p.tx_type,
            category_id: p.category_id,
            date: p.date,
            bank_account_id: bank_id,
            note: Some("Quick-log entry".into()),
            is_transfer: false,
        };
        let mut bank_upd = None;
        ctx.finance.update(|s| {
            bank_upd = s.add_transaction(tx.clone(), true);
        });
        ctx.sync_tx_upsert(tx);
        if let Some((bid, bal)) = bank_upd {
            ctx.sync_bank_balance(bid, bal);
        }
        ctx.toast_success("Transaction saved.");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Quick-log transaction"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-sm">
                    <div>
                        <span class="b-pill b-pill--positive">
                            <MatIcon name="bolt" size=14 />
                            <span>"Natural language"</span>
                        </span>
                        <h2 class="mt-xs" style="font-size:var(--text-xl);font-weight:700;">"Quick-log"</h2>
                    </div>
                    <div class="row gap-xs">
                        <button
                            type="button"
                            class="btn-secondary btn-sm"
                            on:click=move |_| {
                                let txt = prompt.get();
                                let q = urlencoding::encode(if txt.is_empty() { "Coffee RM 15" } else { &txt });
                                let url = format!(
                                    "https://wa.me/?text=Log%20to%20Blupp%3A%20https%3A%2F%2Fbluppblupp.vercel.app%2F%3Flog%3D{}",
                                    q
                                );
                                web_bridge::open_external_url(&url);
                            }
                        >
                            "WhatsApp"
                        </button>
                        <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=20 />
                        </button>
                    </div>
                </div>

                // Input + Voice Button
                <div class="row gap-xs mb-md" style="align-items:flex-start;">
                    <textarea
                        rows="3"
                        class="b-textarea"
                        aria-label="Describe a transaction"
                        placeholder="Type or speak naturally: e.g. Spent RM 24.50 on Starbucks using CIMB yesterday"
                        prop:value=move || prompt.get()
                        on:input=move |ev| prompt.set(event_target_value(&ev))
                    ></textarea>
                    <button
                        type="button"
                        class="btn-icon"
                        style=move || if is_listening.get() {
                            "width:48px;height:48px;background:var(--color-expense);color:var(--color-ivory-on-dark);"
                        } else {
                            "width:48px;height:48px;background:var(--color-accent-tint);color:var(--color-accent-text);"
                        }
                        aria-label="Toggle voice input"
                        on:click=toggle_voice
                    >
                        <MatIcon name=if is_listening.get() { "mic_off" } else { "mic" } size=22 />
                    </button>
                </div>

                // Live NLP Extraction Well
                {move || parsed.get().map(|p| ctx.finance.with(|s| {
                    let cat = s.get_category_by_id(&p.category_id);
                    let bank_name = p
                        .bank_account_id
                        .as_deref()
                        .and_then(|id| s.get_bank_by_id(id))
                        .map(|b| b.name.clone())
                        .unwrap_or_else(|| "Default wallet".into());
                    let is_inc = p.tx_type == TransactionType::Income;
                    view! {
                        <div class="b-well mb-md">
                            <div class="row-between mb-sm">
                                <span class=if is_inc { "b-pill b-pill--positive" } else { "b-pill b-pill--expense" }>
                                    {if is_inc { "Income" } else { "Expense" }}
                                </span>
                                <span class="text-muted" style="font-size:var(--text-xs);">
                                    {format!("{:.0}% match", p.confidence * 100.0)}
                                </span>
                            </div>
                            <div class="grid-2 mb-sm">
                                <div>
                                    <div class="text-muted" style="font-size:var(--text-xs);">"Amount"</div>
                                    <div class="serif-num" style="font-size:20px;">{s.format_currency(p.amount)}</div>
                                </div>
                                <div>
                                    <div class="text-muted" style="font-size:var(--text-xs);">"Title"</div>
                                    <div style="font-weight:700;">{p.title}</div>
                                </div>
                                <div>
                                    <div class="text-muted" style="font-size:var(--text-xs);">"Category"</div>
                                    <div style="font-weight:600;">{cat.name}</div>
                                </div>
                                <div>
                                    <div class="text-muted" style="font-size:var(--text-xs);">"Account"</div>
                                    <div style="font-weight:600;">{bank_name}</div>
                                </div>
                            </div>
                            <button type="button" class="btn-accent w-full" on:click=confirm_log>
                                <MatIcon name="check" size=18 />
                                <span>"Save transaction"</span>
                            </button>
                        </div>
                    }
                }))}

                // Quick Examples
                <div class="section-label">"Quick examples"</div>
                <div class="wrap gap-xs mb-md">
                    {presets.into_iter().map(|chip| view! {
                        <button
                            type="button"
                            class="filter-chip"
                            on:click=move |_| prompt.set(chip.to_string())
                        >
                            {chip}
                        </button>
                    }).collect_view()}
                </div>

                <div class="b-well row-between gap-sm">
                    <div class="row gap-sm min-w-0">
                        <MatIcon name="document_scanner" size=20 color="var(--color-transfer)" />
                        <div class="min-w-0">
                            <div style="font-size:var(--text-sm);font-weight:700;">"Have a receipt or DuitNow QR?"</div>
                            <div class="text-muted" style="font-size:var(--text-xs);">"Upload a photo to extract details."</div>
                        </div>
                    </div>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiReceiptScanner)
                    >
                        "Scan receipt"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// Receipt and DuitNow QR Scanner Sheet.
#[component]
pub fn AiReceiptScannerSheet() -> impl IntoView {
    let ctx = use_app_ctx();
    let is_scanning = RwSignal::new(false);
    let result = RwSignal::new(Option::<ScannedReceiptResult>::None);
    let merchant = RwSignal::new(String::new());
    let amount_str = RwSignal::new(String::new());
    let cat_id = RwSignal::new("food".to_string());
    let bank_id = RwSignal::new(ctx.finance.with_untracked(|s| {
        s.bank_accounts
            .first()
            .map(|b| b.id.clone())
            .unwrap_or_else(|| "mb_1".into())
    }));

    let load_result = move |res: ScannedReceiptResult| {
        merchant.set(res.merchant_name.clone());
        amount_str.set(format!("{:.2}", res.total_amount));
        cat_id.set(res.suggested_category_id.clone());
        bank_id.set(res.suggested_bank_id.clone());
        result.set(Some(res));
        is_scanning.set(false);
    };

    let trigger_pick = move |is_camera: bool| {
        #[cfg(target_arch = "wasm32")]
        {
            web_bridge::pick_image_with_callback(is_camera, move |picked| {
                is_scanning.set(true);
                let fname = picked.name.clone();
                let data_url = picked.data_url.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    gloo_timers::future::TimeoutFuture::new(700).await;
                    let scanned = ctx.finance.with_untracked(|s| {
                        AiReceiptScannerService::analyze_filename(
                            &fname,
                            is_camera,
                            Some(data_url),
                            s,
                        )
                    });
                    load_result(scanned);
                });
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = is_camera;
    };

    let save_scanned = move |_| {
        let amt: f64 = amount_str.get().trim().parse().unwrap_or(0.0);
        let title = merchant.get().trim().to_string();
        if title.is_empty() || amt <= 0.0 {
            ctx.toast_error("Enter a valid merchant and amount.");
            return;
        }
        let r_type = result
            .get_untracked()
            .map(|r| r.receipt_type)
            .unwrap_or_else(|| "Receipt scan".into());
        let tx = TransactionItem {
            id: format!("tx_scan_{}", now_epoch_millis()),
            title,
            amount: amt,
            tx_type: TransactionType::Expense,
            category_id: cat_id.get(),
            date: now_local(),
            bank_account_id: bank_id.get(),
            note: Some(format!("Receipt scan: {}", r_type)),
            is_transfer: false,
        };
        let mut bank_upd = None;
        ctx.finance.update(|s| {
            bank_upd = s.add_transaction(tx.clone(), true);
        });
        ctx.sync_tx_upsert(tx);
        if let Some((bid, bal)) = bank_upd {
            ctx.sync_bank_balance(bid, bal);
        }
        ctx.toast_success("Scanned receipt saved.");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Scan receipt"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-sm">
                    <div>
                        <span class="b-pill b-pill--transfer">
                            <MatIcon name="document_scanner" size=14 />
                            <span>"Receipt scanner"</span>
                        </span>
                        <h2 class="mt-xs" style="font-size:var(--text-xl);font-weight:700;">
                            "Scan receipt or DuitNow QR"
                        </h2>
                    </div>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                {move || if is_scanning.get() {
                    view! {
                        <div class="col gap-sm" style="align-items:center;padding:var(--space-xl) var(--space-md);text-align:center;">
                            <div class="b-icon-badge b-icon-badge--transfer" style="width:56px;height:56px;border-radius:50%;">
                                <MatIcon name="document_scanner" size=28 />
                            </div>
                            <div style="font-size:var(--text-base);font-weight:700;">"Reading receipt details"</div>
                            <div class="text-muted" style="font-size:var(--text-sm);">"Checking merchant, tax, and line items"</div>
                        </div>
                    }.into_any()
                } else if let Some(res) = result.get() {
                    let (exp_cats, banks) = ctx.finance.with(|s| {
                        let cats: Vec<_> = s.categories.iter().filter(|c| c.tx_type == TransactionType::Expense).cloned().collect();
                        (cats, s.bank_accounts.clone())
                    });
                    view! {
                        <div class="col gap-sm">
                            <div class="row-between">
                                <span class="b-pill b-pill--positive">
                                    {format!("{:.0}% match, {}", res.confidence * 100.0, res.receipt_type)}
                                </span>
                                <button type="button" class="btn-link" on:click=move |_| result.set(None)>
                                    "Scan another"
                                </button>
                            </div>
                            <div>
                                <label class="b-field-label">"Merchant"</label>
                                <input
                                    type="text"
                                    class="b-input"
                                    prop:value=move || merchant.get()
                                    on:input=move |ev| merchant.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="b-field-label">"Total"</label>
                                <input
                                    type="number"
                                    step="0.01"
                                    class="b-input serif-num text-transfer"
                                    style="font-size:22px;"
                                    prop:value=move || amount_str.get()
                                    on:input=move |ev| amount_str.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="b-field-label">"Category"</label>
                                <select
                                    class="b-select"
                                    prop:value=move || cat_id.get()
                                    on:change=move |ev| cat_id.set(event_target_value(&ev))
                                >
                                    {exp_cats.into_iter().map(|c| view! { <option value=c.id>{c.name}</option> }).collect_view()}
                                </select>
                            </div>
                            {(!banks.is_empty()).then(|| view! {
                                <div>
                                    <label class="b-field-label">"Paid from"</label>
                                    <select
                                        class="b-select"
                                        prop:value=move || bank_id.get()
                                        on:change=move |ev| bank_id.set(event_target_value(&ev))
                                    >
                                        {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                    </select>
                                </div>
                            })}
                            <div class="b-well">
                                <div class="text-muted mb-xs" style="font-size:var(--text-xs);font-weight:600;">"Line items"</div>
                                {res.line_items.into_iter().map(|line| view! {
                                    <div style="font-size:var(--text-sm);margin-bottom:4px;">{line}</div>
                                }).collect_view()}
                            </div>
                            <button type="button" class="btn-accent w-full mt-xs" on:click=save_scanned>
                                "Save expense"
                            </button>
                        </div>
                    }.into_any()
                } else {
                    let presets = ctx.finance.with(|s| AiReceiptScannerService::get_demo_presets(s));
                    view! {
                        <div>
                            <div class="grid-2 mb-md">
                                <button
                                    type="button"
                                    class="b-well col gap-xs"
                                    style="align-items:center;padding:var(--space-md);text-align:center;"
                                    on:click=move |_| trigger_pick(true)
                                >
                                    <MatIcon name="photo_camera" size=26 color="var(--color-transfer)" />
                                    <span style="font-weight:700;font-size:var(--text-sm);">"Camera"</span>
                                    <span class="text-muted" style="font-size:var(--text-xs);">"Take receipt photo"</span>
                                </button>
                                <button
                                    type="button"
                                    class="b-well col gap-xs"
                                    style="align-items:center;padding:var(--space-md);text-align:center;"
                                    on:click=move |_| trigger_pick(false)
                                >
                                    <MatIcon name="photo_library" size=26 color="var(--color-accent-text)" />
                                    <span style="font-weight:700;font-size:var(--text-sm);">"Photo library"</span>
                                    <span class="text-muted" style="font-size:var(--text-xs);">"Upload DuitNow QR"</span>
                                </button>
                            </div>
                            <div class="section-label">"Sample receipts"</div>
                            <div class="ios-group">
                                {presets.into_iter().map(|p| {
                                    let p_clone = p.clone();
                                    let amt = ctx.finance.with(|s| s.format_currency(p.total_amount));
                                    view! {
                                        <button
                                            type="button"
                                            class="ios-row ios-row--interactive"
                                            on:click=move |_| load_result(p_clone.clone())
                                        >
                                            <div class="min-w-0">
                                                <div class="ios-row-title truncate">{p.merchant_name}</div>
                                                <div class="ios-row-sub truncate">{p.receipt_type}</div>
                                            </div>
                                            <span class="serif-num text-accent" style="font-size:var(--text-base);">{amt}</span>
                                        </button>
                                    }
                                }).collect_view()}
                            </div>
                        </div>
                    }.into_any()
                }}
            </div>
        </div>
    }
}

/// Devil's Advocate Purchase Reality-Check Sheet.
#[component]
pub fn AiDevilsAdvocateSheet(
    initial_item: Option<String>,
    initial_price: Option<f64>,
) -> impl IntoView {
    let ctx = use_app_ctx();
    let messages = RwSignal::new(vec![(
        false,
        "Tell me what you want to buy and what it costs. I will check the math against your budget.".to_string(),
        Option::<DevilsAdvocateCardData>::None,
    )]);
    let chips = RwSignal::new(vec![
        "Should I buy AirPods RM 799?".to_string(),
        "Sneakers RM 480 on sale".to_string(),
        "Mechanical keyboard RM 350".to_string(),
        "SPayLater gadget RM 600".to_string(),
    ]);
    let input = RwSignal::new(String::new());
    let is_typing = RwSignal::new(false);
    let cur_item = RwSignal::new(initial_item.clone());
    let cur_price = RwSignal::new(initial_price);

    let send_text = move |text: String| {
        let trimmed = text.trim().to_string();
        if trimmed.is_empty() || is_typing.get() {
            return;
        }
        if trimmed.contains("30-Day Cooldown") || trimmed.contains("30-day cooldown") {
            let item = cur_item.get().unwrap_or_else(|| "Impulse item".into());
            let price = cur_price.get().unwrap_or(150.0);
            let mut wish = None;
            ctx.finance.update(|s| {
                wish = Some(s.add_to_wishlist(
                    item.clone(),
                    price,
                    "shopping".into(),
                    "30-day cooldown".into(),
                    "Saved from reality check".into(),
                ));
            });
            if let Some(w) = wish {
                ctx.sync_wish_upsert(w);
            }
            ctx.toast_success("Added to 30-day wishlist.");
            ctx.close_modal();
            return;
        }

        messages.update(|m| m.push((true, trimmed.clone(), None)));
        input.set(String::new());
        is_typing.set(true);

        let history: Vec<ChatHistoryTurn> = messages
            .get_untracked()
            .into_iter()
            .map(|(is_user, text, _)| ChatHistoryTurn { is_user, text })
            .collect();
        let state_snap = ctx.finance.get_untracked();
        let ci = cur_item.get_untracked();
        let cp = cur_price.get_untracked();

        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let resp = GeminiClient::generate_devils_advocate_chat(
                &trimmed,
                &state_snap,
                ci.as_deref(),
                cp,
                &history,
                false,
            )
            .await;
            cur_item.set(Some(resp.current_item.clone()));
            cur_price.set(Some(resp.current_price));
            chips.set(resp.suggested_chips);
            messages.update(|m| m.push((false, resp.text, Some(resp.card_data))));
            is_typing.set(false);
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            let resp = AiDevilsAdvocateEngine::generate_response(
                &trimmed,
                &state_snap,
                ci.as_deref(),
                cp,
            );
            cur_item.set(Some(resp.current_item.clone()));
            cur_price.set(Some(resp.current_price));
            chips.set(resp.suggested_chips);
            messages.update(|m| m.push((false, resp.text, Some(resp.card_data))));
            is_typing.set(false);
            let _ = history;
        }
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet col"
                role="dialog"
                aria-modal="true"
                aria-label="Purchase reality check"
                style="height:84dvh;display:flex;"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <div class="row-between mb-sm">
                    <div class="row gap-sm">
                        <div class="b-icon-badge b-icon-badge--accent">
                            <MatIcon name="psychology" size=20 />
                        </div>
                        <div>
                            <h2 style="font-size:var(--text-base);font-weight:700;">"Devil's advocate"</h2>
                            <div class="text-muted" style="font-size:var(--text-xs);">"Purchase reality check"</div>
                        </div>
                    </div>
                    <div class="row gap-xs">
                        <button
                            type="button"
                            class="btn-secondary btn-sm"
                            on:click=move |_| ctx.open_modal(ActiveModal::GeminiApiKey)
                        >
                            {move || {
                                let _v = ctx.gemini_version.get();
                                if GeminiClient::has_api_key() { "Gemini" } else { "AI key" }
                            }}
                        </button>
                        <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=20 />
                        </button>
                    </div>
                </div>

                <div class="col gap-sm flex-1" style="overflow-y:auto;padding:var(--space-2xs) 0 var(--space-sm);">
                    {move || messages.get().into_iter().map(|(is_user, txt, card)| {
                        if is_user {
                            view! { <div class="chat-bubble-user">{txt}</div> }.into_any()
                        } else {
                            view! {
                                <div class="col gap-xs" style="align-items:flex-start;">
                                    <div class="chat-bubble-ai">
                                        <FormattedText text=txt />
                                    </div>
                                    {card.map(|cd| {
                                        let item_c = cd.item.clone();
                                        let price_c = cd.price;
                                        let fv_str = ctx.finance.with(|s| s.format_currency(cd.future_value));
                                        view! {
                                            <div class="b-well" style="width:100%;max-width:360px;">
                                                <div class="text-muted mb-xs" style="font-size:var(--text-xs);font-weight:600;">
                                                    "Cost breakdown"
                                                </div>
                                                <div class="grid-2 mb-sm">
                                                    <div>
                                                        <div class="text-muted" style="font-size:var(--text-xs);">"Work hours"</div>
                                                        <div style="font-weight:700;">{format!("{} hrs", cd.work_hours)}</div>
                                                    </div>
                                                    <div>
                                                        <div class="text-muted" style="font-size:var(--text-xs);">"10-year value"</div>
                                                        <div class="text-positive" style="font-weight:700;">{fv_str}</div>
                                                    </div>
                                                </div>
                                                <button
                                                    type="button"
                                                    class="btn-accent btn-sm w-full"
                                                    on:click=move |_| {
                                                        let mut wish = None;
                                                        ctx.finance.update(|st| {
                                                            wish = Some(st.add_to_wishlist(
                                                                item_c.clone(),
                                                                price_c,
                                                                "shopping".into(),
                                                                "30-day cooldown".into(),
                                                                "Saved from reality check".into(),
                                                            ));
                                                        });
                                                        if let Some(w) = wish { ctx.sync_wish_upsert(w); }
                                                        ctx.toast_success("Added to 30-day wishlist.");
                                                        ctx.close_modal();
                                                    }
                                                >
                                                    "Start 30-day wait"
                                                </button>
                                            </div>
                                        }
                                    })}
                                </div>
                            }.into_any()
                        }
                    }).collect_view()}

                    <Show when=move || is_typing.get()>
                        <div class="chat-bubble-ai text-muted">"Calculating impact..."</div>
                    </Show>
                </div>

                // Suggestion Chips
                <div class="chip-row mb-sm">
                    {move || chips.get().into_iter().map(|ch| {
                        let c_click = ch.clone();
                        view! {
                            <button
                                type="button"
                                class="filter-chip"
                                on:click=move |_| send_text(c_click.clone())
                            >
                                {ch}
                            </button>
                        }
                    }).collect_view()}
                </div>

                // Composer
                <form
                    class="row gap-xs"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        send_text(input.get());
                    }
                >
                    <input
                        type="text"
                        class="b-input b-input-pill"
                        aria-label="Describe a purchase"
                        placeholder="e.g. Should I buy Sony XM5 for RM 1399?"
                        prop:value=move || input.get()
                        on:input=move |ev| input.set(event_target_value(&ev))
                    />
                    <button
                        type="submit"
                        class="btn-accent"
                        aria-label="Send"
                        style="width:44px;padding:0;flex-shrink:0;"
                    >
                        <MatIcon name="arrow_upward" size=20 />
                    </button>
                </form>
            </div>
        </div>
    }
}

/// Confirmation sheet for iOS Shortcut or pasted bank SMS detections.
#[component]
pub fn ShortcutTransactionSheet(
    parsed: ParsedQuickLog,
    raw_text: String,
    source_label: String,
) -> impl IntoView {
    let ctx = use_app_ctx();
    let title = RwSignal::new(parsed.title.clone());
    let amount_str = RwSignal::new(format!("{:.2}", parsed.amount));
    let cat_id = RwSignal::new(parsed.category_id.clone());
    let bank_id = RwSignal::new(parsed.bank_account_id.clone().unwrap_or_else(|| {
        ctx.finance.with_untracked(|s| {
            s.bank_accounts
                .first()
                .map(|b| b.id.clone())
                .unwrap_or_else(|| "mb_1".into())
        })
    }));
    let tx_type = parsed.tx_type;
    let src_save = source_label.clone();

    let on_save = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        let amt: f64 = amount_str.get().trim().parse().unwrap_or(0.0);
        if amt <= 0.0 {
            ctx.toast_error("Enter a valid amount.");
            return;
        }
        let tx = TransactionItem {
            id: format!("tx_shortcut_{}", now_epoch_millis()),
            title: title.get().trim().to_string(),
            amount: amt,
            tx_type,
            category_id: cat_id.get(),
            date: now_local(),
            bank_account_id: bank_id.get(),
            note: Some(format!("Detected via {}", src_save)),
            is_transfer: false,
        };
        let mut bank_upd = None;
        ctx.finance.update(|s| {
            bank_upd = s.add_transaction(tx.clone(), true);
        });
        ctx.sync_tx_upsert(tx);
        if let Some((bid, bal)) = bank_upd {
            ctx.sync_bank_balance(bid, bal);
        }
        ctx.toast_success("Transaction saved.");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Confirm detected transaction"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="sheet-grabber"></div>
                <form on:submit=on_save>
                    <span class="b-pill b-pill--accent mb-xs">
                        <MatIcon name="bolt" size=14 />
                        <span>{source_label}</span>
                    </span>
                    <h2 class="mb-sm" style="font-size:var(--text-xl);font-weight:700;">
                        "Transaction detected"
                    </h2>
                    <div class="b-well mono text-sec mb-sm" style="font-size:var(--text-xs);">
                        {raw_text}
                    </div>
                    <div class="grid-2 mb-sm">
                        <div>
                            <label class="b-field-label">"Merchant"</label>
                            <input
                                type="text"
                                class="b-input"
                                prop:value=move || title.get()
                                on:input=move |ev| title.set(event_target_value(&ev))
                            />
                        </div>
                        <div>
                            <label class="b-field-label">"Amount"</label>
                            <input
                                type="number"
                                step="0.01"
                                class="b-input"
                                prop:value=move || amount_str.get()
                                on:input=move |ev| amount_str.set(event_target_value(&ev))
                            />
                        </div>
                    </div>
                    <div class="mb-md">
                        <label class="b-field-label">"Category"</label>
                        <select
                            class="b-select"
                            prop:value=move || cat_id.get()
                            on:change=move |ev| cat_id.set(event_target_value(&ev))
                        >
                            {ctx.finance.with(|s| s.categories.clone()).into_iter().map(|c| {
                                view! { <option value=c.id>{c.name}</option> }
                            }).collect_view()}
                        </select>
                    </div>
                    <div class="grid-2">
                        <button type="button" class="btn-secondary" on:click=move |_| ctx.close_modal()>
                            "Dismiss"
                        </button>
                        <button type="submit" class="btn-accent">
                            "Save transaction"
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
