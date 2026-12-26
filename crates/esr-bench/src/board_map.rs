use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*

    mod.widgets.BoardMapBase = #(BoardMap::register_widget(vm))
    mod.widgets.BoardMap = set_type_default() do mod.widgets.BoardMapBase {
        width: Fill
        height: 340
        draw_bg +: {
            color: #x0c1612
        }
        draw_pcb +: {
            pixel: fn() { return vec4(0.08, 0.24, 0.16, 1.0) }
        }
        draw_part +: {
            pixel: fn() { return vec4(0.62, 0.7, 0.78, 1.0) }
        }
        draw_hot +: {
            pixel: fn() { return vec4(1.0, 0.72, 0.18, 1.0) }
        }
        draw_pad +: {
            pixel: fn() { return vec4(0.82, 0.66, 0.28, 1.0) }
        }
    }

    mod.widgets.SchematicBase = #(SchematicView::register_widget(vm))
    mod.widgets.Schematic = set_type_default() do mod.widgets.SchematicBase {
        width: Fill
        height: 150
        draw_bg +: {
            color: #x10141c
        }
        draw_wire +: {
            pixel: fn() { return vec4(0.45, 0.82, 0.6, 1.0) }
        }
        draw_sym +: {
            pixel: fn() { return vec4(0.94, 0.76, 0.4, 1.0) }
        }
    }
}

#[derive(Clone)]
pub struct MapSnapshot {
    pub side_back: bool,
    pub selected: Option<String>,
    pub rail: Option<String>,
    pub fault: String,
    pub parts: Vec<MapPart>,
}

#[derive(Clone)]
pub struct MapPart {
    pub id: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub back: bool,
    pub rail: String,
}

#[derive(Script, ScriptHook, Widget)]
pub struct BoardMap {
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
    draw_pcb: DrawQuad,
    #[live]
    draw_part: DrawQuad,
    #[live]
    draw_hot: DrawQuad,
    #[live]
    draw_pad: DrawQuad,
    #[live]
    draw_text: DrawText,
    #[rust]
    snapshot: Option<MapSnapshot>,
    #[rust]
    zoom: f64,
    #[rust]
    pan: Vec2d,
    #[rust]
    drag: Option<Vec2d>,
    #[rust]
    hover: Option<String>,
}

impl BoardMap {
    pub fn set_snapshot(&mut self, snapshot: MapSnapshot) {
        self.snapshot = Some(snapshot);
        if self.zoom < 0.2 {
            self.zoom = 1.0;
        }
    }
}

