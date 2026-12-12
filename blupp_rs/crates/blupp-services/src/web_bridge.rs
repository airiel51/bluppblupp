#[derive(Debug, Clone)]
pub struct PickedImage {
    pub bytes: Vec<u8>,
    pub name: String,
    pub data_url: String,
    pub base64_string: String,
}

#[derive(Debug, Default)]
pub struct SpeechHandle {
    #[cfg(target_arch = "wasm32")]
    inner: Option<wasm_bindgen::JsValue>,
}

#[cfg(target_arch = "wasm32")]
mod wasm_imp {
    use super::{PickedImage, SpeechHandle};
    use base64::Engine;
    use js_sys::{Function, Promise, Reflect, Uint8Array};
    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};
    use wasm_bindgen_futures::JsFuture;

    pub fn current_window_url() -> String {
        web_sys::window()
            .and_then(|w| w.location().href().ok())
            .unwrap_or_default()
    }

    pub fn current_origin() -> String {
        web_sys::window()
            .and_then(|w| w.location().origin().ok())
            .unwrap_or_else(|| "https://bluppblupp.vercel.app".to_string())
    }

    pub fn open_external_url(url: &str) {
        if let Some(win) = web_sys::window() {
            let _ = win.open_with_url_and_target(url, "_blank");
        }
    }

    pub fn set_document_theme(is_dark: bool) {
        if let Some(doc) = web_sys::window().and_then(|w| w.document()) {
            if let Some(root) = doc.document_element() {
                let _ = root.set_attribute("data-theme", if is_dark { "dark" } else { "light" });
            }
        }
    }

    pub async fn copy_to_clipboard(text: &str) -> bool {
        let Some(win) = web_sys::window() else {
            return false;
        };
        let clip = win.navigator().clipboard();
        let promise = clip.write_text(text);
        JsFuture::from(promise).await.is_ok()
    }

    pub async fn read_clipboard_text() -> Option<String> {
        let win = web_sys::window()?;
        let clip = win.navigator().clipboard();
        let promise = clip.read_text();
        JsFuture::from(promise).await.ok()?.as_string()
    }

    /// Calls `window.bluppFaceIdAuth()` (WebAuthn platform authenticator).
    pub async fn authenticate_face_id() -> bool {
        let Some(win) = web_sys::window() else {
            return false;
        };
        let Ok(fn_val) = Reflect::get(&win, &JsValue::from_str("bluppFaceIdAuth")) else {
            return false;
        };
        let Ok(func) = fn_val.dyn_into::<Function>() else {
            return false;
        };
        let Ok(res) = func.call0(&win) else {
            return false;
        };
        let Ok(promise) = res.dyn_into::<Promise>() else {
            return false;
        };
        JsFuture::from(promise)
            .await
            .ok()
            .and_then(|v| v.as_bool())
            .unwrap_or(false)
    }

    /// Triggers an iOS-Safari-safe hidden `<input type="file" accept="image/*">` synchronously
    /// and delivers the picked `PickedImage` to `on_picked`.
    pub fn pick_image_with_callback(
        is_camera: bool,
        on_picked: impl Fn(PickedImage) + 'static,
    ) {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Some(body) = doc.body() else {
            return;
        };
        let Ok(el) = doc.create_element("input") else {
            return;
        };
        let Ok(input) = el.dyn_into::<web_sys::HtmlInputElement>() else {
            return;
        };
        input.set_type("file");
        input.set_accept("image/*");
        if is_camera {
            let _ = input.set_attribute("capture", "environment");
        }
        let _ = input.set_attribute(
            "style",
            "position:fixed;left:-9999px;top:-9999px;opacity:0;pointer-events:none;",
        );
        let _ = body.append_child(&input);

        // Use Rc<dyn Fn(PickedImage)> so callback moves cleanly into FileReader onloadend.
        let handler = std::rc::Rc::new(on_picked);
        let input_c = input.clone();
        let on_change = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
            if let Some(files) = input_c.files() {
                if let Some(file) = files.get(0) {
                    let name = file.name();
                    let mime = if file.type_().is_empty() {
                        "image/png".to_string()
                    } else {
                        file.type_()
                    };
                    if let Ok(reader) = web_sys::FileReader::new() {
                        let reader_c = reader.clone();
                        let handler_c = handler.clone();
                        let onload =
                            Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
                                if let Ok(result) = reader_c.result() {
                                    let arr = Uint8Array::new(&result);
                                    let mut bytes = vec![0u8; arr.length() as usize];
                                    arr.copy_to(&mut bytes);
                                    let b64 =
                                        base64::engine::general_purpose::STANDARD.encode(&bytes);
                                    let data_url = format!("data:{};base64,{}", mime, b64);
                                    handler_c(PickedImage {
                                        bytes,
                                        name: name.clone(),
                                        data_url,
                                        base64_string: b64,
                                    });
                                }
                            }));
                        reader.set_onloadend(Some(onload.as_ref().unchecked_ref()));
                        onload.forget();
                        let _ = reader.read_as_array_buffer(&file);
                    }
                }
            }
            input_c.remove();
        }));

        let _ = input.add_event_listener_with_callback("change", on_change.as_ref().unchecked_ref());
        on_change.forget();
        input.click();
    }

    /// Crops a data URL image into a 240x240 PNG base64 string using an offscreen `<canvas>`.
    pub fn crop_avatar_to_base64(
        data_url: &str,
        zoom: f64,
        offset_x: f64,
        offset_y: f64,
        on_done: impl Fn(String) + 'static,
    ) {
        let Some(doc) = web_sys::window().and_then(|w| w.document()) else {
            return;
        };
        let Ok(img) = web_sys::HtmlImageElement::new() else {
            return;
        };
        let img_c = img.clone();
        let doc_c = doc.clone();
        let cb = std::rc::Rc::new(on_done);
        let onload = Closure::<dyn FnMut(web_sys::Event)>::wrap(Box::new(move |_| {
            let Ok(el) = doc_c.create_element("canvas") else {
                return;
            };
            let Ok(canvas) = el.dyn_into::<web_sys::HtmlCanvasElement>() else {
                return;
            };
            let size = 240u32;
            canvas.set_width(size);
            canvas.set_height(size);
            if let Ok(Some(ctx_obj)) = canvas.get_context("2d") {
                if let Ok(ctx) = ctx_obj.dyn_into::<web_sys::CanvasRenderingContext2d>() {
                    let s = size as f64;
                    ctx.begin_path();
                    let _ = ctx.arc(s / 2.0, s / 2.0, s / 2.0, 0.0, std::f64::consts::TAU);
                    ctx.clip();

                    let iw = img_c.natural_width().max(1) as f64;
                    let ih = img_c.natural_height().max(1) as f64;
                    let base_scale = (s / iw).max(s / ih);
                    let scale = base_scale * zoom.clamp(0.8, 4.0);
                    let dw = iw * scale;
                    let dh = ih * scale;
                    let dx = (s - dw) / 2.0 + offset_x;
                    let dy = (s - dh) / 2.0 + offset_y;
                    let _ = ctx.draw_image_with_html_image_element_and_dw_and_dh(&img_c, dx, dy, dw, dh);
                    if let Ok(out_url) = canvas.to_data_url_with_type("image/png") {
                        let b64 = out_url
                            .split_once(',')
                            .map(|(_, b)| b.to_string())
                            .unwrap_or(out_url);
                        cb(b64);
                    }
                }
            }
        }));
        img.set_onload(Some(onload.as_ref().unchecked_ref()));
        onload.forget();
        img.set_src(data_url);
    }

    pub fn is_speech_supported() -> bool {
        let Some(win) = web_sys::window() else {
            return false;
        };
        let has_std = Reflect::get(&win, &JsValue::from_str("SpeechRecognition"))
            .map(|v| !v.is_undefined() && !v.is_null())
            .unwrap_or(false);
        let has_webkit = Reflect::get(&win, &JsValue::from_str("webkitSpeechRecognition"))
            .map(|v| !v.is_undefined() && !v.is_null())
            .unwrap_or(false);
        has_std || has_webkit
    }

    pub fn start_speech_listening(
        on_result: impl Fn(String, bool) + 'static,
        on_status: impl Fn(bool, Option<String>) + 'static,
    ) -> SpeechHandle {
        let Some(win) = web_sys::window() else {
            on_status(false, Some("Browser window unavailable.".to_string()));
            return SpeechHandle { inner: None };
        };
        let ctor_val = Reflect::get(&win, &JsValue::from_str("SpeechRecognition"))
            .ok()
            .filter(|v| !v.is_undefined() && !v.is_null())
            .or_else(|| {
                Reflect::get(&win, &JsValue::from_str("webkitSpeechRecognition"))
                    .ok()
                    .filter(|v| !v.is_undefined() && !v.is_null())
            });

        let Some(ctor_val) = ctor_val else {
            on_status(
                false,
                Some("Voice recognition is not supported in this browser.".to_string()),
            );
            return SpeechHandle { inner: None };
        };
        let Ok(ctor) = ctor_val.dyn_into::<Function>() else {
            return SpeechHandle { inner: None };
        };
        let Ok(rec) = Reflect::construct(&ctor, &js_sys::Array::new()) else {
            on_status(false, Some("Could not initialize speech recognizer.".to_string()));
            return SpeechHandle { inner: None };
        };

        let _ = Reflect::set(&rec, &JsValue::from_str("continuous"), &JsValue::FALSE);
        let _ = Reflect::set(&rec, &JsValue::from_str("interimResults"), &JsValue::TRUE);
        let _ = Reflect::set(&rec, &JsValue::from_str("lang"), &JsValue::from_str("en-MY"));

        let status_rc = std::rc::Rc::new(on_status);
        let s1 = status_rc.clone();
        let onstart = Closure::<dyn FnMut(JsValue)>::wrap(Box::new(move |_| {
            s1(true, None);
        }));
        let _ = Reflect::set(&rec, &JsValue::from_str("onstart"), onstart.as_ref().unchecked_ref());
        onstart.forget();

        let s2 = status_rc.clone();
        let onerror = Closure::<dyn FnMut(JsValue)>::wrap(Box::new(move |_| {
            s2(false, Some("Microphone access unavailable or denied.".to_string()));
        }));
        let _ = Reflect::set(&rec, &JsValue::from_str("onerror"), onerror.as_ref().unchecked_ref());
        onerror.forget();

        let s3 = status_rc.clone();
        let onend = Closure::<dyn FnMut(JsValue)>::wrap(Box::new(move |_| {
            s3(false, None);
        }));
        let _ = Reflect::set(&rec, &JsValue::from_str("onend"), onend.as_ref().unchecked_ref());
        onend.forget();

        let onresult = Closure::<dyn FnMut(JsValue)>::wrap(Box::new(move |evt: JsValue| {
            let Ok(results) = Reflect::get(&evt, &JsValue::from_str("results")) else {
                return;
            };
            let len = Reflect::get(&results, &JsValue::from_str("length"))
                .ok()
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0) as u32;
            let mut full_text = String::new();
            let mut is_final = false;
            for i in 0..len {
                if let Ok(res_item) = Reflect::get(&results, &JsValue::from_f64(i as f64)) {
                    if Reflect::get(&res_item, &JsValue::from_str("isFinal"))
                        .ok()
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false)
                    {
                        is_final = true;
                    }
                    if let Ok(alt) = Reflect::get(&res_item, &JsValue::from_f64(0.0)) {
                        if let Some(t) = Reflect::get(&alt, &JsValue::from_str("transcript"))
                            .ok()
                            .and_then(|v| v.as_string())
                        {
                            full_text.push_str(&t);
                        }
                    }
                }
            }
            on_result(full_text.trim().to_string(), is_final);
        }));
        let _ = Reflect::set(
            &rec,
            &JsValue::from_str("onresult"),
            onresult.as_ref().unchecked_ref(),
        );
        onresult.forget();

        if let Ok(start_fn) = Reflect::get(&rec, &JsValue::from_str("start")) {
            if let Ok(func) = start_fn.dyn_into::<Function>() {
                let _ = func.call0(&rec);
            }
        }

        SpeechHandle { inner: Some(rec) }
    }

    pub fn stop_speech_listening(handle: &SpeechHandle) {
        if let Some(ref rec) = handle.inner {
            if let Ok(stop_fn) = Reflect::get(rec, &JsValue::from_str("stop")) {
                if let Ok(func) = stop_fn.dyn_into::<Function>() {
                    let _ = func.call0(rec);
                }
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub use wasm_imp::*;

#[cfg(not(target_arch = "wasm32"))]
pub fn current_window_url() -> String {
    String::new()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn current_origin() -> String {
    "https://bluppblupp.vercel.app".to_string()
}

#[cfg(not(target_arch = "wasm32"))]
pub fn open_external_url(_url: &str) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn set_document_theme(_is_dark: bool) {}

#[cfg(not(target_arch = "wasm32"))]
pub fn is_speech_supported() -> bool {
    false
}
