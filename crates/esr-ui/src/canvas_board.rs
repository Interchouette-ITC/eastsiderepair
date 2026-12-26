use std::cell::RefCell;
use std::rc::Rc;

use esr_core::board::{PartKind, Side};
use esr_core::game::{Session, Tool};
use leptos::prelude::*;
use wasm_bindgen::JsCast;
use web_sys::{CanvasRenderingContext2d, HtmlCanvasElement, PointerEvent};

use crate::storage::{now_ms, spawn_raf};

const BW: f64 = 1000.0;
const BH: f64 = 620.0;

#[derive(Clone)]
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f64,
    kind: u8,
}

#[component]
pub fn BoardCanvas(session: RwSignal<Option<Session>>) -> impl IntoView {
    let canvas_ref = NodeRef::<leptos::html::Canvas>::new();
    let particles = Rc::new(RefCell::new(Vec::<Particle>::new()));
    let started = Rc::new(RefCell::new(false));

    Effect::new({
        let particles = particles.clone();
        let started = started.clone();
        move |_| {
            let Some(canvas) = canvas_ref.get() else {
                return;
            };
            if *started.borrow() {
                return;
            }
            *started.borrow_mut() = true;
            let canvas: HtmlCanvasElement = canvas;
            let particles = particles.clone();
            let mut last = now_ms();
            spawn_raf(move |_t| {
                let now = now_ms();
                let dt = ((now - last) / 1000.0).clamp(0.0, 0.05);
                last = now;
                if !canvas.is_connected() {
                    return;
                }
                if let Some(s) = session.try_get_untracked().flatten() {
                    spawn_from_session(&s, &mut particles.borrow_mut());
                    step_particles(&mut particles.borrow_mut(), dt);
                    draw_board(&canvas, &s, &particles.borrow(), now);
                }
            });
        }
    });

    let on_pointer = move |e: PointerEvent| {
        let Some(canvas) = canvas_ref.get() else {
            return;
        };
        let canvas: HtmlCanvasElement = canvas;
        let rect = canvas.get_bounding_client_rect();
        let x = (e.client_x() as f64 - rect.left()) / rect.width() * BW;
        let y = (e.client_y() as f64 - rect.top()) / rect.height() * BH;
        session.update(|slot| {
            if let Some(s) = slot {
                if let Some(id) = hit_part(s, x, y) {
                    s.select(&id);
                }
            }
        });
    };

    view! {
        <canvas
            class="board-canvas"
            node_ref=canvas_ref
            width="1000"
            height="620"
            on:pointerdown=on_pointer
        ></canvas>
    }
}

fn hit_part(s: &Session, x: f64, y: f64) -> Option<String> {
    s.board
        .parts
        .iter()
        .rev()
        .find(|p| {
            p.side == s.side
                && x >= p.x as f64
                && x <= (p.x + p.w) as f64
                && y >= p.y as f64
                && y <= (p.y + p.h) as f64
        })
        .map(|p| p.id.clone())
}

fn spawn_from_session(s: &Session, particles: &mut Vec<Particle>) {
    if s.smoke > 0.05 {
        let (x, y) = part_center(
            s,
            s.selected.as_deref().or(Some(s.case.fault_part.as_str())),
        );
        for _ in 0..2 {
            particles.push(Particle {
                x: x + (js_sys::Math::random() - 0.5) * 18.0,
                y,
                vx: (js_sys::Math::random() - 0.5) * 20.0,
                vy: -30.0 - js_sys::Math::random() * 40.0,
                life: 0.8 + s.smoke as f64,
                kind: 0,
            });
        }
    }
    if s.heating {
        if let Some(id) = &s.selected {
            let (x, y) = part_center(s, Some(id));
            particles.push(Particle {
                x,
                y: y + 8.0,
                vx: (js_sys::Math::random() - 0.5) * 12.0,
                vy: -10.0,
                life: 0.35,
                kind: 1,
            });
        }
    }
    if particles.len() > 220 {
        let extra = particles.len() - 220;
        particles.drain(0..extra);
    }
}

fn step_particles(particles: &mut Vec<Particle>, dt: f64) {
    for p in particles.iter_mut() {
        p.x += p.vx * dt;
        p.y += p.vy * dt;
        p.life -= dt;
        if p.kind == 0 {
            p.vy -= 8.0 * dt;
        }
    }
    particles.retain(|p| p.life > 0.0);
}

fn part_center(s: &Session, id: Option<&str>) -> (f64, f64) {
    if let Some(id) = id {
        if let Some(p) = s.board.part(id) {
            return ((p.x + p.w / 2.0) as f64, (p.y + p.h / 2.0) as f64);
        }
    }
    (500.0, 280.0)
}

