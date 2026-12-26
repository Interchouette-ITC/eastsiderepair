use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*

    mod.widgets.BenchKnobBase = #(BenchKnob::register_widget(vm))
    mod.widgets.BenchKnob = set_type_default() do mod.widgets.BenchKnobBase {
        width: 78
        height: 92
        draw_knob +: {
            angle: uniform(0.7)
            fill: uniform(0.0)
            glow: uniform(0.55)
            accent: uniform(vec4(1.0, 0.62, 0.42, 1.0))
            pixel: fn() {
                let p = self.pos * self.rect_size
                let c = vec2(self.rect_size.x * 0.5, 34.0)
                let q = p - c
                let d = length(q) - 26.0
                let ang = atan2(q.y, q.x)
                let needle = abs(ang - self.angle)
                let start = -2.35
                let swept = ang - start
                let span = self.fill * 4.7
                let on_arc = step(0.0, swept) * step(swept, span)
                let ring = smoothstep(2.4, 0.0, abs(d))
                let arc = on_arc * smoothstep(3.2, 0.4, abs(length(q) - 30.0))
                let body = smoothstep(1.5, -1.5, d)
                let halo = self.glow * smoothstep(10.0, 0.0, abs(d))
                let tick = smoothstep(0.18, 0.0, needle) * smoothstep(-4.0, 2.0, d) * body
                let ink = mix(vec3(0.16, 0.17, 0.2), self.accent.xyz, tick)
                let rgb = ink + self.accent.xyz * (halo * 0.9 + arc) + vec3(ring, ring, ring) * 0.35
                return vec4(rgb, max(max(body, halo * 0.7), arc))
            }
        }
    }

    mod.widgets.MeterFaceBase = #(MeterFace::register_widget(vm))
    mod.widgets.MeterFace = set_type_default() do mod.widgets.MeterFaceBase {
        width: Fill
        height: 168
        draw_bg +: {
            pixel: fn() {
                let p = self.pos * self.rect_size
                let bezel = step(0.0, p.x) * step(0.0, p.y)
                let lcd = step(8.0, p.x) * step(8.0, p.y) * step(p.x, self.rect_size.x - 8.0) * step(p.y, 78.0)
                let body = mix(vec3(0.08, 0.09, 0.11), vec3(0.04, 0.14, 0.07), lcd)
                return vec4(body * bezel, 1.0)
            }
        }
        draw_seg +: {
            lit: uniform(1.0)
            pixel: fn() {
                let ink = mix(vec3(0.05, 0.12, 0.06), vec3(0.55, 1.0, 0.62), self.lit)
                return vec4(ink, 1.0)
            }
        }
        draw_dial +: {
            mode: uniform(0.0)
            pixel: fn() {
                let p = self.pos * self.rect_size
                let c = vec2(self.rect_size.x * 0.5, self.rect_size.y * 0.5)
                let q = p - c
                let d = length(q)
                let body = smoothstep(28.0, 26.0, d)
                let ang = atan2(q.y, q.x)
                let needle_ang = -2.2 + self.mode * 2.2
                let needle = smoothstep(0.22, 0.0, abs(ang - needle_ang)) * smoothstep(24.0, 8.0, d)
                let rgb = mix(vec3(0.18, 0.16, 0.12), vec3(0.95, 0.78, 0.28), needle)
                return vec4(rgb, body)
            }
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct BenchKnob {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[redraw]
    #[rust]
    area: Area,
    #[live]
    draw_knob: DrawQuad,
    #[live]
    draw_text: DrawText,
    #[live]
    label: String,
    #[live]
    unit: String,
    #[live]
    min: f64,
    #[live]
    max: f64,
    #[rust]
    value: f64,
    #[rust]
    dragging: bool,
    #[rust]
    last_y: f64,
}

#[derive(Clone, Debug, Default)]
pub enum KnobAction {
    Changed(f64),
    #[default]
    None,
}

impl BenchKnob {
    pub fn set_value(&mut self, value: f64) {
        self.value = value.clamp(self.min, self.max);
    }

    pub fn changed(&self, actions: &Actions) -> Option<f64> {
        if let Some(item) = actions.find_widget_action(self.widget_uid()) {
            if let KnobAction::Changed(v) = item.cast() {
                return Some(v);
            }
        }
        None
    }
}

impl Widget for BenchKnob {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        let span = (self.max - self.min).max(0.001);
        let t = ((self.value - self.min) / span).clamp(0.0, 1.0) as f32;
        let angle = -2.35 + t * 4.7;
        self.draw_knob.set_uniform(cx, live_id!(angle), &[angle]);
        self.draw_knob.set_uniform(cx, live_id!(fill), &[t]);
        self.draw_knob.draw_abs(cx, rect);
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 4.0, rect.pos.y + 64.0),
            &format!("{} {:.0}{}", self.label, self.value, self.unit),
        );
        self.area = self.draw_knob.area();
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        match event.hits(cx, self.area) {
            Hit::FingerDown(fe) => {
                self.dragging = true;
                self.last_y = fe.abs.y;
            }
            Hit::FingerMove(fe) if self.dragging => {
                let dy = self.last_y - fe.abs.y;
                self.last_y = fe.abs.y;
                let span = self.max - self.min;
                self.value = (self.value + dy * span / 140.0).clamp(self.min, self.max);
                cx.widget_action(self.uid, KnobAction::Changed(self.value));
                self.area.redraw(cx);
            }
            Hit::FingerUp(_) => self.dragging = false,
            _ => {}
        }
    }
}

