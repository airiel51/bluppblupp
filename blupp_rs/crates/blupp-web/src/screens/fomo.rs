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

/// Kamalia Spending Check Chat and 30-Day Cooldown Wishlist.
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
            "Hi, I'm Kamalia. You have {} left in your monthly budget.\n\nTell me what you are thinking of buying and we will look at how it fits this month before you check out.",
            init_bal
        ),
        chips: vec![
            "Coffee RM18".into(),
            "Feeling tempted to shop".into(),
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
                    "Nice call. You kept **{}** in your account by choosing *{}*.",
                    saved_fmt, choice_label
                ),
                chips: vec![],
                item: None,
                price: None,
            });
        });
        ctx.toast_success(format!("Saved {} from impulse spending.", saved_fmt));
    };

    let add_cooldown = move |item: String, price: f64| {
        let mut wish = None;
        let fmt = ctx.finance.with_untracked(|s| s.format_currency(price));
        ctx.finance.update(|s| {
            wish = Some(s.add_to_wishlist(
                item.clone(),
                price,
                "shopping".into(),
                "30-day wait with Kamalia".into(),
                "Cooldown period".into(),
            ));
        });
        if let Some(w) = wish {
            ctx.sync_wish_upsert(w);
        }
        messages.update(|list| {
            list.push(KamaliaMsg {
                is_user: false,
                text: format!(
                    "Parked **{}** ({}) on your 30-day wishlist. Revisit it next month if you still want it.",
                    item, fmt
                ),
                chips: vec![],
                item: None,
                price: None,
            });
        });
        ctx.toast_success("Added to 30-day wishlist.");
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
            let price = if resp.current_price > 0.0 {
                Some(resp.current_price)
            } else {
                None
            };
            let chips = if resp.suggested_chips.is_empty() {
                vec![
                    "Wait 7 days first".into(),
                    "Look for a cheaper alternative".into(),
                    format!("Save {} instead", state_snap.format_currency(resp.current_price)),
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
        <div class="blupp-page-narrow col" style="min-height:100dvh;padding-bottom:96px;">
            // Header
            <div class="row-between gap-sm mb-md" style="flex-wrap:wrap;">
                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Back"
                        on:click=move |_| ctx.close_overlay()
                    >
                        <MatIcon name="arrow_back" size=20 />
                    </button>
                    <div class="kamalia-avatar-wrap" style="width:40px;height:40px;">
                        <img src="/assets/images/ai_advisor_cat.jpg" alt="Kamalia" class="kamalia-avatar-img" />
                    </div>
                    <div>
                        <h1 style="font-size:var(--text-lg);font-weight:700;">"Kamalia"</h1>
                        <div class="text-muted" style="font-size:var(--text-xs);">"Spending check advisor"</div>
                    </div>
                </div>
                <div class="row gap-xs">
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| ctx.open_modal(ActiveModal::AiDevilsAdvocate {
                            initial_item: None,
                            initial_price: None,
                        })
                    >
                        "Roast mode"
                    </button>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| show_wishlist.update(|v| *v = !*v)
                    >
                        {move || if show_wishlist.get() { "Back to chat" } else { "Wishlist" }}
                    </button>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| ctx.open_modal(ActiveModal::GeminiApiKey)
                    >
                        <MatIcon name="auto_awesome" size=15 color="var(--color-accent-text)" />
                        <span>
                            {move || {
                                let _v = ctx.gemini_version.get();
                                if GeminiClient::has_api_key() { "Gemini" } else { "AI key" }
                            }}
                        </span>
                    </button>
                </div>
            </div>

            {move || if show_wishlist.get() {
                ctx.finance.with(|s| view! {
                    <div class="col gap-md">
                        <div class="b-card-hero">
                            <div class="text-muted" style="font-size:var(--text-xs);font-weight:600;">"Total avoided"</div>
                            <div class="serif-num text-accent mt-xs" style="font-size:32px;">
                                {s.format_currency(s.total_fomo_saved)}
                            </div>
                            <p class="text-sec mt-xs" style="font-size:var(--text-sm);">
                                "Impulse purchases paused or skipped."
                            </p>
                        </div>

                        <div class="b-section-header mt-xs">
                            <h2 class="b-section-title">"30-day wishlist"</h2>
                        </div>
                        {if s.fomo_wishlist.is_empty() {
                            view! {
                                <BluppEmptyState
                                    icon="shield"
                                    title="Wishlist is clear"
                                    description="Check a purchase with Kamalia to park it on a 30-day cooldown."
                                />
                            }.into_any()
                        } else {
                            view! {
                                <div class="ios-group">
                                    {s.fomo_wishlist.iter().cloned().map(|w| {
                                        let wid = w.id.clone();
                                        let cost = s.format_currency(w.cost);
                                        view! {
                                            <div class="ios-row" style="align-items:flex-start;">
                                                <div class="flex-1 min-w-0">
                                                    <div class="row gap-xs wrap mb-xs">
                                                        <span class="ios-row-title">{w.title}</span>
                                                        <span class=if w.avoided { "b-pill b-pill--positive" } else { "b-pill b-pill--warning" }>
                                                            {if w.avoided { "Avoided" } else { "30-day wait" }}
                                                        </span>
                                                    </div>
                                                    <div class="text-sec" style="font-size:var(--text-sm);">{w.ai_verdict}</div>
                                                    <div class="text-muted mt-xs" style="font-size:var(--text-xs);">{w.ai_reason}</div>
                                                </div>
                                                <div class="col gap-xs" style="align-items:flex-end;flex-shrink:0;">
                                                    <span class="serif-num text-accent" style="font-size:var(--text-base);">{cost}</span>
                                                    <button
                                                        type="button"
                                                        class="btn-icon"
                                                        aria-label="Remove wishlist item"
                                                        on:click=move |_| {
                                                            ctx.finance.update(|st| { st.delete_wishlist_item(&wid); });
                                                            ctx.sync_wish_delete(wid.clone());
                                                            ctx.toast_info("Wishlist item removed.");
                                                        }
                                                    >
                                                        <MatIcon name="delete_outline" size=18 color="var(--color-expense)" />
                                                    </button>
                                                </div>
                                            </div>
                                        }
                                    }).collect_view()}
                                </div>
                            }.into_any()
                        }}
                    </div>
                }).into_any()
            } else {
                view! {
                    <div class="col gap-md flex-1">
                        <div class="col gap-sm flex-1">
                            {move || messages.get().into_iter().map(|msg| {
                                if msg.is_user {
                                    view! { <div class="chat-bubble-user">{msg.text}</div> }.into_any()
                                } else {
                                    let has_item = msg.item.is_some() && msg.price.unwrap_or(0.0) > 0.0;
                                    let it_save = msg.item.clone().unwrap_or_default();
                                    let it_wait = msg.item.clone().unwrap_or_default();
                                    let pr = msg.price.unwrap_or(0.0);
                                    view! {
                                        <div class="row gap-xs" style="align-items:flex-start;">
                                            <div class="kamalia-avatar-wrap" style="width:32px;height:32px;margin-top:2px;">
                                                <img src="/assets/images/ai_advisor_cat.jpg" alt="Kamalia" class="kamalia-avatar-img" />
                                            </div>
                                            <div class="col gap-xs flex-1 min-w-0">
                                                <div class="chat-bubble-ai">
                                                    <FormattedText text=msg.text />
                                                </div>
                                                {(!msg.chips.is_empty()).then(|| {
                                                    let item_c = msg.item.clone();
                                                    view! {
                                                        <div class="wrap gap-xs">
                                                            {msg.chips.into_iter().map(|ch| {
                                                                let ch_click = ch.clone();
                                                                let ic = item_c.clone();
                                                                view! {
                                                                    <button
                                                                        type="button"
                                                                        class="filter-chip"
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
                                                    <div class="row gap-xs">
                                                        <button
                                                            type="button"
                                                            class="btn-accent btn-sm"
                                                            on:click=move |_| record_saved(it_save.clone(), pr, "Skipped purchase".into())
                                                        >
                                                            "Skip and save"
                                                        </button>
                                                        <button
                                                            type="button"
                                                            class="btn-secondary btn-sm"
                                                            on:click=move |_| add_cooldown(it_wait.clone(), pr)
                                                        >
                                                            "30-day wait"
                                                        </button>
                                                    </div>
                                                })}
                                            </div>
                                        </div>
                                    }.into_any()
                                }
                            }).collect_view()}

                            <Show when=move || is_typing.get()>
                                <div class="row gap-xs">
                                    <div class="kamalia-avatar-wrap" style="width:32px;height:32px;">
                                        <img src="/assets/images/ai_advisor_cat.jpg" alt="Kamalia" class="kamalia-avatar-img" />
                                    </div>
                                    <div class="chat-bubble-ai text-muted">
                                        "Checking your budget..."
                                    </div>
                                </div>
                            </Show>
                        </div>

                        // Bottom Composer Bar
                        <form
                            class="row gap-xs"
                            style="position:sticky;bottom:var(--space-md);background:var(--color-paper);padding:var(--space-xs) 0;border-top:1px solid var(--color-rule-soft);"
                            on:submit=move |ev| {
                                ev.prevent_default();
                                send_msg(input.get());
                            }
                        >
                            <input
                                type="text"
                                class="b-input b-input-pill"
                                aria-label="Message Kamalia"
                                placeholder="Ask Kamalia (e.g. AirPods 799)"
                                prop:value=move || input.get()
                                on:input=move |ev| input.set(event_target_value(&ev))
                            />
                            <button
                                type="submit"
                                class="btn-accent"
                                aria-label="Send message"
                                style="width:44px;padding:0;flex-shrink:0;"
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