impl Widget for BoardMap {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        if rect.size.x < 1.0 || rect.size.y < 1.0 {
            return DrawStep::done();
        }
        if self.zoom < 0.2 {
            self.zoom = 1.0;
        }
        self.draw_bg.draw_abs(cx, rect);
        self.area = self.draw_bg.area();
        let Some(snapshot) = self.snapshot.clone() else {
            return DrawStep::done();
        };
        let side = if snapshot.side_back { "BACK" } else { "FRONT" };
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 8.0, rect.pos.y + 6.0),
            &format!("BOARDVIEW  {side}   molette: zoom   glisser: pan"),
        );
        let scale = ((rect.size.x - 24.0) / 1000.0).min((rect.size.y - 36.0) / 620.0) * self.zoom;
        let origin = dvec2(
            rect.pos.x + 12.0 + self.pan.x,
            rect.pos.y + 28.0 + self.pan.y,
        );
        self.draw_pcb.draw_abs(
            cx,
            Rect {
                pos: origin,
                size: dvec2(1000.0 * scale, 620.0 * scale),
            },
        );
        let mut placed: Vec<Rect> = Vec::new();
        for part in snapshot
            .parts
            .iter()
            .filter(|part| part.back == snapshot.side_back)
        {
            let cell = Rect {
                pos: dvec2(
                    origin.x + part.x as f64 * scale,
                    origin.y + part.y as f64 * scale,
                ),
                size: dvec2(
                    (part.w as f64 * scale).max(3.0),
                    (part.h as f64 * scale).max(3.0),
                ),
            };
            if cell.pos.x > rect.pos.x + rect.size.x || cell.pos.y > rect.pos.y + rect.size.y {
                continue;
            }
            let on_net = snapshot.rail.as_deref() == Some(part.rail.as_str());
            let selected = snapshot.selected.as_deref() == Some(part.id.as_str());
            let hovered = self.hover.as_deref() == Some(part.id.as_str());
            if selected || on_net {
                self.draw_hot.draw_abs(cx, cell);
            } else {
                self.draw_part.draw_abs(cx, cell);
            }
            self.draw_pad.draw_abs(
                cx,
                Rect {
                    pos: dvec2(cell.pos.x, cell.pos.y + cell.size.y - 2.0),
                    size: dvec2(cell.size.x, 2.0),
                },
            );
            let show_label = selected || hovered || self.zoom >= 1.7 || part.id == "GPU";
            if show_label {
                let label_rect = Rect {
                    pos: dvec2(cell.pos.x, cell.pos.y - 11.0),
                    size: dvec2(part.label.len() as f64 * 7.0, 11.0),
                };
                let collides = placed.iter().any(|other| overlaps(*other, label_rect));
                if !collides || selected || hovered {
                    self.draw_text.draw_abs(cx, label_rect.pos, &part.label);
                    placed.push(label_rect);
                }
            }
        }
        if let Some(rail) = snapshot.rail.as_deref() {
            self.draw_text.draw_abs(
                cx,
                dvec2(rect.pos.x + 8.0, rect.pos.y + rect.size.y - 16.0),
                &format!("NET {rail}"),
            );
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        match event.hits(cx, self.area) {
            Hit::FingerScroll(fe) => {
                let step = if fe.scroll.y > 0.0 { 1.12 } else { 1.0 / 1.12 };
                self.zoom = (self.zoom * step).clamp(0.6, 4.0);
                self.area.redraw(cx);
            }
            Hit::FingerDown(fe) => self.drag = Some(fe.abs),
            Hit::FingerMove(fe) => {
                if let Some(last) = self.drag {
                    self.pan += fe.abs - last;
                    self.drag = Some(fe.abs);
                    self.area.redraw(cx);
                }
            }
            Hit::FingerUp(_) => self.drag = None,
            Hit::FingerHoverOver(fe) => {
                self.hover = self.hit_part(cx, fe.abs);
                self.area.redraw(cx);
            }
            _ => {}
        }
    }
}

impl BoardMap {
    fn hit_part(&self, cx: &Cx, abs: Vec2d) -> Option<String> {
        let snapshot = self.snapshot.as_ref()?;
        let rect = self.area.rect(cx);
        let scale =
            ((rect.size.x - 24.0) / 1000.0).min((rect.size.y - 36.0) / 620.0) * self.zoom.max(1.0);
        let origin = dvec2(
            rect.pos.x + 12.0 + self.pan.x,
            rect.pos.y + 28.0 + self.pan.y,
        );
        snapshot
            .parts
            .iter()
            .filter(|part| part.back == snapshot.side_back)
            .find(|part| {
                let x = origin.x + part.x as f64 * scale;
                let y = origin.y + part.y as f64 * scale;
                abs.x >= x
                    && abs.y >= y
                    && abs.x <= x + part.w as f64 * scale
                    && abs.y <= y + part.h as f64 * scale
            })
            .map(|part| part.id.clone())
    }
}

fn overlaps(a: Rect, b: Rect) -> bool {
    a.pos.x < b.pos.x + b.size.x
        && a.pos.x + a.size.x > b.pos.x
        && a.pos.y < b.pos.y + b.size.y
        && a.pos.y + a.size.y > b.pos.y
}

#[derive(Script, ScriptHook, Widget)]
pub struct SchematicView {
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
    draw_wire: DrawQuad,
    #[live]
    draw_sym: DrawQuad,
    #[live]
    draw_text: DrawText,
    #[rust]
    fault: String,
    #[rust]
    rail: String,
}

impl SchematicView {
    pub fn set_fault(&mut self, fault: String, rail: String) {
        self.fault = fault;
        self.rail = rail;
    }
}

