use crate::components::ui::{BluppEmptyState, FormattedText, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_core::*;
use blupp_services::GeminiClient;
use leptos::prelude::*;

#[derive(Clone)]
struct KamaliaMsg {
    is_user: bool,
    text: String,
    chips: Vec<String>,
    item: Option<String>,
    price: Option<f64>,
}

/// Kamalia Cat Professor Spending Check Chat + 30-Day Cooldown Wishlist (`fomo_screen.dart`).
#[component]
pub fn FomoScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let show_wishlist = RwSignal::new(false);
    let init_bal = ctx
        .finance
        .with_untracked(|s| s.format_currency(s.spending_balance_left()));

    let messages = RwSignal::new(vec![KamaliaMsg {
        is_user: false,
        text: format!(
            "Hi, I'm Kamalia. Take a deep breath—you're in a safe space here.\n\nYou have {} left in your budget this month. Whenever you're tempted to buy something, or if you're just feeling stressed, overwhelmed, or want to talk through what's on your mind, I'm here to listen.",
            init_bal
        ),
        chips: vec![
            "Coffee RM18".into(),
            "I'm feeling stressed today".into(),
            "Should I buy RM480 shoes?".into(),
        ],
        item: None,
        price: None,
    }]);
    let input = RwSignal::new(String::new());
    let is_typing = RwSignal::new(false);

    let record_saved = move |item: String, price: f64, choice_label: String| {
        let mut wish = None;
        let saved_fmt = ctx.finance.with_untracked(|s| s.format_currency(price));
        ctx.finance.update(|s| {
            wish = Some(s.record_fomo_avoidance(
                format!("{} ({})", item, choice_label),
                price,
                "shopping".into(),
                "Saved with Kamalia".into(),
                choice_label.clone(),
            ));
        });
        if let Some(w) = wish {
            ctx.sync_wish_upsert(w);
        }
        messages.update(|list| {
            list.push(KamaliaMsg {
                is_user: false,
                text: format!(
                    "Proud of you! You just protected **{}** by choosing *{}*. That money stays right inside your net worth.",
                    saved_fmt, choice_label
                ),
                chips: vec![],
                item: None,
                price: None,
            });
        });
        ctx.toast_success(format!("Saved {} from impulse spending!", saved_fmt));
    };

    let add_cooldown = move |item: String, price: f64| {
        let mut wish = None;
        let fmt = ctx.finance.with_untracked(|s| s.format_currency(price));
        ctx.finance.update(|s| {
            wish = Some(s.add_to_wishlist(
                item.clone(),
                price,
                "shopping".into(),
                "30-Day Wait with Kamalia".into(),
                "Cool-down period".into(),
            ));
        });
        if let Some(w) = wish {
            ctx.sync_wish_upsert(w);
        }
        messages.update(|list| {
            list.push(KamaliaMsg {
                is_user: false,
                text: format!(
                    "Smart pause. I parked **{}** ({}) on your 30-day cooldown wishlist. If you still want it next month, we'll revisit it together.",
                    item, fmt
                ),
                chips: vec![],
                item: None,
                price: None,
            });
        });
        ctx.toast_success("Added to 30-Day Cooldown Wishlist!");
    };

    let send_msg = move |raw: String| {
        let trimmed = raw.trim().to_string();
        if trimmed.is_empty() || is_typing.get() {
            return;
        }
        messages.update(|m| {
            m.push(KamaliaMsg {
                is_user: true,
                text: trimmed.clone(),
                chips: vec![],
                item: None,
                price: None,
            });
        });
        input.set(String::new());
        is_typing.set(true);

        let history: Vec<ChatHistoryTurn> = messages
            .get_untracked()
            .into_iter()
            .map(|m| ChatHistoryTurn {
                is_user: m.is_user,
                text: m.text,
            })
            .collect();
        let state_snap = ctx.finance.get_untracked();

        #[cfg(target_arch = "wasm32")]
        wasm_bindgen_futures::spawn_local(async move {
            let resp = GeminiClient::generate_devils_advocate_chat(
                &trimmed,
                &state_snap,
                None,
                None,
                &history,
                true,
            )
            .await;
            let price = if resp.current_price > 0.0 { Some(resp.current_price) } else { None };
            let chips = if resp.suggested_chips.is_empty() {
                vec![
                    "Wait 7 days first".into(),
                    "Find a 50% cheaper alternative".into(),
                    format!("Invest {} instead", state_snap.format_currency(resp.current_price)),
                ]
            } else {
                resp.suggested_chips
            };
            messages.update(|list| {
                list.push(KamaliaMsg {
                    is_user: false,
                    text: resp.text,
                    chips,
                    item: Some(resp.current_item),
                    price,
                });
            });
            is_typing.set(false);
        });
        #[cfg(not(target_arch = "wasm32"))]
        {
            let resp = AiDevilsAdvocateEngine::generate_response(&trimmed, &state_snap, None, None);
            messages.update(|list| {
                list.push(KamaliaMsg {
                    is_user: false,
                    text: resp.text,
                    chips: resp.suggested_chips,
                    item: Some(resp.current_item),
                    price: Some(resp.current_price),
                });
            });
            is_typing.set(false);
            let _ = history;
        }
    };

    view! {
        <div class="blupp-page-narrow col" style="min-height:100vh;padding-bottom:96px;">
            // Header
            <div class="row-between mb-14">
                <div class="row gap-10">
                    <button class="btn-icon" on:click=move |_| ctx.close_overlay()>
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <div class="kamalia-avatar-wrap" style="width:38px;height:38px;">
                        <img src="/assets/images/ai_advisor_cat.jpg" alt="Kamalia" class="kamalia-avatar-img" />
                    </div>
                    <div>
                        <div style="font-size:17px;font-weight:800;">"Kamalia"</div>
                        <div class="text-muted" style="font-size:11.5px;">"Cat Professor · Spending Check"</div>
                    </div>
                </div>
                <div class="row gap-8">
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiDevilsAdvocate {
                            initial_item: None,
                            initial_price: None,
                        })
                    >
                        "Roast Mode"
                    </button>
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| show_wishlist.update(|v| *v = !*v)
                    >
                        {move || if show_wishlist.get() { "Back to Chat" } else { "Wishlist" }}
                    </button>
                    <button
                        class="b-pill"
                        style="background:var(--accent-tint);color:var(--accent-ink);border:1px solid var(--accent-border);"
                        on:click=move |_| ctx.open_modal(ActiveModal::GeminiApiKey)
                    >
                        <MatIcon name="auto_awesome" size=13 />
                        {move || {
                            let _v = ctx.gemini_version.get();
                            if GeminiClient::has_api_key() { "Gemini AI" } else { "AI Key" }
                        }}
                    </button>
                </div>
            </div>

            {move || if show_wishlist.get() {
                let s = ctx.finance.get();
                view! {
                    <div class="col gap-12">
                        <div class="b-card-hero">
                            <div class="text-muted" style="font-size:11px;font-weight:800;letter-spacing:0.06em;">"TOTAL FOMO SAVED"</div>
                            <div class="serif-num text-accent mt-6" style="font-size:32px;">{s.format_currency(s.total_fomo_saved)}</div>
                            <div class="text-sec mt-6" style="font-size:12px;">"Impulse buys paused or avoided with Kamalia"</div>
                        </div>

                        <div class="b-section-header mt-8">
                            <h2 class="b-section-title">"30-Day Cooldown Wishlist"</h2>
                        </div>
                        {if s.fomo_wishlist.is_empty() {
                            view! {
                                <BluppEmptyState
                                    icon="shield"
                                    title="Wishlist is clear"
                                    description="Ask Kamalia before buying an impulse item to park it in a 30-day cooldown."
                                />
                            }.into_any()
                        } else {
                            view! {
                                <div class="col gap-10">
                                    {s.fomo_wishlist.clone().into_iter().map(|w| {
                                        let wid = w.id.clone();
                                        let cost = s.format_currency(w.cost);
                                        view! {
                                            <div class="b-card row-between gap-10" style="padding:14px;">
                                                <div style="flex:1;min-width:0;">
                                                    <div class="row gap-8 mb-6">
                                                        <span style="font-weight:700;">{w.title}</span>
                                                        <span
                                                            class="b-pill"
                                                            style=if w.avoided {
                                                                "background:rgba(16,185,129,0.16);color:var(--emerald);"
                                                            } else {
                                                                "background:rgba(240,162,75,0.16);color:var(--warning);"
                                                            }
                                                        >
                                                            {if w.avoided { "Avoided" } else { "30-Day Wait" }}
                                                        </span>
                                                    </div>
                                                    <div class="text-sec" style="font-size:12px;">{w.ai_verdict}</div>
                                                    <div class="text-muted" style="font-size:11.5px;margin-top:2px;">{w.ai_reason}</div>
                                                </div>
                                                <div class="col" style="align-items:flex-end;gap:8px;">
                                                    <span class="serif-num" style="font-size:16px;color:var(--accent-ink);">{cost}</span>
                                                    <button class="text-expense" on:click=move |_| {
                                                        ctx.finance.update(|st| { st.delete_wishlist_item(&wid); });
                                                        ctx.sync_wish_delete(wid.clone());
                                                        ctx.toast_info("Wishlist item removed.");
                                                    }>
                                                        <MatIcon name="delete_outline" size=18 />
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}
                    </div>
                }.into_any()
            } else {
                view! {
                    <div class="col" style="flex:1;gap:14px;">
                        <div class="col gap-12" style="flex:1;">
                            {move || messages.get().into_iter().map(|msg| {
                                if msg.is_user {
                                    view! { <div class="chat-bubble-user">{msg.text}</div> }.into_any()
                                } else {
                                    let has_item = msg.item.is_some() && msg.price.unwrap_or(0.0) > 0.0;
                                    let it_save = msg.item.clone().unwrap_or_default();
                                    let it_wait = msg.item.clone().unwrap_or_default();
                                    let pr = msg.price.unwrap_or(0.0);
                                    view! {
                                        <div class="row gap-10" style="align-items:flex-start;">
                                            <div class="kamalia-avatar-wrap" style="width:30px;height:30px;margin-top:2px;">
                                                <img src="/assets/images/ai_advisor_cat.jpg" alt="Kamalia" class="kamalia-avatar-img" />
                                            </div>
                                            <div class="col gap-8" style="flex:1;min-width:0;">
                                                <div class="chat-bubble-ai">
                                                    <FormattedText text=msg.text />
                                                </div>
                                                {(!msg.chips.is_empty()).then(|| {
                                                    let item_c = msg.item.clone();
                                                    view! {
                                                        <div class="wrap gap-6">
                                                            {msg.chips.into_iter().map(|ch| {
                                                                let ch_click = ch.clone();
                                                                let ic = item_c.clone();
                                                                view! {
                                                                    <button
                                                                        class="btn-secondary btn-sm btn-pill"
                                                                        style="border-color:var(--accent-border);"
                                                                        on:click=move |_| {
                                                                            if has_item {
                                                                                record_saved(ic.clone().unwrap_or_else(|| "Purchase".into()), pr, ch_click.clone());
                                                                            } else {
                                                                                send_msg(ch_click.clone());
                                                                            }
                                                                        }
                                                                    >
                                                                        {ch}
                                                                    </button>
                                                                }
                                                            }).collect_view()}
                                                        </div>
                                                    }
                                                })}
                                                {has_item.then(|| view! {
                                                    <div class="row gap-8">
                                                        <button
                                                            class="btn-accent btn-sm btn-pill"
                                                            on:click=move |_| record_saved(it_save.clone(), pr, "Resisted".into())
                                                        >
                                                            "Resist & Save"
                                                        </button>
                                                        <button
                                                            class="btn-secondary btn-sm btn-pill"
                                                            on:click=move |_| add_cooldown(it_wait.clone(), pr)
                                                        >
                                                            "30-Day Wait"
                                                        </button>
                                                    </div>
                                                })}
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                            }).collect_view()}

                            <Show when=move || is_typing.get()>
                                <div class="row gap-10">
                                    <div class="kamalia-avatar-wrap" style="width:30px;height:30px;">
                                        <img src="/assets/images/ai_advisor_cat.jpg" alt="Kamalia" class="kamalia-avatar-img" />
                                    </div>
                                    <div class="chat-bubble-ai text-muted" style="font-style:italic;">
                                        "Kamalia is calculating..."
                                    </div>
                                </div>
                            </Show>
                        </div>

                        // Bottom Composer Bar
                        <form
                            class="row gap-8"
                            style="position:sticky;bottom:14px;background:var(--bg);padding:10px 0;border-top:1px solid var(--border-soft);"
                            on:submit=move |ev| {
                                ev.prevent_default();
                                send_msg(input.get());
                            }
                        >
                            <input
                                type="text"
                                class="b-input b-input-pill"
                                placeholder="Ask Kamalia (e.g. AirPods 799)..."
                                prop:value=move || input.get()
                                on:input=move |ev| input.set(event_target_value(&ev))
                            />
                            <button
                                type="submit"
                                class="btn-icon"
                                style="width:44px;height:44px;background:var(--accent);color:var(--ink);"
                            >
                                <MatIcon name="arrow_upward" size=20 />
                            </button>
                        </form>
                    </div>
                }.into_any()
            }}
        </div>
    }
}
