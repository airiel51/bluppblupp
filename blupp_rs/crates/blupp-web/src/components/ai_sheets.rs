use crate::components::ui::{FormattedText, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_core::*;
use blupp_services::*;
use leptos::prelude::*;

/// Natural Language & Voice Quick-Log Sheet (`ai_quick_log_sheet.dart`).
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
            ctx.finance
                .with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into()))
        });
        let tx = TransactionItem {
            id: format!("tx_nlp_{}", now_epoch_millis()),
            title: p.title,
            amount: p.amount,
            tx_type: p.tx_type,
            category_id: p.category_id,
            date: p.date,
            bank_account_id: bank_id,
            note: Some("AI Natural Language Log".into()),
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
        ctx.toast_success("Quick-Log transaction saved!");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-12">
                    <div>
                        <span class="b-pill" style="background:rgba(16,185,129,0.16);color:var(--emerald);">
                            <MatIcon name="bolt" size=13 />"NLP ENGINE"
                        </span>
                        <div style="font-size:20px;font-weight:800;margin-top:6px;">"AI Quick-Log"</div>
                    </div>
                    <div class="row gap-8">
                        <button
                            class="btn-secondary btn-sm btn-pill"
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
                        <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=18 />
                        </button>
                    </div>
                </div>

                // Input + Voice Button
                <div class="row gap-10 mb-12" style="align-items:flex-start;">
                    <textarea
                        rows="3"
                        class="b-textarea"
                        placeholder="Type or speak naturally: e.g. 'Spent RM 24.50 on Starbucks using CIMB yesterday'"
                        prop:value=move || prompt.get()
                        on:input=move |ev| prompt.set(event_target_value(&ev))
                    ></textarea>
                    <button
                        type="button"
                        class="btn-icon"
                        style=move || if is_listening.get() {
                            "width:48px;height:48px;background:var(--expense);color:#fff;box-shadow:0 0 18px rgba(224,102,82,0.5);"
                        } else {
                            "width:48px;height:48px;background:var(--accent-tint);color:var(--accent-ink);"
                        }
                        title="Voice input (en-MY)"
                        on:click=toggle_voice
                    >
                        <MatIcon name=if is_listening.get() { "mic_off" } else { "mic" } size=22 />
                    </button>
                </div>

                // Live NLP Extraction Card
                {move || parsed.get().map(|p| {
                    let s = ctx.finance.get();
                    let cat = s.get_category_by_id(&p.category_id);
                    let bank_name = p
                        .bank_account_id
                        .as_deref()
                        .and_then(|id| s.get_bank_by_id(id))
                        .map(|b| b.name.clone())
                        .unwrap_or_else(|| "Default Wallet".into());
                    let is_inc = p.tx_type == TransactionType::Income;
                    view! {
                        <div class="b-card mb-12" style="border-color:rgba(16,185,129,0.4);">
                            <div class="row-between mb-10">
                                <span
                                    class="b-pill"
                                    style=if is_inc {
                                        "background:rgba(16,185,129,0.18);color:var(--emerald);"
                                    } else {
                                        "background:rgba(224,102,82,0.18);color:var(--expense);"
                                    }
                                >
                                    {if is_inc { "+ INCOME" } else { "- EXPENSE" }}
                                </span>
                                <span class="text-muted" style="font-size:11.5px;">
                                    {format!("{:.0}% confidence", p.confidence * 100.0)}
                                </span>
                            </div>
                            <div class="grid-2">
                                <div>
                                    <div class="text-muted" style="font-size:11px;">"Amount"</div>
                                    <div class="serif-num" style="font-size:20px;">{s.format_currency(p.amount)}</div>
                                </div>
                                <div>
                                    <div class="text-muted" style="font-size:11px;">"Title"</div>
                                    <div style="font-weight:700;">{p.title}</div>
                                </div>
                                <div>
                                    <div class="text-muted" style="font-size:11px;">"Category"</div>
                                    <div style="font-weight:600;">{cat.name}</div>
                                </div>
                                <div>
                                    <div class="text-muted" style="font-size:11px;">"Bank Account"</div>
                                    <div style="font-weight:600;">{bank_name}</div>
                                </div>
                            </div>
                            <button class="btn-accent w-full btn-pill mt-12" on:click=confirm_log>
                                <MatIcon name="check" size=18 />
                                "Confirm & Log"
                            </button>
                        </div>
                    }
                })}

                // Malaysian 1-Tap Presets
                <div class="text-muted mb-8" style="font-size:11.5px;font-weight:700;">"QUICK PRESETS"</div>
                <div class="wrap gap-6 mb-16">
                    {presets.into_iter().map(|chip| view! {
                        <button
                            class="btn-secondary btn-sm btn-pill"
                            on:click=move |_| prompt.set(chip.to_string())
                        >
                            {chip}
                        </button>
                    }).collect_view()}
                </div>

                <div class="b-card row-between" style="padding:12px 14px;">
                    <div class="row gap-10">
                        <MatIcon name="document_scanner" size=20 color="var(--transfer)" />
                        <div>
                            <div style="font-size:13px;font-weight:700;">"Have a receipt or DuitNow QR?"</div>
                            <div class="text-muted" style="font-size:11.5px;">"Scan it directly with Vision AI."</div>
                        </div>
                    </div>
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiReceiptScanner)
                    >
                        "Scan QR"
                    </button>
                </div>
            </div>
        </div>
    }
}

