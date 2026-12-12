use crate::components::ui::MatIcon;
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
        ctx.toast_success("Welcome to Blupp Demo Mode!");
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
                "Full Name".into(),
                "Name cannot be empty. Please enter your full name.".into(),
            )));
            return;
        }
        if email_val.is_empty() {
            field_error.set(Some((
                "Email Address".into(),
                "Email address cannot be left empty.".into(),
            )));
            return;
        }
        if !email_val.contains('@') || !email_val.contains('.') {
            field_error.set(Some((
                "Email Address".into(),
                "Invalid format. Must include '@' and domain (e.g. name@domain.com).".into(),
            )));
            return;
        }
        if pw_val.is_empty() {
            field_error.set(Some((
                "Password".into(),
                "Please enter your password to continue.".into(),
            )));
            return;
        }
        if pw_val.len() < 6 {
            field_error.set(Some((
                "Password".into(),
                "Password is too short. Minimum 6 characters required.".into(),
            )));
            return;
        }
        if sign_up_mode && pw_val != conf_val {
            field_error.set(Some((
                "Confirm password".into(),
                "Passwords don't match. Type the same one twice.".into(),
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
                            ctx.toast_success("Account created! Welcome to Blupp.");
                        }
                        Ok((None, _)) => {
                            // Try immediate sign-in if email confirmation is disabled
                            match client.sign_in_with_password(&email_val, &pw_val).await {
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
                                    ctx.toast_success("Account created! Welcome to Blupp.");
                                }
                                Err(err) if err.to_lowercase().contains("confirm") => {
                                    ctx.open_modal(ActiveModal::SignUpVerify {
                                        email: email_val,
                                        name: name_val,
                                    });
                                }
                                Err(err) => {
                                    ctx.toast_error(err);
                                }
                            }
                        }
                        Err(err) => {
                            ctx.toast_error(err);
                        }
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
                            ctx.toast_success("Signed in successfully!");
                        }
                        Err(err) => {
                            ctx.toast_error(err);
                        }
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
            ctx.toast_info("Log in with email & password once to link Face ID");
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
                            ctx.toast_success("Signed in with Face ID!");
                        }
                        Err(e) => ctx.toast_error(e),
                    }
                } else {
                    ctx.toast_error("Face ID authentication failed");
                }
                loading.set(false);
            });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let _ = (saved_email, saved_pw);
    };

    view! {
        <div
            style="min-height:100vh;position:relative;overflow:hidden;display:flex;justify-content:center;padding:28px 24px 48px;"
        >
            // Subtle top-right copper ambient glow
            <div style="position:fixed;top:-80px;right:-80px;width:360px;height:360px;border-radius:50%;background:radial-gradient(circle, rgba(229,133,69,0.20) 0%, rgba(200,120,96,0.08) 45%, transparent 72%);pointer-events:none;"></div>

            <div style="width:100%;max-width:440px;position:relative;z-index:2;">
                // Top Editorial Row
                <div class="row-between mb-20" style="margin-bottom:24px;">
                    <div style="width:44px;height:44px;border-radius:50%;background:var(--surface);border:1px solid var(--border);display:flex;align-items:center;justify-content:center;">
                        <MatIcon name="workspaces" size=20 color="var(--cream)" />
                    </div>
                    <button
                        class="btn-secondary btn-sm btn-pill"
                        title="Try Instant Demo Mode"
                        on:click=do_demo
                    >
                        "Need help? (Demo)"
                    </button>
                </div>

                // Dynamic Headline
                <div style="font-size:34px;font-weight:800;letter-spacing:-0.03em;line-height:1.1;">
                    {move || if is_sign_up.get() {
                        view! { <span>"Start "</span><span class="text-muted">"tracking"</span> }.into_any()
                    } else {
                        view! { <span>"Welcome "</span><span class="text-muted">"back"</span> }.into_any()
                    }}
                </div>
                <p class="text-sec" style="font-size:13.5px;margin:8px 0 22px;">
                    {move || if is_sign_up.get() {
                        "Set up your wallets, budget and investments in minutes."
                    } else {
                        "Log in to see your net worth and this month's spending."
                    }}
                </p>

                // Segmented Pill: Sign In | Sign Up
                <div
                    style="display:grid;grid-template-columns:1fr 1fr;padding:4px;border-radius:999px;background:var(--surface);border:1px solid var(--border);margin-bottom:20px;"
                >
                    <button
                        type="button"
                        style=move || if !is_sign_up.get() {
                            "padding:11px;border-radius:999px;background:var(--cream);color:var(--ink);font-weight:700;font-size:13.5px;border:1.4px solid var(--accent);"
                        } else {
                            "padding:11px;border-radius:999px;color:var(--text-secondary);font-weight:600;font-size:13.5px;"
                        }
                        on:click=move |_| { is_sign_up.set(false); field_error.set(None); }
                    >
                        "Sign In"
                    </button>
                    <button
                        type="button"
                        style=move || if is_sign_up.get() {
                            "padding:11px;border-radius:999px;background:var(--cream);color:var(--ink);font-weight:700;font-size:13.5px;border:1.4px solid var(--accent);"
                        } else {
                            "padding:11px;border-radius:999px;color:var(--text-secondary);font-weight:600;font-size:13.5px;"
                        }
                        on:click=move |_| { is_sign_up.set(true); field_error.set(None); }
                    >
                        "Sign Up"
                    </button>
                </div>

                // Error Banner
                {move || field_error.get().map(|(w, why)| view! {
                    <div class="b-field-error">
                        <MatIcon name="error" size=18 />
                        <div>
                            <div style="font-weight:800;">{format!("WHERE: {}", w)}</div>
                            <div>{why}</div>
                        </div>
                    </div>
                })}

                <form class="col gap-12" on:submit=do_submit>
                    <Show when=move || is_sign_up.get()>
                        <div>
                            <label class="b-field-label">"Full Name"</label>
                            <input
                                type="text"
                                class="b-input b-input-pill"
                                placeholder="Enter your full name"
                                prop:value=move || full_name.get()
                                on:input=move |ev| full_name.set(event_target_value(&ev))
                            />
                        </div>
                    </Show>

                    <div>
                        <label class="b-field-label">"Email"</label>
                        <input
                            type="email"
                            class="b-input b-input-pill"
                            placeholder="Enter your email"
                            prop:value=move || email.get()
                            on:input=move |ev| email.set(event_target_value(&ev))
                        />
                    </div>

                    <div>
                        <label class="b-field-label">"Password"</label>
                        <div style="position:relative;">
                            <input
                                type=move || if show_pw.get() { "text" } else { "password" }
                                class="b-input b-input-pill"
                                style="padding-right:48px;"
                                placeholder="••••••••"
                                prop:value=move || password.get()
                                on:input=move |ev| password.set(event_target_value(&ev))
                            />
                            <button
                                type="button"
                                style="position:absolute;right:14px;top:50%;transform:translateY(-50%);color:var(--text-muted);"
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
                                class="b-input b-input-pill"
                                placeholder="Type it again"
                                prop:value=move || confirm_pw.get()
                                on:input=move |ev| confirm_pw.set(event_target_value(&ev))
                            />
                        </div>
                    </Show>

                    <Show when=move || !is_sign_up.get()>
                        <div style="text-align:right;">
                            <button
                                type="button"
                                class="text-sec"
                                style="font-size:13px;font-weight:600;"
                                on:click=move |_| ctx.open_modal(ActiveModal::ForgotPassword)
                            >
                                "Forgot password?"
                            </button>
                        </div>
                    </Show>

                    // Primary Pill CTA
                    <button
                        type="submit"
                        disabled=move || loading.get()
                        style="width:100%;height:58px;border-radius:999px;background:var(--cream);color:var(--ink);padding:0 8px 0 24px;display:flex;align-items:center;justify-content:space-between;font-size:16px;font-weight:700;margin-top:6px;"
                    >
                        <span>
                            {move || if loading.get() {
                                "Please wait..."
                            } else if is_sign_up.get() {
                                "Create account"
                            } else {
                                "Log in"
                            }}
                        </span>
                        <span style="width:44px;height:44px;border-radius:50%;background:var(--accent);color:var(--ink);display:flex;align-items:center;justify-content:center;">
                            <MatIcon name="north_east" size=20 />
                        </span>
                    </button>
                </form>

                // Face ID Banner
                <div
                    class="row-between mt-16"
                    style="background:linear-gradient(135deg,#C46B5C,#E88B42);border-radius:24px;padding:18px 20px;color:#1A110C;cursor:pointer;"
                    on:click=do_face_id
                >
                    <div>
                        <div style="font-size:17px;font-weight:800;">"Continue with Face ID"</div>
                        <div style="font-size:12.5px;opacity:0.76;">"Skip the password next time"</div>
                    </div>
                    <MatIcon name="center_focus_weak" size=28 color="#1A110C" />
                </div>

                // Instant Demo Mode CTA
                <button
                    class="btn-secondary w-full btn-pill mt-12"
                    on:click=do_demo
                >
                    <MatIcon name="play_arrow" size=18 color="var(--accent-ink)" />
                    "Try Instant Demo Mode"
                </button>

                // Footer Toggle
                <div style="text-align:center;margin-top:16px;font-size:13px;" class="text-sec">
                    {move || if is_sign_up.get() {
                        view! {
                            <span>"Already have an account? "</span>
                            <button style="font-weight:800;color:var(--text-primary);" on:click=move |_| is_sign_up.set(false)>"Log in"</button>
                        }.into_any()
                    } else {
                        view! {
                            <span>"Don't have an account? "</span>
                            <button style="font-weight:800;color:var(--text-primary);" on:click=move |_| is_sign_up.set(true)>"Sign up"</button>
                        }.into_any()
                    }}
                </div>
            </div>
        </div>
    }
}

