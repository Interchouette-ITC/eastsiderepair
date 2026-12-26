use std::cell::RefCell;
use std::rc::Rc;

use esr_core::Progress;
use wasm_bindgen::closure::Closure;
use wasm_bindgen::JsCast;
use web_sys::window;

const KEY: &str = "eastsiderepair.progress.v1";

pub fn load_progress() -> Progress {
    let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) else {
        return Progress::new();
    };
    match storage.get_item(KEY) {
        Ok(Some(raw)) => serde_json::from_str(&raw).unwrap_or_else(|_| Progress::new()),
        _ => Progress::new(),
    }
}

pub fn save_progress(progress: &Progress) {
    let Ok(raw) = serde_json::to_string(progress) else {
        return;
    };
    if let Some(storage) = window().and_then(|w| w.local_storage().ok().flatten()) {
        let _ = storage.set_item(KEY, &raw);
    }
    store_tauri_save(raw);
}

fn tauri_invoke(command: &str, args: &js_sys::Object) -> Option<js_sys::Promise> {
    let window = window()?;
    let tauri = js_sys::Reflect::get(&window, &"__TAURI__".into()).ok()?;
    if tauri.is_undefined() || tauri.is_null() {
        return None;
    }
    let core = js_sys::Reflect::get(&tauri, &"core".into()).ok()?;
    let invoke = js_sys::Reflect::get(&core, &"invoke".into()).ok()?;
    let invoke = invoke.dyn_into::<js_sys::Function>().ok()?;
    invoke
        .call2(&core, &command.into(), args)
        .ok()?
        .dyn_into::<js_sys::Promise>()
        .ok()
}

fn store_tauri_save(raw: String) {
    let args = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&args, &"raw".into(), &raw.into());
    let _ = tauri_invoke("store_save", &args);
}

pub async fn load_tauri_save() -> Option<Progress> {
    let promise = tauri_invoke("load_save", &js_sys::Object::new())?;
    let value = wasm_bindgen_futures::JsFuture::from(promise).await.ok()?;
    let raw = value.as_string()?;
    serde_json::from_str(&raw).ok()
}

pub fn launch_native_bench(case_id: &str, screens: u8) -> bool {
    let Some(window) = window() else {
        return false;
    };
    let Ok(tauri) = js_sys::Reflect::get(&window, &"__TAURI__".into()) else {
        return false;
    };
    if tauri.is_undefined() || tauri.is_null() {
        return false;
    }
    let Ok(core) = js_sys::Reflect::get(&tauri, &"core".into()) else {
        return false;
    };
    let Ok(invoke) = js_sys::Reflect::get(&core, &"invoke".into()) else {
        return false;
    };
    let Ok(invoke) = invoke.dyn_into::<js_sys::Function>() else {
        return false;
    };
    let args = js_sys::Object::new();
    let _ = js_sys::Reflect::set(&args, &"caseId".into(), &case_id.into());
    let _ = js_sys::Reflect::set(&args, &"screens".into(), &screens.into());
    invoke.call2(&core, &"launch_bench".into(), &args).is_ok()
}

pub fn spawn_interval(ms: i32, f: impl FnMut() + 'static) {
    let cb = Closure::wrap(Box::new(f) as Box<dyn FnMut()>);
    if let Some(w) = window() {
        let _ = w.set_interval_with_callback_and_timeout_and_arguments_0(
            cb.as_ref().unchecked_ref(),
            ms,
        );
    }
    cb.forget();
}

pub fn spawn_raf(mut f: impl FnMut(f64) + 'static) {
    type RafSlot = Rc<RefCell<Option<Closure<dyn FnMut(f64)>>>>;
    let slot: RafSlot = Rc::new(RefCell::new(None));
    let slot2 = slot.clone();
    *slot.borrow_mut() = Some(Closure::wrap(Box::new(move |t: f64| {
        f(t);
        if let (Some(w), Some(cb)) = (window(), slot2.borrow().as_ref()) {
            let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
        }
    }) as Box<dyn FnMut(f64)>));
    let first = slot.borrow();
    if let (Some(w), Some(cb)) = (window(), first.as_ref()) {
        let _ = w.request_animation_frame(cb.as_ref().unchecked_ref());
    }
}

pub fn now_ms() -> f64 {
    window()
        .and_then(|w| w.performance())
        .map(|p| p.now())
        .unwrap_or(0.0)
}
