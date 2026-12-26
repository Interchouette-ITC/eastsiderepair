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
            glow: uniform(0.55)
            accent: uniform(vec4(1.0, 0.62, 0.42, 1.0))
            pixel: fn() {
                let p = self.pos * self.rect_size
                let c = vec2(self.rect_size.x * 0.5, 34.0)
                let q = p - c
                let d = length(q) - 26.0
                let ang = atan2(q.y, q.x)
                let needle = abs(ang - self.angle)
                let ring = smoothstep(2.0, 0.0, abs(d))
                let body = smoothstep(1.5, -1.5, d)
                let halo = self.glow * smoothstep(10.0, 0.0, abs(d))
                let tick = smoothstep(0.18, 0.0, needle) * smoothstep(-4.0, 2.0, d) * body
                let ink = mix(vec3(0.16, 0.17, 0.2), self.accent.xyz, tick)
                let rgb = ink + self.accent.xyz * halo * 0.9 + vec3(ring, ring, ring) * 0.35
                return vec4(rgb, max(body, halo * 0.7))
            }
        }
    }

    mod.widgets.MeterFaceBase = #(MeterFace::register_widget(vm))
    mod.widgets.MeterFace = set_type_default() do mod.widgets.MeterFaceBase {
        width: Fill
        height: 150
        draw_bg +: {
            pixel: fn() {
                let p = self.pos * self.rect_size
                let bezel = step(0.0, p.x) * step(0.0, p.y)
                let lcd = step(8.0, p.x) * step(8.0, p.y) * step(p.x, self.rect_size.x - 8.0) * step(p.y, 62.0)
                let body = mix(vec3(0.08, 0.09, 0.11), vec3(0.05, 0.16, 0.08), lcd)
                return vec4(body * bezel, 1.0)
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
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 16.0, rect.pos.y + 16.0),
            &self.reading,
        );
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 16.0, rect.pos.y + 48.0),
            &format!("7-SEG  {}", self.reading),
        );
        let dial = match self.mode.as_str() {
            "Ω" => "◉ Ω   ○ diode   ○ V",
            "DIODE" => "○ Ω   ◉ diode   ○ V",
            _ => "○ Ω   ○ diode   ◉ V",
        };
        self.draw_text
            .draw_abs(cx, dvec2(rect.pos.x + 16.0, rect.pos.y + 88.0), dial);
        self.draw_text
            .draw_abs(cx, dvec2(rect.pos.x + 16.0, rect.pos.y + 112.0), &self.amps);
        self.area = self.draw_bg.area();
        DrawStep::done()
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}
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