impl Widget for SchematicView {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        self.draw_bg.draw_abs(cx, rect);
        self.area = self.draw_bg.area();
        let y = rect.pos.y + 58.0;
        let x0 = rect.pos.x + 16.0;
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 8.0, rect.pos.y + 6.0),
            &format!("SCHÉMA  {}", self.rail),
        );
        // Rail wire.
        self.draw_wire.draw_abs(
            cx,
            Rect {
                pos: dvec2(x0, y),
                size: dvec2(rect.size.x - 32.0, 2.0),
            },
        );
        let symbols = schematic_symbols(&self.fault);
        for (i, (name, kind)) in symbols.iter().enumerate() {
            let x = x0 + 24.0 + i as f64 * 78.0;
            self.draw_sym.draw_abs(
                cx,
                Rect {
                    pos: dvec2(x, y - 16.0),
                    size: dvec2(36.0, 28.0),
                },
            );
            self.draw_text
                .draw_abs(cx, dvec2(x, y + 18.0), &format!("{kind} {name}"));
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}
}

fn schematic_symbols(fault: &str) -> Vec<(&'static str, &'static str)> {
    match fault {
        "driver_mosfet_dual_short" => vec![
            ("12V", "rail"),
            ("F1", "fuse"),
            ("DRV", "mos"),
            ("MEM", "rail"),
        ],
        "blown_fuse_driver" => vec![
            ("12V", "rail"),
            ("F1", "fuse"),
            ("AL00", "mos"),
            ("PMIC", "ic"),
        ],
        "dead_pex_regulator" => vec![("12V", "rail"), ("GS9216", "reg"), ("PEX", "rail")],
        "shorted075_cap" => vec![("0V75", "rail"), ("C075", "cap"), ("C75B", "cap")],
        "bad_b0_resistor" => vec![("B0", "ic"), ("RB0", "r"), ("RN1", "r")],
        "screw_of_death" => vec![("12V", "rail"), ("DRV", "mos"), ("PWM", "ic")],
        "sag_ripped_pads" => vec![("GPU", "ic"), ("PAD", "pad"), ("PCIE", "rail")],
        "cracked_pcb" => vec![("5V", "rail"), ("1V8", "rail"), ("PEX", "rail")],
        "energy_drink" => vec![
            ("12V", "rail"),
            ("5V", "rail"),
            ("QM1", "mos"),
            ("PCIE", "gold"),
        ],
        "half_broken_resistor" => vec![("DP", "rail"), ("RDP", "r"), ("PEX", "rail")],
        _ => vec![("12V", "rail"), ("GPU", "ic")],
    }
}

pub trait BoardMapExt {
    fn set_map_snapshot(&self, session: &esr_core::Session);
    fn set_schematic(&self, session: &esr_core::Session);
}

impl BoardMapExt for WidgetRef {
    fn set_map_snapshot(&self, session: &esr_core::Session) {
        if let Some(mut map) = self.borrow_mut::<BoardMap>() {
            let rail = session
                .selected
                .as_ref()
                .and_then(|id| session.board.part(id).map(|part| part.rail.clone()));
            map.set_snapshot(MapSnapshot {
                side_back: session.side == esr_core::Side::Back,
                selected: session.selected.clone(),
                rail,
                fault: format!("{:?}", session.case.fault),
                parts: session
                    .board
                    .parts
                    .iter()
                    .map(|part| MapPart {
                        id: part.id.clone(),
                        label: part.label.clone(),
                        x: part.x,
                        y: part.y,
                        w: part.w,
                        h: part.h,
                        back: part.side == esr_core::Side::Back,
                        rail: part.rail.clone(),
                    })
                    .collect(),
            });
        }
    }

    fn set_schematic(&self, session: &esr_core::Session) {
        if let Some(mut view) = self.borrow_mut::<SchematicView>() {
            let rail = session
                .selected
                .as_ref()
                .and_then(|id| session.board.part(id))
                .map(|part| part.rail.clone())
                .unwrap_or_else(|| "—".into());
            let fault = serde_json::to_value(session.case.fault)
                .ok()
                .and_then(|value| value.as_str().map(str::to_string))
                .unwrap_or_default();
            view.set_fault(fault, rail);
        }
    }
}
