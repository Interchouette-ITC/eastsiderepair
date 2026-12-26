use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*

    mod.widgets.BoardMapBase = #(BoardMap::register_widget(vm))
    mod.widgets.BoardMap = set_type_default() do mod.widgets.BoardMapBase {
        width: Fill
        height: 280
        draw_bg +: {
            color: #x102018
        }
        draw_part +: {
            color: #x8aa0b8
        }
        draw_hot +: {
            color: #xffc040
        }
    }
}

#[derive(Clone)]
pub struct MapSnapshot {
    pub side_back: bool,
    pub selected: Option<String>,
    pub rail: Option<String>,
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
    draw_part: DrawQuad,
    #[live]
    draw_hot: DrawQuad,
    #[live]
    draw_text: DrawText,
    #[rust]
    snapshot: Option<MapSnapshot>,
}

impl BoardMap {
    pub fn set_snapshot(&mut self, snapshot: MapSnapshot) {
        self.snapshot = Some(snapshot);
    }
}

impl Widget for BoardMap {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        if rect.size.x < 1.0 || rect.size.y < 1.0 {
            return DrawStep::done();
        }
        self.draw_bg.draw_abs(cx, rect);
        self.area = self.draw_bg.area();
        let Some(snapshot) = self.snapshot.clone() else {
            self.draw_text
                .draw_abs(cx, dvec2(rect.pos.x + 8.0, rect.pos.y + 8.0), "BOARDVIEW");
            return DrawStep::done();
        };
        let title = if snapshot.side_back {
            "BOARDVIEW  BACK"
        } else {
            "BOARDVIEW  FRONT"
        };
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 8.0, rect.pos.y + 6.0),
            &format!("{title}  {} parts", snapshot.parts.len()),
        );
        if let Some(rail) = snapshot.rail.as_deref() {
            self.draw_text.draw_abs(
                cx,
                dvec2(rect.pos.x + 8.0, rect.pos.y + 22.0),
                &format!("NET  {rail}"),
            );
        }
        let pad = 36.0;
        let sx = (rect.size.x - 16.0) / 1000.0;
        let sy = (rect.size.y - pad - 8.0) / 620.0;
        for part in snapshot
            .parts
            .iter()
            .filter(|part| part.back == snapshot.side_back)
        {
            let hot = snapshot.selected.as_deref() == Some(part.id.as_str())
                || snapshot.rail.as_deref() == Some(part.rail.as_str());
            let cell = Rect {
                pos: dvec2(
                    rect.pos.x + 8.0 + part.x as f64 * sx,
                    rect.pos.y + pad + part.y as f64 * sy,
                ),
                size: dvec2((part.w as f64 * sx).max(6.0), (part.h as f64 * sy).max(6.0)),
            };
            if hot {
                self.draw_hot.draw_abs(cx, cell);
            } else {
                self.draw_part.draw_abs(cx, cell);
            }
            self.draw_text
                .draw_abs(cx, dvec2(cell.pos.x, cell.pos.y), &part.label);
        }
        if let Some(id) = snapshot.selected.as_deref() {
            if let Some(part) = snapshot.parts.iter().find(|part| part.id == id) {
                self.draw_text.draw_abs(
                    cx,
                    dvec2(rect.pos.x + 8.0, rect.pos.y + rect.size.y - 16.0),
                    &format!("{}  {}", part.label, part.rail),
                );
            }
        }
        DrawStep::done()
    }

    fn handle_event(&mut self, _cx: &mut Cx, _event: &Event, _scope: &mut Scope) {}
}

pub trait BoardMapExt {
    fn set_map_snapshot(&self, session: &esr_core::Session);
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
}
