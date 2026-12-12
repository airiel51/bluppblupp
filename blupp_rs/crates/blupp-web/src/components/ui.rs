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

/// Editorial serif numeral with dimmed decimal fractional digits (1:1 parity with `BluppAmountText`).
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
        "position:relative;width:{}px;height:{}px;border-radius:50%;cursor:{};flex-shrink:0;",
        size,
        size,
        if on_click.is_some() { "pointer" } else { "default" }
    );
    view! {
        <div
            style=wrap_style
            on:click=move |_| {
                if let Some(cb) = on_click {
                    cb.run(());
                }
            }
        >
            {move || {
                let s = ctx.finance.get();
                if let Some(b64) = s.profile_image_base64.filter(|x| !x.is_empty()) {
                    let src = if b64.starts_with("data:") {
                        b64
                    } else {
                        format!("data:image/png;base64,{}", b64)
                    };
                    view! {
                        <img
                            src=src
                            alt="Profile avatar"
                            style="width:100%;height:100%;border-radius:50%;object-fit:cover;border:2px solid var(--accent-border);"
                        />
                    }.into_any()
                } else if s.avatar_type == "monogram" {
                    let grad = MONOGRAM_GRADIENTS[s.monogram_color_index % MONOGRAM_GRADIENTS.len()];
                    let initial = s
                        .user_name
                        .trim()
                        .chars()
                        .next()
                        .map(|c| c.to_uppercase().to_string())
                        .unwrap_or_else(|| "B".to_string());
                    let bg = format!(
                        "width:100%;height:100%;border-radius:50%;display:flex;align-items:center;justify-content:center;font-weight:800;color:#fff;font-size:{}px;background:linear-gradient(135deg,{},{});border:2px solid var(--accent-border);",
                        (size as f64 * 0.42) as u32,
                        argb_to_css_hex(grad.colors[0]),
                        argb_to_css_hex(grad.colors[1])
                    );
                    view! { <div style=bg>{initial}</div> }.into_any()
                } else {
                    let preset = CHARACTER_AVATAR_PRESETS
                        [s.avatar_preset_index % CHARACTER_AVATAR_PRESETS.len()];
                    let bg = format!(
                        "width:100%;height:100%;border-radius:50%;display:flex;align-items:center;justify-content:center;color:#fff;background:linear-gradient(135deg,{},{});border:2px solid var(--accent-border);",
                        argb_to_css_hex(preset.colors[0]),
                        argb_to_css_hex(preset.colors[1])
                    );
                    view! {
                        <div style=bg>
                            <MatIcon name=preset.icon.to_string() size=(size as f64 * 0.48) as u32 color="#ffffff" />
                        </div>
                    }.into_any()
                }
            }}
            {show_edit_badge.then(|| view! {
                <div style="position:absolute;right:-2px;bottom:-2px;width:22px;height:22px;border-radius:50%;background:var(--accent);color:var(--ink);display:flex;align-items:center;justify-content:center;border:2px solid var(--surface);">
                    <MatIcon name="palette" size=12 />
                </div>
            })}
        </div>
    }
}

/// Renders AI markdown replies safely into semantic HTML spans (strips all raw `###`, `**`).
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
        <div class="col gap-6">
            {blocks.into_iter().map(|blk| match blk {
                FormattedBlock::Blank => view! { <div style="height:4px;"></div> }.into_any(),
                FormattedBlock::Heading(spans) => view! {
                    <div style="font-size:15px;font-weight:800;line-height:1.35;">{render_spans(spans)}</div>
                }.into_any(),
                FormattedBlock::Bullet(spans) => view! {
                    <div class="row gap-8" style="align-items:flex-start;">
                        <span style="color:var(--accent-ink);font-weight:800;">"•"</span>
                        <div style="flex:1;line-height:1.45;">{render_spans(spans)}</div>
                    </div>
                }.into_any(),
                FormattedBlock::Numbered { prefix, spans } => view! {
                    <div class="row gap-8" style="align-items:flex-start;">
                        <span style="color:var(--accent-ink);font-weight:700;">{prefix}</span>
                        <div style="flex:1;line-height:1.45;">{render_spans(spans)}</div>
                    </div>
                }.into_any(),
                FormattedBlock::Paragraph(spans) => view! {
                    <div style="line-height:1.48;">{render_spans(spans)}</div>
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
        <div class="b-card col" style="align-items:center;text-align:center;padding:28px 20px;gap:10px;">
            <div class="b-icon-tile" style="width:48px;height:48px;background:var(--accent-tint);color:var(--accent-ink);">
                <MatIcon name=icon size=24 />
            </div>
            <div style="font-size:16px;font-weight:700;">{title}</div>
            <div class="text-sec" style="font-size:13px;max-width:340px;">{description}</div>
            {match (action_label, on_action) {
                (Some(lbl), Some(cb)) => Some(view! {
                    <button class="btn-accent btn-pill mt-8" on:click=move |_| cb.run(())>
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
        <div class="toast-container">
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
                        <div class=cls on:click=move |_| {
                            ctx.toasts.update(|list| list.retain(|x| x.id != id));
                        }>
                            <MatIcon name=icon size=18 />
                            <span style="flex:1;">{t.text}</span>
                        </div>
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
            <div class="cookie-banner">
                <div class="row-between gap-10">
                    <div class="row gap-10" style="flex:1;">
                        <MatIcon name="shield" size=20 color="var(--accent-ink)" />
                        <span style="font-size:12.5px;font-weight:600;">
                            "Your data stays private. No ad tracking."
                        </span>
                    </div>
                    <button
                        class="text-muted"
                        aria-label="Close"
                        on:click=move |_| accept(false)
                    >
                        <MatIcon name="close" size=18 />
                    </button>
                </div>
                <div class="row gap-10 mt-12" style="justify-content:flex-end;">
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        on:click=move |_| accept(false)
                    >
                        "Essential only"
                    </button>
                    <button
                        class="btn-accent btn-sm btn-pill"
                        on:click=move |_| accept(true)
                    >
                        "Accept"
                    </button>
                </div>
            </div>
        </Show>
    }
}