/// 3-Step Forgot Password Recovery Sheet (`_ForgotPasswordSheet`).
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
                ctx.toast_success("Verification PIN sent! Check your inbox.");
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
            ctx.toast_error("Enter the 6-digit PIN.");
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
                    ctx.toast_error("Invalid PIN code. Please try again.");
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
                    ctx.toast_error("Failed to update password.");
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
            <div class="modal-sheet" style="max-width:460px;" on:click=|ev| ev.stop_propagation()>
                <div class="row-between mb-16">
                    <div style="font-size:19px;font-weight:800;">"Reset Password"</div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>

                {move || match step.get() {
                    1 => view! {
                        <div class="col gap-12">
                            <div class="text-sec" style="font-size:13px;">
                                "We'll send a 6-digit security PIN to verify your identity."
                            </div>
                            <input
                                type="email"
                                class="b-input"
                                placeholder="name@domain.com"
                                prop:value=move || email.get()
                                on:input=move |ev| email.set(event_target_value(&ev))
                            />
                            <button class="btn-accent w-full btn-pill" disabled=move || busy.get() on:click=send_pin>
                                {move || if busy.get() { "Sending..." } else { "Send Security PIN" }}
                            </button>
                        </div>
                    }.into_any(),
                    2 => view! {
                        <div class="col gap-12">
                            <div class="text-sec" style="font-size:13px;">
                                {format!("Enter the 6-digit PIN sent from bluppbluppfinance@gmail.com to {}.", email.get())}
                            </div>
                            <input
                                type="text"
                                maxlength="6"
                                class="b-input mono"
                                style="text-align:center;font-size:22px;letter-spacing:0.35em;"
                                placeholder="000000"
                                prop:value=move || pin.get()
                                on:input=move |ev| pin.set(event_target_value(&ev))
                            />
                            <button class="btn-accent w-full btn-pill" disabled=move || busy.get() on:click=verify_pin>
                                "Verify PIN"
                            </button>
                            <button class="btn-secondary w-full btn-pill" on:click=move |_| step.set(1)>
                                "Change Email"
                            </button>
                        </div>
                    }.into_any(),
                    3 => view! {
                        <div class="col gap-12">
                            <label class="b-field-label">"New Password"</label>
                            <input
                                type="password"
                                class="b-input"
                                placeholder="At least 6 characters"
                                prop:value=move || new_pw.get()
                                on:input=move |ev| new_pw.set(event_target_value(&ev))
                            />
                            <label class="b-field-label">"Confirm Password"</label>
                            <input
                                type="password"
                                class="b-input"
                                placeholder="Confirm new password"
                                prop:value=move || confirm_pw.get()
                                on:input=move |ev| confirm_pw.set(event_target_value(&ev))
                            />
                            <button class="btn-accent w-full btn-pill" disabled=move || busy.get() on:click=update_pw>
                                "Update Password"
                            </button>
                        </div>
                    }.into_any(),
                    _ => view! {
                        <div class="col gap-12" style="align-items:center;text-align:center;padding:12px 0;">
                            <div class="b-icon-tile" style="width:54px;height:54px;border-radius:50%;background:rgba(16,185,129,0.18);color:var(--emerald);">
                                <MatIcon name="check" size=28 />
                            </div>
                            <div style="font-size:19px;font-weight:800;">"Password Updated!"</div>
                            <div class="text-sec" style="font-size:13px;">"You can now sign in with your new password."</div>
                            <button class="btn-accent w-full btn-pill" on:click=move |_| ctx.close_modal()>
                                "Back to Sign In"
                            </button>
                        </div>
                    }.into_any(),
                }}
            </div>
        </div>
    }
}

