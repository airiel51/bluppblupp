use crate::state_ctx::{use_app_ctx, ToastKind};
use blupp_core::*;
use blupp_services::LocalStore;
use leptos::prelude::*;

#[component]
pub fn MatIcon(
    #[prop(into)] name: String,
    #[prop(default = 20)] size: u32,
    #[prop(optional, into)] color: Option<String>,
) -> impl IntoView {
    let style = match color {
        Some(c) => format!("font-size:{}px;color:{};", size, c),
        None => format!("font-size:{}px;", size),
    };
    view! {
        <span class="material-symbols-rounded" style=style aria-hidden="true">{name}</span>
    }
}

/// Editorial serif numeral with muted decimal fractional digits.
#[component]
pub fn AmountText(
    #[prop(into)] formatted: Signal<String>,
    #[prop(default = 34)] size: u32,
    #[prop(optional, into)] color: Option<String>,
) -> impl IntoView {
    let style = match color {
        Some(c) => format!("font-size:{}px;color:{};", size, c),
        None => format!("font-size:{}px;", size),
    };
    view! {
        <span class="b-amount-whole" style=style>
            {move || {
                let raw = formatted.get();
                let (whole, dec) = CurrencyManager::split_formatted_decimals(&raw);
                view! {
                    <span>{whole}</span>
                    {dec.map(|d| view! { <span class="b-amount-dec">{d}</span> })}
                }
            }}
        </span>
    }
}

#[component]
pub fn BluppLogo(
    #[prop(default = 36)] size: u32,
    #[prop(default = false)] icon_only: bool,
    #[prop(default = true)] is_dark: bool,
) -> impl IntoView {
    let src = match (icon_only, is_dark) {
        (true, true) => "/assets/images/blupp_fish_white.png",
        (true, false) => "/assets/images/blupp_fish_dark.png",
        (false, true) => "/assets/images/blupp_logo_white.png",
        (false, false) => "/assets/images/blupp_logo_dark.png",
    };
    let style = format!("height:{}px;width:auto;object-fit:contain;display:block;", size);
    view! {
        <img src=src alt="Blupp" style=style />
    }
}

#[component]
pub fn BluppAvatar(
    #[prop(default = 56)] size: u32,
    #[prop(default = false)] show_edit_badge: bool,
    #[prop(optional)] on_click: Option<Callback<()>>,
) -> impl IntoView {
    let ctx = use_app_ctx();
    let wrap_style = format!(
        "position:relative;width:{}px;height:{}px;border-radius:50%;flex-shrink:0;display:inline-flex;",
        size, size
    );

    let avatar_state = Memo::new(move |_| {
        ctx.finance.with(|s| {
            let initial = s
                .user_name
                .trim()
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "B".to_string());
            (
                s.profile_image_base64.clone().filter(|x| !x.is_empty()),
                s.avatar_type.clone(),
                s.monogram_color_index,
                s.avatar_preset_index,
                initial,
            )
        })
    });

    let inner = move || {
        let (img_opt, avatar_type, mono_idx, preset_idx, initial) = avatar_state.get();
        if let Some(b64) = img_opt {
            let src = if b64.starts_with("data:") {
                b64
            } else {
                format!("data:image/png;base64,{}", b64)
            };
            view! {
                <img
                    src=src
                    alt="Profile avatar"
                    decoding="async"
                    style="width:100%;height:100%;border-radius:50%;object-fit:cover;border:2px solid var(--color-accent-border);"
                />
            }
            .into_any()
        } else if avatar_type == "monogram" {
            let grad = MONOGRAM_GRADIENTS[mono_idx % MONOGRAM_GRADIENTS.len()];
            let bg = format!(
                "width:100%;height:100%;border-radius:50%;display:flex;align-items:center;justify-content:center;font-weight:700;color:var(--color-ivory-on-dark);font-size:{}px;background:linear-gradient(135deg,{},{});border:2px solid var(--color-accent-border);",
                (size as f64 * 0.42) as u32,
                argb_to_css_hex(grad.colors[0]),
                argb_to_css_hex(grad.colors[1])
            );
            view! { <div style=bg>{initial}</div> }.into_any()
        } else {
            let preset = CHARACTER_AVATAR_PRESETS[preset_idx % CHARACTER_AVATAR_PRESETS.len()];
            let bg = format!(
                "width:100%;height:100%;border-radius:50%;display:flex;align-items:center;justify-content:center;color:var(--color-ivory-on-dark);background:linear-gradient(135deg,{},{});border:2px solid var(--color-accent-border);",
                argb_to_css_hex(preset.colors[0]),
                argb_to_css_hex(preset.colors[1])
            );
            view! {
                <div style=bg>
                    <MatIcon
                        name=preset.icon.to_string()
                        size=(size as f64 * 0.48) as u32
                        color="var(--color-ivory-on-dark)"
                    />
                </div>
            }
            .into_any()
        }
    };

    let badge = show_edit_badge.then(|| {
        view! {
            <span
                aria-hidden="true"
                style="position:absolute;right:-2px;bottom:-2px;width:24px;height:24px;border-radius:50%;background:var(--color-accent);color:var(--color-accent-ink);display:flex;align-items:center;justify-content:center;border:2px solid var(--color-paper-2);"
            >
                <MatIcon name="edit" size=13 />
            </span>
        }
    });

    if let Some(cb) = on_click {
        view! {
            <button
                type="button"
                aria-label="Customize avatar"
                style=wrap_style
                on:click=move |_| cb.run(())
            >
                {inner}
                {badge}
            </button>
        }
        .into_any()
    } else {
        view! {
            <div style=wrap_style>
                {inner}
                {badge}
            </div>
        }
        .into_any()
    }
}

