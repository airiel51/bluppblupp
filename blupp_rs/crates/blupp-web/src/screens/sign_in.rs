use crate::components::ui::{BluppLogo, MatIcon};
use crate::state_ctx::{use_app_ctx, ActiveModal};
use blupp_services::*;
use leptos::prelude::*;

#[component]
pub fn SignInScreen() -> impl IntoView {
    let ctx = use_app_ctx();
    let is_sign_up = RwSignal::new(false);
    let full_name = RwSignal::new(String::new());
    let email = RwSignal::new(String::new());
    let password = RwSignal::new(String::new());
    let confirm_pw = RwSignal::new(String::new());
    let show_pw = RwSignal::new(false);
    let field_error = RwSignal::new(Option::<(String, String)>::None);
    let loading = RwSignal::new(false);

    let do_demo = move |_| {
        ctx.finance.update(|s| s.sign_in_demo());
        ctx.toast_success("Opened Blupp demo workspace.");
    };

    let do_submit = move |ev: web_sys::SubmitEvent| {
        ev.prevent_default();
        field_error.set(None);
        let sign_up_mode = is_sign_up.get();
        let name_val = full_name.get().trim().to_string();
        let email_val = email.get().trim().to_string();
        let pw_val = password.get();
        let conf_val = confirm_pw.get();

        if sign_up_mode && name_val.is_empty() {
            field_error.set(Some((
                "Full name".into(),
                "Enter your name to create an account.".into(),
            )));
            return;
        }
        if email_val.is_empty() {
            field_error.set(Some((
                "Email".into(),
                "Enter your email address.".into(),
            )));
            return;
        }
        if !email_val.contains('@') || !email_val.contains('.') {
            field_error.set(Some((
                "Email".into(),
                "Enter a valid email address such as name@domain.com.".into(),
            )));
            return;
        }
        if pw_val.is_empty() {
            field_error.set(Some((
                "Password".into(),
                "Enter your password to continue.".into(),
            )));
            return;
        }
        if pw_val.len() < 6 {
            field_error.set(Some((
                "Password".into(),
                "Password must be at least 6 characters.".into(),
            )));
            return;
        }
        if sign_up_mode && pw_val != conf_val {
            field_error.set(Some((
                "Confirm password".into(),
                "Passwords do not match.".into(),
            )));
            return;
        }

        loading.set(true);
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                if sign_up_mode {
                    match client.sign_up(&email_val, &pw_val, Some(&name_val)).await {
                        Ok((Some(sess), _)) => {
                            LocalStore::save_face_id_credentials(&email_val, &pw_val);
                            ctx.finance.update(|s| {
                                s.clear_all_data(true);
                                s.is_authenticated = true;
                                s.is_demo_account = false;
                                s.user_id = Some(sess.user.id.clone());
                                s.user_email = sess.user.email.unwrap_or(email_val.clone());
                                s.user_name = name_val.clone();
                            });
                            ctx.sync_profile();
                            ctx.sync_from_supabase();
                            ctx.toast_success("Account created.");
                        }
                        Ok((None, _)) => match client.sign_in_with_password(&email_val, &pw_val).await {
                            Ok(sess) => {
                                LocalStore::save_face_id_credentials(&email_val, &pw_val);
                                ctx.finance.update(|s| {
                                    s.clear_all_data(true);
                                    s.is_authenticated = true;
                                    s.is_demo_account = false;
                                    s.user_id = Some(sess.user.id.clone());
                                    s.user_email = sess.user.email.unwrap_or(email_val.clone());
                                    s.user_name = name_val.clone();
                                });
                                ctx.sync_profile();
                                ctx.sync_from_supabase();
                                ctx.toast_success("Account created.");
                            }
                            Err(err) if err.to_lowercase().contains("confirm") => {
                                ctx.open_modal(ActiveModal::SignUpVerify {
                                    email: email_val,
                                    name: name_val,
                                });
                            }
                            Err(err) => ctx.toast_error(err),
                        },
                        Err(err) => ctx.toast_error(err),
                    }
                } else {
                    match client.sign_in_with_password(&email_val, &pw_val).await {
                        Ok(sess) => {
                            LocalStore::save_face_id_credentials(&email_val, &pw_val);
                            let name = sess.user.full_name().unwrap_or_else(|| {
                                email_val.split('@').next().unwrap_or("Member").to_string()
                            });
                            let img = sess
                                .user
                                .profile_image()
                                .or_else(|| LocalStore::load_profile_image(&email_val));
                            ctx.finance.update(|s| {
                                s.clear_all_data(true);
                                s.is_authenticated = true;
                                s.is_demo_account = false;
                                s.user_id = Some(sess.user.id.clone());
                                s.user_email = sess.user.email.unwrap_or(email_val.clone());
                                s.user_name = name;
                                if let Some(i) = img {
                                    s.profile_image_base64 = Some(i);
                                }
                            });
                            ctx.sync_from_supabase();
                            ctx.toast_success("Signed in.");
                        }
                        Err(err) => ctx.toast_error(err),
                    }
                }
                loading.set(false);
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            loading.set(false);
        }
    };

    let do_face_id = move |_| {
        let Some((saved_email, saved_pw)) = LocalStore::load_face_id_credentials() else {
            ctx.toast_info("Sign in with email and password once to link Face ID.");
            return;
        };
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            loading.set(true);
            wasm_bindgen_futures::spawn_local(async move {
                if web_bridge::authenticate_face_id().await {
                    match client.sign_in_with_password(&saved_email, &saved_pw).await {
                        Ok(sess) => {
                            let name = sess.user.full_name().unwrap_or_else(|| {
                                saved_email.split('@').next().unwrap_or("Member").to_string()
                            });
                            ctx.finance.update(|s| {
                                s.clear_all_data(true);
                                s.is_authenticated = true;
                                s.is_demo_account = false;
                                s.user_id = Some(sess.user.id.clone());
                                s.user_email = sess.user.email.unwrap_or(saved_email.clone());
                                s.user_name = name;
                            });
                            ctx.sync_from_supabase();
                            ctx.toast_success("Signed in with Face ID.");
                        }
                        Err(e) => ctx.toast_error(e),
                    }
                } else {
                    ctx.toast_error("Face ID verification did not complete.");
                }
                loading.set(false);
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (saved_email, saved_pw);
    };

    let is_dark = Signal::derive(move || ctx.finance.with(|s| s.is_dark_mode()));

    view! {
        <main id="main" class="auth-shell">
            <div class="auth-panel">
                // Brand Header
                <div class="row-between mb-lg">
                    <div class="row gap-sm">
                        {move || view! { <BluppLogo size=30 icon_only=true is_dark=is_dark.get() /> }}
                        <span style="font-family:var(--font-display);font-size:var(--text-xl);font-weight:700;letter-spacing:-0.02em;">
                            "Blupp"
                        </span>
                    </div>
                    <button
                        type="button"
                        class="btn-secondary btn-sm"
                        on:click=do_demo
                    >
                        "Try demo"
                    </button>
                </div>

                // Editorial Auth Card
                <div class="b-card b-card-lg">
                    <h1 style="font-size:var(--text-2xl);font-weight:700;letter-spacing:-0.025em;line-height:1.15;">
                        {move || if is_sign_up.get() { "Create your account" } else { "Welcome back" }}
                    </h1>
                    <p class="text-sec mt-xs mb-lg" style="font-size:var(--text-sm);">
                        {move || if is_sign_up.get() {
                            "Set up your wallets, monthly budget, and recurring bills."
                        } else {
                            "Sign in to check your balances and daily spending allowance."
                        }}
                    </p>

                    // Mode Switcher
                    <div class="b-segmented mb-md" role="tablist" aria-label="Authentication mode">
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || !is_sign_up.get()
                            class=move || if !is_sign_up.get() { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                            on:click=move |_| { is_sign_up.set(false); field_error.set(None); }
                        >
                            "Sign in"
                        </button>
                        <button
                            type="button"
                            role="tab"
                            aria-selected=move || is_sign_up.get()
                            class=move || if is_sign_up.get() { "b-seg-btn equal active" } else { "b-seg-btn equal" }
                            on:click=move |_| { is_sign_up.set(true); field_error.set(None); }
                        >
                            "Sign up"
                        </button>
                    </div>

                    // Validation Error
                    {move || field_error.get().map(|(label, why)| view! {
                        <div class="b-field-error" role="alert">
                            <MatIcon name="error" size=18 />
                            <div>
                                <div style="font-weight:700;">{label}</div>
                                <div>{why}</div>
                            </div>
                        </div>
                    })}

                    <form class="col gap-sm" on:submit=do_submit>
                        <Show when=move || is_sign_up.get()>
                            <div>
                                <label class="b-field-label">"Full name"</label>
                                <input
                                    type="text"
                                    class="b-input"
                                    placeholder="Your name"
                                    autocomplete="name"
                                    prop:value=move || full_name.get()
                                    on:input=move |ev| full_name.set(event_target_value(&ev))
                                />
                            </div>
                        </Show>

                        <div>
                            <label class="b-field-label">"Email"</label>
                            <input
                                type="email"
                                class="b-input"
                                placeholder="name@domain.com"
                                autocomplete="email"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                        </div>

                        <div>
                            <label class="b-field-label">"Password"</label>
                            <div style="position:relative;">
                                <input
                                    type=move || if show_pw.get() { "text" } else { "password" }
                                    class="b-input"
                                    style="padding-right:48px;"
                                    placeholder="Enter password"
                                    autocomplete=move || if is_sign_up.get() { "new-password" } else { "current-password" }
                                    prop:value=move || password.get()
                                    on:input=move |ev| password.set(event_target_value(&ev))
                                />
                                <button
                                    type="button"
                                    class="btn-icon"
                                    aria-label=move || if show_pw.get() { "Hide password" } else { "Show password" }
                                    style="position:absolute;right:2px;top:50%;transform:translateY(-50%);"
                                    on:click=move |_| show_pw.update(|v| *v = !*v)
                                >
                                    <MatIcon name=if show_pw.get() { "visibility_off" } else { "visibility" } size=19 />
                                </button>
                            </div>
                        </div>

                        <Show when=move || is_sign_up.get()>
                            <div>
                                <label class="b-field-label">"Confirm password"</label>
                                <input
                                    type=move || if show_pw.get() { "text" } else { "password" }
                                    class="b-input"
                                    placeholder="Re-enter password"
                                    autocomplete="new-password"
                                    prop:value=move || confirm_pw.get()
                                    on:input=move |ev| confirm_pw.set(event_target_value(&ev))
                                />
                            </div>
                        </Show>

                        <Show when=move || !is_sign_up.get()>
                            <div style="text-align:right;">
                                <button
                                    type="button"
                                    class="btn-link"
                                    on:click=move |_| ctx.open_modal(ActiveModal::ForgotPassword)
                                >
                                    "Forgot password?"
                                </button>
                            </div>
                        </Show>

                        // Primary Submit CTA
                        <button
                            type="submit"
                            class="btn-accent w-full mt-xs"
                            style="min-height:48px;"
                            disabled=move || loading.get()
                        >
                            <span>
                                {move || if loading.get() {
                                    "Please wait..."
                                } else if is_sign_up.get() {
                                    "Create account"
                                } else {
                                    "Sign in"
                                }}
                            </span>
                            <MatIcon name="arrow_forward" size=18 />
                        </button>
                    </form>

                    <div class="divider"></div>

                    // Quiet Secondary Sign-In Options
                    <div class="col gap-xs">
                        <button
                            type="button"
                            class="btn-secondary w-full"
                            on:click=do_face_id
                        >
                            <MatIcon name="center_focus_weak" size=19 color="var(--color-accent-text)" />
                            <span>"Continue with Face ID"</span>
                        </button>
                        <button
                            type="button"
                            class="btn-secondary w-full"
                            on:click=do_demo
                        >
                            <MatIcon name="play_arrow" size=19 color="var(--color-muted)" />
                            <span>"Explore demo workspace"</span>
                        </button>
                    </div>
                </div>

                // Footer Switch
                <div class="text-sec mt-md" style="text-align:center;font-size:var(--text-sm);">
                    {move || if is_sign_up.get() {
                        view! {
                            <span>"Already have an account? "</span>
                            <button type="button" class="btn-link" on:click=move |_| is_sign_up.set(false)>"Sign in"</button>
                        }.into_any()
                    } else {
                        view! {
                            <span>"New to Blupp? "</span>
                            <button type="button" class="btn-link" on:click=move |_| is_sign_up.set(true)>"Create account"</button>
                        }.into_any()
                    }}
                </div>
            </div>
        </main>
    }
}

/// 3-Step Forgot Password Recovery Sheet.
#[component]
pub fn ForgotPasswordModal() -> impl IntoView {
    let ctx = use_app_ctx();
    let step = RwSignal::new(1u8);
    let email = RwSignal::new(String::new());
    let pin = RwSignal::new(String::new());
    let expected_code = RwSignal::new(String::new());
    let new_pw = RwSignal::new(String::new());
    let confirm_pw = RwSignal::new(String::new());
    let busy = RwSignal::new(false);

    let send_pin = move |_| {
        let em = email.get().trim().to_string();
        if !em.contains('@') {
            ctx.toast_error("Enter a valid email address.");
            return;
        }
        busy.set(true);
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let code = client.send_password_reset_verification(&em).await;
                expected_code.set(code);
                step.set(2);
                busy.set(false);
                ctx.toast_success("Verification code sent.");
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            expected_code.set("123456".into());
            step.set(2);
            busy.set(false);
        }
    };

    let verify_pin = move |_| {
        let em = email.get().trim().to_string();
        let tok = pin.get().trim().to_string();
        let exp = expected_code.get();
        if tok.len() < 6 {
            ctx.toast_error("Enter the 6-digit code.");
            return;
        }
        busy.set(true);
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let ok = client.verify_password_reset_pin(&em, &tok, &exp).await;
                busy.set(false);
                if ok {
                    step.set(3);
                } else {
                    ctx.toast_error("Incorrect code. Try again.");
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (em, exp);
            step.set(3);
            busy.set(false);
        }
    };

    let update_pw = move |_| {
        let p = new_pw.get();
        if p.len() < 6 || p != confirm_pw.get() {
            ctx.toast_error("Passwords must match and be at least 6 characters.");
            return;
        }
        busy.set(true);
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            wasm_bindgen_futures::spawn_local(async move {
                let ok = client.update_password(&p).await;
                busy.set(false);
                if ok {
                    step.set(4);
                } else {
                    ctx.toast_error("Could not update password.");
                }
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            step.set(4);
            busy.set(false);
        }
    };

    view! {
        <div class="modal-overlay centered" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Reset password"
                style="max-width:460px;"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="row-between mb-md">
                    <h2 style="font-size:var(--text-xl);font-weight:700;">"Reset password"</h2>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>

                {move || match step.get() {
                    1 => view! {
                        <div class="col gap-sm">
                            <p class="text-sec" style="font-size:var(--text-sm);">
                                "Enter your email to receive a 6-digit verification code."
                            </p>
                            <input
                                type="email"
                                class="b-input"
                                placeholder="name@domain.com"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                            <button type="button" class="btn-accent w-full mt-xs" disabled=move || busy.get() on:click=send_pin>
                                {move || if busy.get() { "Sending..." } else { "Send code" }}
                            </button>
                        </div>
                    }.into_any(),
                    2 => view! {
                        <div class="col gap-sm">
                            <p class="text-sec" style="font-size:var(--text-sm);">
                                {format!("Enter the 6-digit code sent to {}.", email.get())}
                            </p>
                            <input
                                type="text"
                                maxlength="6"
                                class="b-input mono"
                                style="text-align:center;font-size:22px;letter-spacing:0.3em;"
                                placeholder="000000"
                                prop:value=move || pin.get()
                                on:input=move |ev| pin.set(event_target_value(&ev))
                            />
                            <button type="button" class="btn-accent w-full" disabled=move || busy.get() on:click=verify_pin>
                                "Verify code"
                            </button>
                            <button type="button" class="btn-secondary w-full" on:click=move |_| step.set(1)>
                                "Use a different email"
                            </button>
                        </div>
                    }.into_any(),
                    3 => view! {
                        <div class="col gap-sm">
                            <div>
                                <label class="b-field-label">"New password"</label>
                                <input
                                    type="password"
                                    class="b-input"
                                    placeholder="At least 6 characters"
                                    prop:value=move || new_pw.get()
                                    on:input=move |ev| new_pw.set(event_target_value(&ev))
                                />
                            </div>
                            <div>
                                <label class="b-field-label">"Confirm password"</label>
                                <input
                                    type="password"
                                    class="b-input"
                                    placeholder="Re-enter password"
                                    prop:value=move || confirm_pw.get()
                                    on:input=move |ev| confirm_pw.set(event_target_value(&ev))
                                />
                            </div>
                            <button type="button" class="btn-accent w-full mt-xs" disabled=move || busy.get() on:click=update_pw>
                                "Update password"
                            </button>
                        </div>
                    }.into_any(),
                    _ => view! {
                        <div class="col gap-sm" style="align-items:center;text-align:center;padding:var(--space-sm) 0;">
                            <div class="b-icon-badge b-icon-badge--positive" style="width:52px;height:52px;border-radius:50%;">
                                <MatIcon name="check" size=26 />
                            </div>
                            <h3 style="font-size:var(--text-lg);font-weight:700;">"Password updated"</h3>
                            <p class="text-sec" style="font-size:var(--text-sm);">"You can now sign in with your new password."</p>
                            <button type="button" class="btn-accent w-full mt-xs" on:click=move |_| ctx.close_modal()>
                                "Done"
                            </button>
                        </div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

/// Sign-Up Email OTP Verification Sheet.
#[component]
pub fn SignUpVerifyModal(email: String, name: String) -> impl IntoView {
    let ctx = use_app_ctx();
    let token = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let em_for_verify = email.clone();
    let nm_for_verify = name.clone();

    let on_verify = move |_| {
        let code = token.get().trim().to_string();
        if code.len() < 6 {
            ctx.toast_error("Enter the 6-digit code.");
            return;
        }
        busy.set(true);
        #[cfg(target_arch = "wasm32")]
        {
            let client = ctx.supabase.get_value();
            let em = em_for_verify.clone();
            let nm = nm_for_verify.clone();
            wasm_bindgen_futures::spawn_local(async move {
                match client.verify_sign_up_otp(&em, &code).await {
                    Ok(sess) => {
                        ctx.finance.update(|s| {
                            s.is_authenticated = true;
                            s.is_demo_account = false;
                            s.user_id = Some(sess.user.id.clone());
                            s.user_email = sess.user.email.unwrap_or(em.clone());
                            s.user_name = nm;
                        });
                        ctx.sync_profile();
                        ctx.sync_from_supabase();
                        ctx.toast_success("Email verified.");
                        ctx.close_modal();
                    }
                    Err(e) => ctx.toast_error(e),
                }
                busy.set(false);
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            let _ = (&em_for_verify, &nm_for_verify);
            busy.set(false);
        }
    };

    view! {
        <div class="modal-overlay centered" on:click=move |_| ctx.close_modal()>
            <div
                class="modal-sheet"
                role="dialog"
                aria-modal="true"
                aria-label="Verify your email"
                style="max-width:440px;"
                on:click=|ev| ev.stop_propagation()
            >
                <div class="row-between mb-sm">
                    <h2 style="font-size:var(--text-xl);font-weight:700;">"Verify your email"</h2>
                    <button type="button" class="btn-icon" aria-label="Close" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=20 />
                    </button>
                </div>
                <p class="text-sec mb-md" style="font-size:var(--text-sm);">
                    {format!("Enter the 6-digit code sent to {}.", email)}
                </p>
                <input
                    type="text"
                    maxlength="6"
                    class="b-input mono mb-md"
                    style="text-align:center;font-size:22px;letter-spacing:0.3em;"
                    placeholder="000000"
                    prop:value=move || token.get()
                    on:input=move |ev| token.set(event_target_value(&ev))
                />
                <button type="button" class="btn-accent w-full" disabled=move || busy.get() on:click=on_verify>
                    {move || if busy.get() { "Verifying..." } else { "Verify and finish" }}
                </button>
            </div>
        </div>
    }
}
