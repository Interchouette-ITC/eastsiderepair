use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement};

use crate::storage::spawn_raf;

#[component]
pub fn Knob(
    label: Signal<String>,
    value: Signal<f32>,
    min: f32,
    max: f32,
    unit: &'static str,
    accent: &'static str,
    on_change: Callback<f32>,
) -> impl IntoView {
    let dragging = RwSignal::new(false);
    let last_y = RwSignal::new(0.0f32);

    let angle = move || {
        let t = ((value.get() - min) / (max - min)).clamp(0.0, 1.0);
        -135.0 + t * 270.0
    };

    view! {
        <div class="knob-wrap">
            <div
                class="knob"
                style=move || format!("--accent:{accent}; --angle:{}deg", angle())
                on:pointerdown=move |e| {
                    dragging.set(true);
                    last_y.set(e.client_y() as f32);
                    if let Some(t) = e.target() {
                        if let Ok(el) = t.dyn_into::<web_sys::Element>() {
                            let _ = el.set_pointer_capture(e.pointer_id());
                        }
                    }
                }
                on:pointermove=move |e| {
                    if !dragging.get() {
                        return;
                    }
                    let y = e.client_y() as f32;
                    let dy = last_y.get() - y;
                    last_y.set(y);
                    let span = max - min;
                    let next = (value.get_untracked() + dy * span / 180.0).clamp(min, max);
                    on_change.run(next);
                }
                on:pointerup=move |_| dragging.set(false)
                on:pointercancel=move |_| dragging.set(false)
            >
                <div class="knob-cap"></div>
                <div class="knob-tick"></div>
            </div>
            <div class="knob-label">{move || label.get()}</div>
            <div class="knob-value">{move || format!("{:.0}{unit}", value.get())}</div>
        </div>
    }
}

#[component]
pub fn SevenSeg(text: Signal<String>, tone: &'static str) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let shown = RwSignal::new(String::from("----"));

    Effect::new(move |_| {
        let target = text.get();
        shown.set(target);
    });

    let started = StoredValue::new(false);
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        if started.get_value() {
            return;
        }
        started.set_value(true);
        let canvas: HtmlCanvasElement = canvas;
        spawn_raf({
            let canvas = canvas.clone();
            move |_t| {
                if !canvas.is_connected() {
                    return;
                }
                if let Some(text) = shown.try_get_untracked() {
                    draw_seven_seg(&canvas, &text, tone);
                }
            }
        });
    });

    view! {
        <canvas class="seg-canvas" node_ref=canvas_ref width="280" height="72"></canvas>
    }
}

fn draw_seven_seg(canvas: &HtmlCanvasElement, text: &str, tone: &str) {
    let ctx = match canvas.get_context("2d") {
        Ok(Some(c)) => c.dyn_into::<CanvasRenderingContext2d>().ok(),
        _ => None,
    };
    let Some(ctx) = ctx else {
        return;
    };
    let w = canvas.width() as f64;
    let h = canvas.height() as f64;
    ctx.set_fill_style_str("#07140c");
    ctx.fill_rect(0.0, 0.0, w, h);
    ctx.set_fill_style_str(tone);
    ctx.set_font("700 36px 'Courier New', monospace");
    ctx.set_shadow_color(tone);
    ctx.set_shadow_blur(12.0);
    let _ = ctx.fill_text(text, 14.0, 48.0);
    ctx.set_shadow_blur(0.0);
}

#[component]
pub fn Ammeter(amps: Signal<f32>, max: f32) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let needle = RwSignal::new(0.0f32);

    let started = StoredValue::new(false);
    Effect::new(move |_| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        if started.get_value() {
            return;
        }
        started.set_value(true);
        let canvas: HtmlCanvasElement = canvas;
        spawn_raf({
            let canvas = canvas.clone();
            move |_t| {
                if !canvas.is_connected() {
                    return;
                }
                let (Some(target), Some(cur)) =
                    (amps.try_get_untracked(), needle.try_get_untracked())
                else {
                    return;
                };
                let next = cur + (target - cur) * 0.18;
                needle.set(next);
                draw_ammeter(&canvas, next, max);
            }
        });
    });

    view! {
        <canvas class="ammeter" node_ref=canvas_ref width="220" height="130"></canvas>
    }
}

fn draw_ammeter(canvas: &HtmlCanvasElement, amps: f32, max: f32) {
    let ctx = match canvas.get_context("2d") {
        Ok(Some(c)) => c.dyn_into::<CanvasRenderingContext2d>().ok(),
        _ => None,
    };
    let Some(ctx) = ctx else {
        return;
    };
    let w = canvas.width() as f64;
    let h = canvas.height() as f64;
    ctx.set_fill_style_str("#0b0d12");
    ctx.fill_rect(0.0, 0.0, w, h);
    let cx = w / 2.0;
    let cy = h - 18.0;
    ctx.set_stroke_style_str("#3a4254");
    ctx.set_line_width(8.0);
    ctx.begin_path();
    let _ = ctx.arc(cx, cy, 78.0, std::f64::consts::PI, 0.0);
    ctx.stroke();
    ctx.set_stroke_style_str("#ff99aa");
    ctx.set_line_width(3.0);
    ctx.begin_path();
    let t = (amps / max).clamp(0.0, 1.0) as f64;
    let _ = ctx.arc(
        cx,
        cy,
        78.0,
        std::f64::consts::PI,
        std::f64::consts::PI + t * std::f64::consts::PI,
    );
    ctx.stroke();
    let ang = std::f64::consts::PI + t * std::f64::consts::PI;
    ctx.set_stroke_style_str("#ffe08a");
    ctx.set_line_width(2.0);
    ctx.begin_path();
    ctx.move_to(cx, cy);
    ctx.line_to(cx + ang.cos() * 70.0, cy + ang.sin() * 70.0);
    ctx.stroke();
    ctx.set_fill_style_str("#f4efe4");
    ctx.set_font("12px sans-serif");
    let _ = ctx.fill_text(&format!("{amps:.2} A"), cx - 24.0, cy - 8.0);
}