/// Renders AI markdown replies cleanly into semantic blocks.
#[component]
pub fn FormattedText(#[prop(into)] text: String) -> impl IntoView {
    let blocks = parse_formatted_blocks(&text);
    let render_spans = |spans: Vec<FormattedSpan>| {
        spans
            .into_iter()
            .map(|sp| {
                if sp.bold && sp.italic {
                    view! { <strong><em>{sp.text}</em></strong> }.into_any()
                } else if sp.bold {
                    view! { <strong>{sp.text}</strong> }.into_any()
                } else if sp.italic {
                    view! { <em>{sp.text}</em> }.into_any()
                } else {
                    view! { <span>{sp.text}</span> }.into_any()
                }
            })
            .collect_view()
    };

    view! {
        <div class="col gap-xs">
            {blocks.into_iter().map(|blk| match blk {
                FormattedBlock::Blank => view! { <div style="height:4px;"></div> }.into_any(),
                FormattedBlock::Heading(spans) => view! {
                    <div style="font-size:var(--text-md);font-weight:700;line-height:1.35;">{render_spans(spans)}</div>
                }.into_any(),
                FormattedBlock::Bullet(spans) => view! {
                    <div class="row gap-xs" style="align-items:flex-start;">
                        <span style="color:var(--color-accent-text);font-weight:700;flex-shrink:0;" aria-hidden="true">"-"</span>
                        <div style="flex:1;line-height:1.5;">{render_spans(spans)}</div>
                    </div>
                }.into_any(),
                FormattedBlock::Numbered { prefix, spans } => view! {
                    <div class="row gap-xs" style="align-items:flex-start;">
                        <span style="color:var(--color-accent-text);font-weight:700;flex-shrink:0;">{prefix}</span>
                        <div style="flex:1;line-height:1.5;">{render_spans(spans)}</div>
                    </div>
                }.into_any(),
                FormattedBlock::Paragraph(spans) => view! {
                    <p style="line-height:1.52;">{render_spans(spans)}</p>
                }.into_any(),
            }).collect_view()}
        </div>
    }
}

#[component]
pub fn BluppEmptyState(
    #[prop(into)] icon: String,
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(optional, into)] action_label: Option<String>,
    #[prop(optional)] on_action: Option<Callback<()>>,
) -> impl IntoView {
    view! {
        <div class="b-card col gap-sm" style="align-items:center;text-align:center;padding:var(--space-lg) var(--space-md);">
            <div class="b-icon-badge b-icon-badge--accent" style="width:48px;height:48px;">
                <MatIcon name=icon size=24 />
            </div>
            <div style="font-size:var(--text-base);font-weight:700;">{title}</div>
            <p class="text-sec" style="font-size:var(--text-sm);max-width:36ch;">{description}</p>
            {match (action_label, on_action) {
                (Some(lbl), Some(cb)) => Some(view! {
                    <button type="button" class="btn-accent mt-xs" on:click=move |_| cb.run(())>
                        {lbl}
                    </button>
                }),
                _ => None,
            }}
        </div>
    }
}

#[component]
pub fn ToastHost() -> impl IntoView {
    let ctx = use_app_ctx();
    view! {
        <div class="toast-container" role="status" aria-live="polite">
            {move || {
                ctx.toasts.get().into_iter().map(|t| {
                    let cls = match t.kind {
                        ToastKind::Success => "toast-item success",
                        ToastKind::Error => "toast-item error",
                        ToastKind::Info => "toast-item",
                    };
                    let icon = match t.kind {
                        ToastKind::Success => "check_circle",
                        ToastKind::Error => "error",
                        ToastKind::Info => "info",
                    };
                    let id = t.id;
                    view! {
                        <button
                            type="button"
                            class=cls
                            style="text-align:left;width:100%;"
                            on:click=move |_| {
                                ctx.toasts.update(|list| list.retain(|x| x.id != id));
                            }
                        >
                            <MatIcon name=icon size=18 />
                            <span class="flex-1">{t.text}</span>
                        </button>
                    }
                }).collect_view()
            }}
        </div>
    }
}

#[component]
pub fn BluppCookieBanner() -> impl IntoView {
    let visible = RwSignal::new(!LocalStore::is_cookie_consent_accepted());
    let accept = move |analytics: bool| {
        LocalStore::save_cookie_consent(analytics);
        visible.set(false);
    };

    view! {
        <Show when=move || visible.get()>
            <div class="cookie-banner" role="dialog" aria-label="Privacy preferences">
                <div class="row-between gap-sm">
                    <div class="row gap-sm flex-1 min-w-0">
                        <MatIcon name="shield" size=20 color="var(--color-accent-text)" />
                        <span style="font-size:var(--text-sm);font-weight:600;">
                            "Blupp saves your preferences locally. No ad trackers."
                        </span>
                    </div>
                    <button
                        type="button"
                        class="btn-icon"
                        aria-label="Dismiss privacy notice"
                        on:click=move |_| accept(false)
                    >
                        <MatIcon name="close" size=18 />
                    </button>
                </div>
                <div class="row gap-xs mt-sm" style="justify-content:flex-end;">
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=move |_| accept(false)
                    >
                        "Essential only"
                    </button>
                    <button
                        type="button"
                        class="btn-accent btn-sm"
                        on:click=move |_| accept(true)
                    >
                        "Accept"
                    </button>
                </div>
            </div>
        </Show>
    }
}
