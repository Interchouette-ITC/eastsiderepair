use makepad_widgets::*;

script_mod! {
    use mod.prelude.widgets_internal.*
    use mod.widgets.*

    mod.widgets.ToolTileBase = #(ToolTile::register_widget(vm))
    mod.widgets.ToolTile = set_type_default() do mod.widgets.ToolTileBase {
        width: Fill
        height: 34
        draw_bg +: {
            hover: uniform(0.0)
            active: uniform(0.0)
            pixel: fn() {
                let p = self.pos
                let edge = step(0.02, p.x) * step(0.02, p.y) * step(p.x, 0.98) * step(p.y, 0.98)
                let base = mix(vec3(0.12, 0.13, 0.16), vec3(0.16, 0.28, 0.24), self.active)
                let glow = self.hover * 0.45 + self.active * 0.35
                let rgb = base + vec3(0.2, 0.85, 0.7) * glow
                return vec4(rgb, edge)
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub enum TileAction {
    Clicked,
    #[default]
    None,
}

#[derive(Script, ScriptHook, Widget)]
pub struct ToolTile {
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
    #[live]
    text: String,
    #[rust]
    hover: f32,
    #[rust]
    active: bool,
}

impl ToolTile {
    pub fn set_active(&mut self, active: bool) {
        self.active = active;
    }

    pub fn clicked(&self, actions: &Actions) -> bool {
        actions
            .find_widget_action(self.widget_uid())
            .is_some_and(|action| matches!(action.cast(), TileAction::Clicked))
    }
}

impl Widget for ToolTile {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        self.draw_bg.set_uniform(cx, live_id!(hover), &[self.hover]);
        self.draw_bg
            .set_uniform(cx, live_id!(active), &[if self.active { 1.0 } else { 0.0 }]);
        self.draw_bg.draw_abs(cx, rect);
        self.draw_text
            .draw_abs(cx, dvec2(rect.pos.x + 8.0, rect.pos.y + 8.0), &self.text);
        self.area = self.draw_bg.area();
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(_) => {
                self.hover = 1.0;
                self.area.redraw(cx);
            }
            Hit::FingerHoverOut(_) => {
                self.hover = 0.0;
                self.area.redraw(cx);
            }
            Hit::FingerUp(fe) if fe.is_over => {
                cx.widget_action(self.uid, TileAction::Clicked);
            }
            _ => {}
        }
    }
}

pub trait ToolTileExt {
    fn tile_clicked(&self, actions: &Actions) -> bool;
    fn set_tile_active(&self, active: bool);
}

impl ToolTileExt for WidgetRef {
    fn tile_clicked(&self, actions: &Actions) -> bool {
        self.borrow::<ToolTile>()
            .is_some_and(|tile| tile.clicked(actions))
    }

    fn set_tile_active(&self, active: bool) {
        if let Some(mut tile) = self.borrow_mut::<ToolTile>() {
            tile.set_active(active);
        }
    }
}