/// AI Vision Receipt & DuitNow QR Scanner Sheet (`ai_receipt_scanner_sheet.dart`).
#[component]
pub fn AiReceiptScannerSheet() -> impl IntoView {
    let ctx = use_app_ctx();
    let is_scanning = RwSignal::new(false);
    let result = RwSignal::new(Option::<ScannedReceiptResult>::None);
    let merchant = RwSignal::new(String::new());
    let amount_str = RwSignal::new(String::new());
    let cat_id = RwSignal::new("food".to_string());
    let bank_id = RwSignal::new(
        ctx.finance
            .with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into())),
    );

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
                    gloo_timers::future::TimeoutFuture::new(900).await;
                    let scanned = ctx.finance.with_untracked(|s| {
                        AiReceiptScannerService::analyze_filename(&fname, is_camera, Some(data_url), s)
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
            .unwrap_or_else(|| "Receipt Scan".into());
        let tx = TransactionItem {
            id: format!("tx_scan_{}", now_epoch_millis()),
            title,
            amount: amt,
            tx_type: TransactionType::Expense,
            category_id: cat_id.get(),
            date: now_local(),
            bank_account_id: bank_id.get(),
            note: Some(format!("AI Vision Scan: {}", r_type)),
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
        ctx.toast_success("Scanned receipt logged!");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-12">
                    <div>
                        <span class="b-pill" style="background:rgba(56,189,248,0.16);color:var(--transfer);">
                            <MatIcon name="document_scanner" size=13 />"VISION AI"
                        </span>
                        <div style="font-size:20px;font-weight:800;margin-top:6px;">"Scan Receipt or DuitNow QR"</div>
                    </div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                {move || if is_scanning.get() {
                    view! {
                        <div class="col" style="align-items:center;padding:38px 16px;gap:14px;">
                            <div class="splash-aura" style="width:92px;height:92px;">
                                <MatIcon name="document_scanner" size=34 color="var(--transfer)" />
                            </div>
                            <div style="font-size:15px;font-weight:700;">"Analyzing Receipt Neural Vectors..."</div>
                            <div class="text-muted" style="font-size:12.5px;">"Extracting merchant, SST, and line items"</div>
                        </div>
                    }.into_any()
                } else if let Some(res) = result.get() {
                    let s = ctx.finance.get();
                    let exp_cats: Vec<_> = s.categories.iter().filter(|c| c.tx_type == TransactionType::Expense).cloned().collect();
                    let banks = s.bank_accounts.clone();
                    view! {
                        <div class="col gap-12">
                            <div class="row-between">
                                <span class="b-pill" style="background:rgba(16,185,129,0.16);color:var(--emerald);">
                                    {format!("{:.1}% Confidence · {}", res.confidence * 100.0, res.receipt_type)}
                                </span>
                                <button class="text-accent" style="font-size:12.5px;font-weight:700;" on:click=move |_| result.set(None)>
                                    "Scan Another"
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
                                <label class="b-field-label">"Grand Total"</label>
                                <input
                                    type="number"
                                    step="0.01"
                                    class="b-input serif-num"
                                    style="font-size:22px;color:var(--transfer);"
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
                                    <label class="b-field-label">"Paid From"</label>
                                    <select
                                        class="b-select"
                                        prop:value=move || bank_id.get()
                                        on:change=move |ev| bank_id.set(event_target_value(&ev))
                                    >
                                        {banks.into_iter().map(|b| view! { <option value=b.id>{b.name}</option> }).collect_view()}
                                    </select>
                                </div>
                            })}
                            <div class="b-card" style="padding:12px 14px;background:var(--surface-light);">
                                <div class="text-muted mb-8" style="font-size:11px;font-weight:700;">"EXTRACTED LINE ITEMS"</div>
                                {res.line_items.into_iter().map(|line| view! {
                                    <div style="font-size:12.5px;margin-bottom:4px;">{format!("• {}", line)}</div>
                                }).collect_view()}
                            </div>
                            <button class="btn-accent w-full btn-pill" on:click=save_scanned>
                                "Log This Expense Now"
                            </button>
                        </div>
                    }.into_any()
                } else {
                    let presets = ctx.finance.with(|s| AiReceiptScannerService::get_demo_presets(s));
                    view! {
                        <div>
                            <div class="grid-2 mb-16">
                                <button
                                    class="b-card b-card-interactive col"
                                    style="align-items:center;gap:8px;padding:22px 14px;border-color:rgba(56,189,248,0.4);"
                                    on:click=move |_| trigger_pick(true)
                                >
                                    <MatIcon name="photo_camera" size=28 color="var(--transfer)" />
                                    <span style="font-weight:700;">"Camera"</span>
                                    <span class="text-muted" style="font-size:11.5px;">"Snap paper receipt"</span>
                                </button>
                                <button
                                    class="b-card b-card-interactive col"
                                    style="align-items:center;gap:8px;padding:22px 14px;border-color:rgba(200,120,96,0.4);"
                                    on:click=move |_| trigger_pick(false)
                                >
                                    <MatIcon name="photo_library" size=28 color="var(--accent-rose)" />
                                    <span style="font-weight:700;">"Photos / Gallery"</span>
                                    <span class="text-muted" style="font-size:11.5px;">"Upload DuitNow QR"</span>
                                </button>
                            </div>
                            <div class="text-muted mb-8" style="font-size:11.5px;font-weight:700;">
                                "INSTANT MALAYSIAN PRESETS (TRY WITH 1-TAP)"
                            </div>
                            <div class="col gap-8">
                                {presets.into_iter().map(|p| {
                                    let p_clone = p.clone();
                                    let amt = ctx.finance.with(|s| s.format_currency(p.total_amount));
                                    view! {
                                        <div
                                            class="b-card b-card-interactive row-between"
                                            style="padding:12px 14px;"
                                            on:click=move |_| load_result(p_clone.clone())
                                        >
                                            <div>
                                                <div style="font-size:13.5px;font-weight:700;">{p.merchant_name}</div>
                                                <div class="text-muted" style="font-size:11.5px;">{p.receipt_type}</div>
                                            </div>
                                            <span class="serif-num" style="font-size:15px;color:var(--accent-ink);">{amt}</span>
                                        </div>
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

/// Conversational Anti-FOMO Devil's Advocate Sheet (`ai_devils_advocate_sheet.dart`).
#[component]
pub fn AiDevilsAdvocateSheet(
    initial_item: Option<String>,
    initial_price: Option<f64>,
) -> impl IntoView {
    let ctx = use_app_ctx();
    let messages = RwSignal::new(vec![(
        false,
        "Tell me what you're tempted to buy and how much it costs—I'll run the cold math against your live budget.".to_string(),
        Option::<DevilsAdvocateCardData>::None,
    )]);
    let chips = RwSignal::new(vec![
        "Should I buy AirPods RM 799?".to_string(),
        "Sneakers RM 480 on flash sale!".to_string(),
        "New mechanical keyboard RM 350".to_string(),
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
            let item = cur_item.get().unwrap_or_else(|| "Impulse Item".into());
            let price = cur_price.get().unwrap_or(150.0);
            let mut wish = None;
            ctx.finance.update(|s| {
                wish = Some(s.add_to_wishlist(
                    item.clone(),
                    price,
                    "shopping".into(),
                    "FOMO Intercepted: 30-Day Cooling Chamber".into(),
                    "Locked via AI Devil's Advocate".into(),
                ));
            });
            if let Some(w) = wish {
                ctx.sync_wish_upsert(w);
            }
            ctx.toast_success("Locked into 30-Day Cooldown Wishlist!");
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
            <div class="modal-sheet col" style="height:84vh;display:flex;" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <div class="row-between mb-12">
                    <div class="row gap-10">
                        <div class="b-icon-tile" style="width:36px;height:36px;background:rgba(200,120,96,0.18);color:var(--accent-rose);">
                            <MatIcon name="psychology" size=20 />
                        </div>
                        <div>
                            <div style="font-size:16px;font-weight:800;">"AI Devil's Advocate"</div>
                            <span style="font-size:11px;color:var(--accent-rose);font-weight:700;">"ANTI-FOMO INTERROGATION"</span>
                        </div>
                    </div>
                    <div class="row gap-8">
                        <button
                            class="b-pill"
                            style="background:var(--accent-tint);color:var(--accent-ink);"
                            on:click=move |_| ctx.open_modal(ActiveModal::GeminiApiKey)
                        >
                            {move || {
                                let _v = ctx.gemini_version.get();
                                if GeminiClient::has_api_key() { "Gemini AI" } else { "Connect AI" }
                            }}
                        </button>
                        <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                            <MatIcon name="close" size=18 />
                        </button>
                    </div>
                </div>

                <div class="col gap-10" style="flex:1;overflow-y:auto;padding:4px 0 12px;">
                    {move || messages.get().into_iter().map(|(is_user, txt, card)| {
                        if is_user {
                            view! { <div class="chat-bubble-user">{txt}</div> }.into_any()
                        } else {
                            let s = ctx.finance.get();
                            view! {
                                <div class="col gap-8" style="align-items:flex-start;">
                                    <div class="chat-bubble-ai">
                                        <FormattedText text=txt />
                                    </div>
                                    {card.map(|cd| {
                                        let item_c = cd.item.clone();
                                        let price_c = cd.price;
                                        let fv_str = s.format_currency(cd.future_value);
                                        view! {
                                            <div class="b-card" style="width:100%;max-width:360px;padding:12px 14px;border-color:rgba(200,120,96,0.35);">
                                                <div class="text-muted mb-8" style="font-size:10.5px;font-weight:800;letter-spacing:0.06em;">
                                                    "AI REALITY CHECK TELEMETRY"
                                                </div>
                                                <div class="grid-2 mb-10">
                                                    <div>
                                                        <div class="text-muted" style="font-size:11px;">"Work Cost"</div>
                                                        <div style="font-weight:800;">{format!("{} hrs", cd.work_hours)}</div>
                                                    </div>
                                                    <div>
                                                        <div class="text-muted" style="font-size:11px;">"10-Yr Compounding"</div>
                                                        <div style="font-weight:800;color:var(--emerald);">{fv_str}</div>
                                                    </div>
                                                </div>
                                                <button
                                                    class="btn-accent btn-sm w-full btn-pill"
                                                    on:click=move |_| {
                                                        let mut wish = None;
                                                        ctx.finance.update(|st| {
                                                            wish = Some(st.add_to_wishlist(
                                                                item_c.clone(),
                                                                price_c,
                                                                "shopping".into(),
                                                                "FOMO Intercepted: 30-Day Cooling Chamber".into(),
                                                                "Locked from Reality Check".into(),
                                                            ));
                                                        });
                                                        if let Some(w) = wish { ctx.sync_wish_upsert(w); }
                                                        ctx.toast_success("Locked into 30-Day Cooldown!");
                                                        ctx.close_modal();
                                                    }
                                                >
                                                    "Start 30-Day Cooldown"
                                                </button>
                                            </div>
                                        }
                                    })}
                                </div>
                            }.into_any()
                        }
                    }).collect_view()}

                    <Show when=move || is_typing.get()>
                        <div class="chat-bubble-ai text-muted" style="font-style:italic;">
                            "Running cold math..."
                        </div>
                    </Show>
                </div>

                // Suggestion Chips
                <div class="b-segmented mb-10">
                    {move || chips.get().into_iter().map(|ch| {
                        let c_click = ch.clone();
                        view! {
                            <button
                                class="b-seg-btn"
                                on:click=move |_| send_text(c_click.clone())
                            >
                                {ch}
                            </button>
                        }
                    }).collect_view()}
                </div>

                // Composer
                <form
                    class="row gap-8"
                    on:submit=move |ev| {
                        ev.prevent_default();
                        send_text(input.get());
                    }
                >
                    <input
                        type="text"
                        class="b-input b-input-pill"
                        placeholder="e.g. Should I buy Sony XM5 for RM 1399?"
                        prop:value=move || input.get()
                        on:input=move |ev| input.set(event_target_value(&ev))
                    />
                    <button type="submit" class="btn-icon" style="background:var(--accent);color:var(--ink);width:44px;height:44px;">
                        <MatIcon name="arrow_upward" size=20 />
                    </button>
                </form>
            </div>
        </div>
    }
}

/// Confirmation sheet for iOS Shortcut / bank SMS detections (`shortcut_transaction_sheet.dart`).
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
        ctx.finance
            .with_untracked(|s| s.bank_accounts.first().map(|b| b.id.clone()).unwrap_or_else(|| "mb_1".into()))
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
            note: Some(format!("Auto-detected via {}", src_save)),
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
        ctx.toast_success("Shortcut transaction saved!");
        ctx.close_modal();
    };

    view! {
        <div class="modal-overlay" on:click=move |_| ctx.close_modal()>
            <div class="modal-sheet" on:click=|ev| ev.stop_propagation()>
                <div class="sheet-grabber"></div>
                <form on:submit=on_save>
                    <span class="b-pill mb-8" style="background:var(--accent-tint);color:var(--accent-ink);">
                        <MatIcon name="bolt" size=13 />{source_label}
                    </span>
                    <div style="font-size:20px;font-weight:800;margin-bottom:10px;">"Transaction Detected"</div>
                    <div class="b-card mono mb-12" style="padding:10px 12px;font-size:11.5px;background:var(--surface-light);color:var(--text-secondary);">
                        {raw_text}
                    </div>
                    <div class="grid-2 mb-12">
                        <div>
                            <label class="b-field-label">"Merchant / Title"</label>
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
                    <div class="mb-12">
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
                    <div class="grid-2 mt-16">
                        <button type="button" class="btn-secondary btn-pill" on:click=move |_| ctx.close_modal()>
                            "Dismiss"
                        </button>
                        <button type="submit" class="btn-accent btn-pill">
                            "Save Transaction"
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