fn draw_board(canvas: &HtmlCanvasElement, s: &Session, particles: &[Particle], now: f64) {
    let ctx = match canvas.get_context("2d") {
        Ok(Some(c)) => c.dyn_into::<CanvasRenderingContext2d>().ok(),
        _ => None,
    };
    let Some(ctx) = ctx else {
        return;
    };
    ctx.set_fill_style_str("#05070b");
    ctx.fill_rect(0.0, 0.0, BW, BH);

    let pcb = if s.side == Side::Front {
        "#0d5c3c"
    } else {
        "#0b4a62"
    };
    round_rect(&ctx, 18.0, 18.0, 964.0, 584.0, 16.0, pcb);
    ctx.set_stroke_style_str("rgba(212,177,90,0.35)");
    ctx.set_line_width(2.0);
    ctx.stroke_rect(36.0, 36.0, 928.0, 548.0);

    // copper traces
    ctx.set_stroke_style_str("rgba(180, 140, 60, 0.28)");
    ctx.set_line_width(1.4);
    for i in 0..9 {
        ctx.begin_path();
        ctx.move_to(80.0, 80.0 + i as f64 * 48.0);
        ctx.line_to(900.0, 90.0 + i as f64 * 46.0);
        ctx.stroke();
    }

    let thermal = s.tool == Tool::Thermal || s.injecting;
    for p in s.board.parts.iter().filter(|p| p.side == s.side) {
        let burned = s.burned.contains(&p.id);
        let removed = s.removed.contains(&p.id) && !s.replaced.contains(&p.id);
        let temp = s.temp_of(&p.id);
        let selected = s.selected.as_deref() == Some(p.id.as_str());
        let fill = part_color(p.kind, burned, removed, temp, thermal);
        round_rect(
            &ctx, p.x as f64, p.y as f64, p.w as f64, p.h as f64, 3.0, fill,
        );
        if selected {
            ctx.set_stroke_style_str("#99eeff");
            ctx.set_line_width(2.5);
            ctx.set_shadow_color("#99eeff");
            ctx.set_shadow_blur(10.0);
            ctx.stroke_rect(
                p.x as f64 - 2.0,
                p.y as f64 - 2.0,
                p.w as f64 + 4.0,
                p.h as f64 + 4.0,
            );
            ctx.set_shadow_blur(0.0);
        }
        if temp > 80.0 {
            let glow = ((temp - 80.0) / 300.0).clamp(0.0, 0.55);
            ctx.set_fill_style_str(&format!("rgba(255,90,40,{glow})"));
            ctx.fill_rect(p.x as f64, p.y as f64, p.w as f64, p.h as f64);
        }
        ctx.set_fill_style_str("#f4efe4");
        ctx.set_font("11px sans-serif");
        let _ = ctx.fill_text(&p.label, p.x as f64 + 3.0, p.y as f64 + 13.0);
        if s.overlay {
            ctx.set_fill_style_str("#ffbf3c");
            ctx.set_font("9px sans-serif");
            let _ = ctx.fill_text(&p.rail, p.x as f64 + 3.0, (p.y + p.h) as f64 - 4.0);
        }
        if s.flux.contains(&p.id) {
            ctx.set_fill_style_str("rgba(180,255,160,0.28)");
            ctx.fill_rect(p.x as f64, p.y as f64, p.w as f64, p.h as f64);
        }
    }

    if s.heating {
        if let Some(id) = &s.selected {
            let (x, y) = part_center(s, Some(id));
            let pulse = 18.0 + (now / 80.0).sin() * 4.0;
            ctx.set_stroke_style_str("rgba(255,160,80,0.7)");
            ctx.set_line_width(2.0);
            ctx.begin_path();
            let _ = ctx.arc(x, y, pulse, 0.0, std::f64::consts::TAU);
            ctx.stroke();
        }
    }

    for p in particles {
        let a = p.life.clamp(0.0, 1.0);
        if p.kind == 0 {
            ctx.set_fill_style_str(&format!("rgba(190,190,190,{})", a * 0.45));
            ctx.begin_path();
            let _ = ctx.arc(p.x, p.y, 8.0 + (1.0 - a) * 10.0, 0.0, std::f64::consts::TAU);
            ctx.fill();
        } else {
            ctx.set_fill_style_str(&format!("rgba(255,170,70,{})", a));
            ctx.fill_rect(p.x, p.y, 2.0, 2.0);
        }
    }

    ctx.set_fill_style_str("#d4b15a");
    ctx.set_font("13px sans-serif");
    let side = if s.side == Side::Front {
        "FRONT"
    } else {
        "BACK"
    };
    let _ = ctx.fill_text(&format!("{} · {side}", s.board.model), 40.0, 34.0);
}

fn part_color(
    kind: PartKind,
    burned: bool,
    removed: bool,
    temp: f32,
    thermal: bool,
) -> &'static str {
    if burned {
        return "#2a1210";
    }
    if removed {
        return "#1a3328";
    }
    if thermal {
        return if temp > 70.0 {
            "#ff5a4f"
        } else if temp > 40.0 {
            "#ffbf3c"
        } else {
            "#1a3a6a"
        };
    }
    match kind {
        PartKind::GpuDie => "#1b1f2a",
        PartKind::Vram => "#243044",
        PartKind::Mosfet => "#3a2a18",
        PartKind::Capacitor => "#6b5a2a",
        PartKind::Inductor => "#4a4030",
        PartKind::Pwm => "#2c2440",
        PartKind::Bios => "#203040",
        PartKind::PcieSlot => "#c9a227",
        PartKind::PowerConnector => "#222222",
        PartKind::Shunt => "#555555",
        PartKind::Crystal => "#888888",
        PartKind::Fuse => "#c8c2b0",
        PartKind::Regulator => "#2a3348",
        PartKind::Resistor => "#3d3428",
    }
}

fn round_rect(ctx: &CanvasRenderingContext2d, x: f64, y: f64, w: f64, h: f64, r: f64, fill: &str) {
    ctx.begin_path();
    ctx.move_to(x + r, y);
    ctx.line_to(x + w - r, y);
    ctx.quadratic_curve_to(x + w, y, x + w, y + r);
    ctx.line_to(x + w, y + h - r);
    ctx.quadratic_curve_to(x + w, y + h, x + w - r, y + h);
    ctx.line_to(x + r, y + h);
    ctx.quadratic_curve_to(x, y + h, x, y + h - r);
    ctx.line_to(x, y + r);
    ctx.quadratic_curve_to(x, y, x + r, y);
    ctx.close_path();
    ctx.set_fill_style_str(fill);
    ctx.fill();
}