#[derive(Script, ScriptHook, Widget)]
pub struct MeterFace {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[redraw]
    #[rust]
    area: Area,
    #[live]
    draw_bg: DrawQuad,
    #[live]
    draw_seg: DrawQuad,
    #[live]
    draw_dial: DrawQuad,
    #[live]
    draw_text: DrawText,
    #[rust]
    reading: String,
    #[rust]
    mode: String,
    #[rust]
    amps: String,
}

impl MeterFace {
    pub fn set_readout(&mut self, reading: String, mode: String, amps: String) {
        self.reading = reading;
        self.mode = mode;
        self.amps = amps;
    }
}

impl Widget for MeterFace {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        self.draw_bg.draw_abs(cx, rect);
        let digits: String = self
            .reading
            .chars()
            .filter(|ch| ch.is_ascii_digit() || *ch == '.' || *ch == '-')
            .take(6)
            .collect();
        let shown = if self.reading.is_empty() || self.reading == "----" {
            "----".to_string()
        } else if digits.is_empty() {
            self.reading.clone()
        } else {
            digits
        };
        let mut slot = 0.0;
        for ch in shown.chars() {
            if ch == '.' {
                self.draw_seg.set_uniform(cx, live_id!(lit), &[1.0]);
                self.draw_seg.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(rect.pos.x + 14.0 + slot * 28.0, rect.pos.y + 46.0),
                        size: dvec2(4.0, 4.0),
                    },
                );
                slot += 0.45;
                continue;
            }
            draw_digit(
                cx,
                &mut self.draw_seg,
                rect.pos.x + 14.0 + slot * 28.0,
                rect.pos.y + 16.0,
                ch,
            );
            slot += 1.0;
        }
        if !self.reading.is_empty() && self.reading != "----" {
            self.draw_text.draw_abs(
                cx,
                dvec2(rect.pos.x + 14.0, rect.pos.y + 58.0),
                &self.reading,
            );
        }
        let unit = if self.reading.contains('Ω') {
            "Ω"
        } else if self.reading.contains('V') {
            "V"
        } else if self.mode == "DIODE" {
            "V diode"
        } else {
            self.mode.as_str()
        };
        self.draw_text
            .draw_abs(cx, dvec2(rect.pos.x + 190.0, rect.pos.y + 28.0), unit);
        if self.mode == "Ω" && self.reading.contains("0.") {
            self.draw_text
                .draw_abs(cx, dvec2(rect.pos.x + 190.0, rect.pos.y + 48.0), "♪ beep");
        }
        let mode_u = match self.mode.as_str() {
            "Ω" => 0.0,
            "DIODE" => 1.0,
            _ => 2.0,
        };
        self.draw_dial.set_uniform(cx, live_id!(mode), &[mode_u]);
        self.draw_dial.draw_abs(
            cx,
            Rect {
                pos: dvec2(rect.pos.x + rect.size.x - 78.0, rect.pos.y + 88.0),
                size: dvec2(64.0, 64.0),
            },
        );
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 16.0, rect.pos.y + 96.0),
            &format!("{}   {}", self.mode, self.amps),
        );
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 16.0, rect.pos.y + 124.0),
            "Ω   diode   V",
        );
        self.area = self.draw_bg.area();
        DrawStep::done()
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}
}

fn draw_digit(cx: &mut Cx2d, seg: &mut DrawQuad, x: f64, y: f64, ch: char) {
    let bits = match ch {
        '0' => 0b1111110,
        '1' => 0b0110000,
        '2' => 0b1101101,
        '3' => 0b1111001,
        '4' => 0b0110011,
        '5' => 0b1011011,
        '6' => 0b1011111,
        '7' => 0b1110000,
        '8' => 0b1111111,
        '9' => 0b1111011,
        '-' => 0b0000001,
        _ => 0,
    };
    let places = [
        (4.0, 0.0, 16.0, 3.0, 0b1000000),
        (18.0, 3.0, 3.0, 14.0, 0b0100000),
        (18.0, 19.0, 3.0, 14.0, 0b0010000),
        (4.0, 32.0, 16.0, 3.0, 0b0001000),
        (1.0, 19.0, 3.0, 14.0, 0b0000100),
        (1.0, 3.0, 3.0, 14.0, 0b0000010),
        (4.0, 16.0, 16.0, 3.0, 0b0000001),
    ];
    for (dx, dy, w, h, mask) in places {
        let lit = if bits & mask != 0 { 1.0 } else { 0.12 };
        seg.set_uniform(cx, live_id!(lit), &[lit]);
        seg.draw_abs(
            cx,
            Rect {
                pos: dvec2(x + dx, y + dy),
                size: dvec2(w, h),
            },
        );
    }
}

pub trait PanelWidgetExt {
    fn set_knob_value(&self, value: f64);
    fn knob_changed(&self, actions: &Actions) -> Option<f64>;
    fn set_meter(&self, reading: String, mode: String, amps: String);
}

impl PanelWidgetExt for WidgetRef {
    fn set_knob_value(&self, value: f64) {
        if let Some(mut knob) = self.borrow_mut::<BenchKnob>() {
            knob.set_value(value);
        }
    }

    fn knob_changed(&self, actions: &Actions) -> Option<f64> {
        self.borrow::<BenchKnob>()
            .and_then(|knob| knob.changed(actions))
    }

    fn set_meter(&self, reading: String, mode: String, amps: String) {
        if let Some(mut meter) = self.borrow_mut::<MeterFace>() {
            meter.set_readout(reading, mode, amps);
        }
    }
}