/// Sign-Up Email OTP Verification Sheet (`_SignUpVerificationSheet`).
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
            ctx.toast_error("Enter the 6-digit verification code.");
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
                        ctx.toast_success("Email verified! Welcome to Blupp.");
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
            <div class="modal-sheet" style="max-width:440px;" on:click=|ev| ev.stop_propagation()>
                <div class="row-between mb-14">
                    <div style="font-size:19px;font-weight:800;">"Verify Your Email"</div>
                    <button class="btn-icon" on:click=move |_| ctx.close_modal()>
                        <MatIcon name="close" size=18 />
                    </button>
                </div>
                <p class="text-sec" style="font-size:13px;margin:0 0 14px;">
                    {format!("Enter the 6-digit code sent from bluppbluppfinance@gmail.com to {}.", email)}
                </p>
                <input
                    type="text"
                    maxlength="6"
                    class="b-input mono mb-14"
                    style="text-align:center;font-size:22px;letter-spacing:0.35em;"
                    placeholder="000000"
                    prop:value=move || token.get()
                    on:input=move |ev| token.set(event_target_value(&ev))
                />
                <button class="btn-accent w-full btn-pill" disabled=move || busy.get() on:click=on_verify>
                    {move || if busy.get() { "Verifying..." } else { "Verify & Complete Signup" }}
                </button>
            </div>
        </div>
    }
}
