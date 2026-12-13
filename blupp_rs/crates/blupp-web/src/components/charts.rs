use blupp_core::{argb_to_css_hex, MonthlyFlowPoint};
use leptos::prelude::*;

fn build_smooth_path(pts: &[(f64, f64)]) -> String {
    if pts.is_empty() {
        return String::new();
    }
    let mut d = format!("M {:.1} {:.1}", pts[0].0, pts[0].1);
    for w in pts.windows(2) {
        let mid_x = (w[0].0 + w[1].0) / 2.0;
        d.push_str(&format!(
            " C {:.1} {:.1}, {:.1} {:.1}, {:.1} {:.1}",
            mid_x, w[0].1, mid_x, w[1].1, w[1].0, w[1].1
        ));
    }
    d
}

/// Pure Rust SVG 6-month dual Bezier cashflow wave chart.
#[component]
pub fn SixMonthWaveChart(
    points: Signal<Vec<MonthlyFlowPoint>>,
    filter_idx: Signal<usize>,
    callout_text: Signal<String>,
) -> impl IntoView {
    view! {
        {move || {
            let pts = points.get();
            let filter = filter_idx.get();
            let callout = callout_text.get();
            let w = 340.0_f64;
            let h = 136.0_f64;
            let top_pad = 30.0_f64;
            let bottom_pad = 12.0_f64;
            let chart_h = h - top_pad - bottom_pad;
            let n = pts.len().max(2);
            let step_x = (w - 24.0) / ((n - 1) as f64);

            let max_val = pts
                .iter()
                .flat_map(|p| [p.income, p.outcome])
                .fold(1.0_f64, f64::max);

            let map_y = |v: f64| top_pad + chart_h * (1.0 - (v / max_val) * 0.85);
            let income_coords: Vec<(f64, f64)> = pts
                .iter()
                .enumerate()
                .map(|(i, p)| (12.0 + i as f64 * step_x, map_y(p.income)))
                .collect();
            let outcome_coords: Vec<(f64, f64)> = pts
                .iter()
                .enumerate()
                .map(|(i, p)| (12.0 + i as f64 * step_x, map_y(p.outcome)))
                .collect();

            let income_path = build_smooth_path(&income_coords);
            let outcome_path = build_smooth_path(&outcome_coords);
            let show_outcome = matches!(filter, 0 | 2 | 3);
            let show_income = matches!(filter, 0 | 1 | 3);

            let last_pt = if show_income {
                income_coords.last().copied()
            } else {
                outcome_coords.last().copied()
            };

            view! {
                <div class="b-card b-card-lg mt-md" style="padding:var(--space-md);">
                    <svg
                        viewBox="0 0 340 136"
                        role="img"
                        aria-label=format!("Six month cashflow trend, latest {}", callout)
                        style="width:100%;height:136px;overflow:visible;display:block;"
                    >
                        <defs>
                            <linearGradient id="bluppGlowCol" x1="0" y1="0" x2="0" y2="1">
                                <stop offset="0%" style="stop-color:var(--color-accent);stop-opacity:0.26;" />
                                <stop offset="100%" style="stop-color:var(--color-accent);stop-opacity:0;" />
                            </linearGradient>
                        </defs>

                        {last_pt.map(|(lx, ly)| view! {
                            <rect
                                x=format!("{:.1}", lx - 14.0)
                                y=format!("{:.1}", ly)
                                width="28"
                                height=format!("{:.1}", (h - ly).max(4.0))
                                rx="6"
                                fill="url(#bluppGlowCol)"
                            />
                        })}

                        {show_outcome.then(|| view! {
                            <path
                                d=outcome_path
                                fill="none"
                                style="stroke:var(--color-terracotta);"
                                stroke-width="2.4"
                                stroke-linecap="round"
                            />
                        })}

                        {show_income.then(|| view! {
                            <path
                                d=income_path
                                fill="none"
                                style="stroke:var(--color-accent);"
                                stroke-width="2.6"
                                stroke-linecap="round"
                            />
                        })}

                        {last_pt.map(|(lx, ly)| {
                            let pill_w = (callout.len() as f64 * 6.5 + 20.0).clamp(68.0, 132.0);
                            let pill_x = (lx - pill_w / 2.0).clamp(4.0, w - pill_w - 4.0);
                            let pill_y = (ly - 30.0).max(2.0);
                            view! {
                                <g>
                                    <circle cx=format!("{:.1}", lx) cy=format!("{:.1}", ly) r="7" style="fill:var(--color-accent);fill-opacity:0.24;" />
                                    <circle cx=format!("{:.1}", lx) cy=format!("{:.1}", ly) r="4" style="fill:var(--color-paper-2);stroke:var(--color-accent);" stroke-width="1.8" />
                                    <rect
                                        x=format!("{:.1}", pill_x)
                                        y=format!("{:.1}", pill_y)
                                        width=format!("{:.1}", pill_w)
                                        height="22"
                                        rx="6"
                                        style="fill:var(--color-accent);"
                                    />
                                    <text
                                        x=format!("{:.1}", pill_x + pill_w / 2.0)
                                        y=format!("{:.1}", pill_y + 14.5)
                                        text-anchor="middle"
                                        style="fill:var(--color-accent-ink);"
                                        font-size="10.5"
                                        font-weight="700"
                                    >
                                        {callout.clone()}
                                    </text>
                                </g>
                            }
                        })}
                    </svg>

                    <div class="row-between mt-xs" style="padding:0 var(--space-xs);">
                        {pts.into_iter().map(|p| {
                            let cls = if p.is_current { "text-accent" } else { "text-muted" };
                            let fw = if p.is_current {
                                "font-size:var(--text-xs);font-weight:700;"
                            } else {
                                "font-size:var(--text-xs);font-weight:600;"
                            };
                            view! { <span class=cls style=fw>{p.label}</span> }
                        }).collect_view()}
                    </div>
                </div>
            }
        }}
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct DonutSlice {
    pub label: String,
    pub amount: f64,
    pub color: u32,
}

/// Pure Rust SVG category donut chart.
#[component]
pub fn CategoryDonutChart(
    slices: Signal<Vec<DonutSlice>>,
    center_total: Signal<String>,
    count_label: Signal<String>,
) -> impl IntoView {
    view! {
        {move || {
            let data = slices.get();
            let total: f64 = data.iter().map(|s| s.amount).sum();
            let r = 78.0_f64;
            let circ = std::f64::consts::TAU * r;
            let mut offset = 0.0_f64;

            let segments = data.into_iter().filter(|s| s.amount > 0.0).map(|s| {
                let frac = if total > 0.0 { s.amount / total } else { 0.0 };
                let seg_len = (frac * circ - 5.0).max(2.0);
                let dash_array = format!("{:.2} {:.2}", seg_len, (circ - seg_len).max(0.0));
                let dash_offset = format!("{:.2}", -offset);
                offset += frac * circ;
                let color_css = argb_to_css_hex(s.color);
                view! {
                    <circle
                        cx="100"
                        cy="100"
                        r=format!("{:.1}", r)
                        fill="none"
                        stroke=color_css
                        stroke-width="20"
                        stroke-linecap="round"
                        stroke-dasharray=dash_array
                        stroke-dashoffset=dash_offset
                        transform="rotate(-90 100 100)"
                    />
                }
            }).collect_view();

            let total_txt = center_total.get();
            let count_txt = count_label.get();

            view! {
                <div class="b-card b-card-lg row" style="justify-content:center;padding:var(--space-lg) var(--space-md);">
                    <div style="position:relative;width:200px;height:200px;">
                        <svg
                            viewBox="0 0 200 200"
                            role="img"
                            aria-label=format!("Total spent {}, {}", total_txt, count_txt)
                            style="width:200px;height:200px;display:block;"
                        >
                            <circle
                                cx="100"
                                cy="100"
                                r=format!("{:.1}", r)
                                fill="none"
                                style="stroke:var(--color-paper-3);"
                                stroke-width="20"
                            />
                            {segments}
                        </svg>
                        <div style="position:absolute;inset:0;display:flex;flex-direction:column;align-items:center;justify-content:center;text-align:center;padding:var(--space-md);">
                            <span class="text-muted" style="font-size:var(--text-xs);">"Total spent"</span>
                            <span class="serif-num" style="font-size:20px;margin-top:2px;">{total_txt}</span>
                            <span class="text-sec" style="font-size:var(--text-xs);margin-top:2px;">{count_txt}</span>
                        </div>
                    </div>
                </div>
            }
        }}
    }
}

/// 7-day Monday-Sunday spending intensity mini bar chart for Weekly History.
#[component]
pub fn WeeklyIntensityBars(daily: [f64; 7]) -> impl IntoView {
    const LABELS: [&str; 7] = ["M", "T", "W", "T", "F", "S", "S"];
    let max_val = daily.iter().copied().fold(0.0_f64, f64::max);

    view! {
        <div class="mt-sm mb-sm">
            <div class="text-muted mb-xs" style="font-size:var(--text-xs);font-weight:600;">
                "Daily spending intensity"
            </div>
            <div class="row gap-xs" style="align-items:flex-end;height:56px;">
                {daily.into_iter().enumerate().map(|(i, val)| {
                    let scale = if max_val > 0.0 && val > 0.0 {
                        (val / max_val).clamp(0.14, 1.0)
                    } else {
                        0.12
                    };
                    let is_peak = max_val > 0.0 && (val - max_val).abs() < 0.01;
                    let bg = if is_peak {
                        "var(--color-expense)"
                    } else if val > 0.0 {
                        "var(--color-accent)"
                    } else {
                        "var(--color-paper-3)"
                    };
                    let bar_style = format!(
                        "width:100%;height:38px;border-radius:var(--radius-xs);background:{};transform-origin:bottom;transform:scaleY({:.3});transition:transform var(--dur-long) var(--ease-out);",
                        bg, scale
                    );
                    view! {
                        <div class="col gap-2xs flex-1" style="align-items:center;">
                            <div style="width:100%;height:38px;display:flex;align-items:flex-end;" title=format!("{:.2}", val)>
                                <div style=bar_style></div>
                            </div>
                            <span class="text-muted" style="font-size:var(--text-xs);font-weight:600;">{LABELS[i]}</span>
                        </div>
                    }
                }).collect_view()}
            </div>
        </div>
    }
}
