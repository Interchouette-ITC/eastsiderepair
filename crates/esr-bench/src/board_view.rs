use makepad_widgets::*;

#[derive(Clone)]
pub struct BoardSnapshot {
    pub side_back: bool,
    pub selected: Option<String>,
    pub thermal: bool,
    pub meter: bool,
    pub smoke: f32,
    pub won: bool,
    pub score: i32,
    pub injecting: bool,
    pub heating: bool,
    pub microscope: bool,
    pub fault_part: String,
    pub model: String,
    pub parts: Vec<PartDraw>,
}

#[derive(Clone)]
pub struct PartDraw {
    pub id: String,
    pub label: String,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub kind: esr_core::PartKind,
    pub back: bool,
    pub burned: bool,
    pub removed: bool,
    pub temp: f32,
}

impl BoardSnapshot {
    pub fn from_session(session: &esr_core::Session) -> Self {
        let parts = session
            .board
            .parts
            .iter()
            .map(|part| PartDraw {
                id: part.id.clone(),
                label: part.label.clone(),
                x: part.x,
                y: part.y,
                w: part.w,
                h: part.h,
                kind: part.kind,
                back: part.side == esr_core::Side::Back,
                burned: session.burned.contains(&part.id),
                removed: session.removed.contains(&part.id) && !session.replaced.contains(&part.id),
                temp: session.temp_of(&part.id),
            })
            .collect();
        Self {
            side_back: session.side == esr_core::Side::Back,
            selected: session.selected.clone(),
            thermal: session.tool == esr_core::Tool::Thermal || session.injecting,
            meter: session.tool == esr_core::Tool::Multimeter,
            smoke: session.smoke,
            won: session.won,
            score: session.score,
            injecting: session.injecting,
            heating: session.heating,
            microscope: session.tool == esr_core::Tool::Microscope,
            fault_part: session.case.fault_part.clone(),
            model: session.board.model.clone(),
            parts,
        }
    }
}

#[derive(Script, ScriptHook)]
#[repr(C)]
pub struct DrawLitMesh {
    #[deref]
    draw_vars: DrawVars,
    #[live]
    model: Mat4f,
    #[live]
    color: Vec4f,
}

impl DrawLitMesh {
    fn draw(&mut self, cx: &mut CxDraw, mesh: &Geometry) {
        self.draw_vars.geometry_id = Some(mesh.geometry_id());
        if self.draw_vars.can_instance() {
            let new_area = cx.add_instance(&mut self.draw_vars);
            self.draw_vars.area = cx.update_area_refs(self.draw_vars.area, new_area);
        }
    }
}

struct OrbitCamera {
    yaw: f32,
    pitch: f32,
    distance: f32,
}

impl Default for OrbitCamera {
    fn default() -> Self {
        Self {
            yaw: 0.7,
            pitch: 0.55,
            distance: 16.0,
        }
    }
}

impl OrbitCamera {
    fn position(&self) -> Vec3f {
        vec3(
            self.distance * self.pitch.cos() * self.yaw.sin(),
            self.distance * self.pitch.sin(),
            self.distance * self.pitch.cos() * self.yaw.cos(),
        )
    }

    fn view(&self) -> Mat4f {
        Mat4f::look_at(self.position(), vec3(0.0, 0.0, 0.0), vec3(0.0, 1.0, 0.0))
    }

    fn projection(&self, aspect: f32) -> Mat4f {
        Mat4f::perspective(40.0, aspect, 0.1, 100.0)
    }
}

#[derive(Script, Widget)]
pub struct BoardView {
    #[uid]
    uid: WidgetUid,
    #[walk]
    walk: Walk,
    #[redraw]
    #[rust]
    area: Area,
    #[live]
    draw_mesh: DrawLitMesh,
    #[live]
    draw_image: DrawQuad,
    #[new]
    pass: DrawPass,
    #[new]
    draw_list: DrawList,
    #[new]
    color_texture: Texture,
    #[new]
    depth_texture: Texture,
    #[rust]
    cube_mesh: Option<Geometry>,
    #[rust]
    camera: OrbitCamera,
    #[rust]
    next_frame: NextFrame,
    #[rust]
    last_drag_pos: Vec2d,
    #[rust]
    dragged: bool,
    #[rust]
    snapshot: Option<BoardSnapshot>,
    #[rust]
    pending_pick: Option<String>,
    #[rust]
    hover: Option<String>,
    #[rust]
    flip: f32,
    #[live]
    draw_text: DrawText,
    #[live]
    draw_fx: DrawQuad,
    #[live]
    draw_thermal: DrawQuad,
    #[rust]
    fan_spin: f32,
    #[rust]
    particles: Vec<Particle>,
}

#[derive(Clone)]
struct Particle {
    x: f64,
    y: f64,
    vx: f64,
    vy: f64,
    life: f32,
    spark: bool,
}

impl BoardView {
    pub fn set_snapshot(&mut self, snapshot: BoardSnapshot) {
        self.snapshot = Some(snapshot);
    }

    pub fn take_pick(&mut self) -> Option<String> {
        self.pending_pick.take()
    }
}

impl ScriptHook for BoardView {
    fn on_after_new(&mut self, vm: &mut ScriptVm) {
        vm.with_cx_mut(|cx| {
            self.cube_mesh = Some(build_cube_mesh(cx));
            self.color_texture = Texture::new_with_format(
                cx,
                TextureFormat::RenderBGRAu8 {
                    size: TextureSize::Auto,
                    initial: true,
                },
            );
            self.depth_texture = Texture::new_with_format(
                cx,
                TextureFormat::DepthD32 {
                    size: TextureSize::Auto,
                    initial: true,
                },
            );
            let background = vec4(0.04, 0.05, 0.07, 1.0);
            self.pass.set_color_texture(
                cx,
                &self.color_texture,
                DrawPassClearColor::ClearWith(background),
            );
            self.pass.set_depth_texture(
                cx,
                &self.depth_texture,
                DrawPassClearDepth::ClearWith(1.0),
            );
            self.pass.set_keep_camera_matrix(cx, true);
            self.next_frame = cx.new_next_frame();
        });
    }
}

impl Widget for BoardView {
    fn draw_walk(&mut self, cx: &mut Cx2d, _scope: &mut Scope, walk: Walk) -> DrawStep {
        let rect = cx.walk_turtle(walk);
        if rect.size.x < 1.0 || rect.size.y < 1.0 {
            return DrawStep::done();
        }
        let aspect = (rect.size.x / rect.size.y) as f32;
        if self
            .snapshot
            .as_ref()
            .is_some_and(|snapshot| snapshot.microscope)
        {
            self.camera.distance = self.camera.distance.min(9.0);
        }
        self.pass
            .set_camera(cx, self.camera.view(), self.camera.projection(aspect));
        cx.make_child_pass(&self.pass);
        cx.begin_pass(&self.pass, None);
        self.draw_list.begin_always(cx);
        self.draw_scene(cx);
        self.draw_list.end(cx);
        cx.end_pass(&self.pass);
        self.draw_image
            .draw_vars
            .set_texture(0, &self.color_texture);
        self.draw_image.draw_abs(cx, rect);
        self.area = self.draw_image.area();
        cx.set_pass_area(&self.pass, self.area);
        self.draw_overlay(cx, rect);
        DrawStep::done()
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event, _scope: &mut Scope) {
        if self.next_frame.is_event(event).is_some() {
            self.next_frame = cx.new_next_frame();
            self.fan_spin += 0.35;
            for particle in &mut self.particles {
                particle.x += particle.vx;
                particle.y += particle.vy;
                particle.life -= 0.03;
            }
            self.particles.retain(|particle| particle.life > 0.0);
            self.area.redraw(cx);
        }
        match event.hits(cx, self.area) {
            Hit::FingerHoverIn(fe) | Hit::FingerHoverOver(fe) => {
                cx.set_cursor(MouseCursor::Grab);
                self.hover = self.pick(cx, fe.abs);
                self.area.redraw(cx);
            }
            Hit::FingerDown(fe) => {
                self.last_drag_pos = fe.abs;
                self.dragged = false;
                cx.set_cursor(MouseCursor::Grabbing);
            }
            Hit::FingerMove(fe) => {
                let delta = fe.abs - self.last_drag_pos;
                if delta.x.abs() + delta.y.abs() > 2.0 {
                    self.dragged = true;
                }
                self.last_drag_pos = fe.abs;
                self.camera.yaw -= delta.x as f32 * 0.01;
                self.camera.pitch = (self.camera.pitch + delta.y as f32 * 0.01).clamp(-1.45, 1.45);
                self.area.redraw(cx);
            }
            Hit::FingerUp(fe) => {
                cx.set_cursor(MouseCursor::Grab);
                if !self.dragged {
                    self.pending_pick = self.pick(cx, fe.abs);
                }
            }
            Hit::FingerScroll(fe) if fe.scroll.y != 0.0 => {
                let step = if fe.scroll.y > 0.0 { 1.1 } else { 1.0 / 1.1 };
                self.camera.distance = (self.camera.distance * step).clamp(6.0, 36.0);
                self.area.redraw(cx);
            }
            _ => {}
        }
    }
}

impl BoardView {
    fn draw_scene(&mut self, cx: &mut Cx2d) {
        let Some(mesh) = self.cube_mesh.as_ref() else {
            return;
        };
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        let target = if snapshot.side_back { 1.0 } else { 0.0 };
        self.flip += (target - self.flip) * 0.18;
        let flip = if self.flip > 0.5 { -1.0 } else { 1.0 };
        let squash = (1.0 - (self.flip - 0.5).abs() * 1.6).clamp(0.18, 1.0);
        self.draw_mesh.model = Mat4f::nonuniform_scaled_translation(
            vec3(6.4, 0.08, 4.0 * squash),
            vec3(0.0, 0.0, 0.0),
        );
        self.draw_mesh.color = board_tint(&snapshot.model, snapshot.side_back);
        self.draw_mesh.draw(cx, mesh);

        for part in snapshot
            .parts
            .iter()
            .filter(|p| p.back == snapshot.side_back)
        {
            let (cx3, cz) = part_center(part, flip);
            let height = part_height(part.kind);
            self.draw_mesh.model = Mat4f::nonuniform_scaled_translation(
                vec3(part.w / 160.0, height, part.h / 160.0),
                vec3(cx3, 0.08 + height, cz),
            );
            let highlight = snapshot.selected.as_deref().or(self.hover.as_deref());
            self.draw_mesh.color = part_color(part, snapshot.thermal, highlight);
            self.draw_mesh.draw(cx, mesh);
        }
    }

    fn pick(&self, cx: &mut Cx, abs: Vec2d) -> Option<String> {
        let snapshot = self.snapshot.as_ref()?;
        let rect = self.area.rect(cx);
        if rect.size.x < 1.0 || rect.size.y < 1.0 {
            return None;
        }
        let nx = ((abs.x - rect.pos.x) / rect.size.x) as f32;
        let ny = ((abs.y - rect.pos.y) / rect.size.y) as f32;
        let flip = if snapshot.side_back { -1.0 } else { 1.0 };
        let mut best: Option<(f32, String)> = None;
        for part in snapshot
            .parts
            .iter()
            .filter(|p| p.back == snapshot.side_back)
        {
            let (x, z) = part_center(part, flip);
            // Board spans about -6.4..6.4 in x and -4..4 in z. Map the click
            // into that plane, then choose the nearest component centre.
            let px = (nx - 0.5) * 12.8;
            let pz = (ny - 0.5) * 8.0;
            let dx = px - x;
            let dz = pz - z;
            let score = dx * dx + dz * dz;
            if best.as_ref().is_none_or(|(s, _)| score < *s) {
                best = Some((score, part.id.clone()));
            }
        }
        best.and_then(|(score, id)| if score < 1.8 { Some(id) } else { None })
    }

    fn draw_overlay(&mut self, cx: &mut Cx2d, rect: Rect) {
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        let flip = if snapshot.side_back { -1.0 } else { 1.0 };
        self.draw_text.draw_abs(
            cx,
            dvec2(rect.pos.x + 12.0, rect.pos.y + 10.0),
            &format!(
                "{} · {}",
                snapshot.model,
                if snapshot.side_back { "BACK" } else { "FRONT" }
            ),
        );
        for part in snapshot
            .parts
            .iter()
            .filter(|p| p.back == snapshot.side_back)
        {
            let show = snapshot.selected.as_deref() == Some(part.id.as_str())
                || self.hover.as_deref() == Some(part.id.as_str())
                || part.kind == esr_core::PartKind::GpuDie
                || part.kind == esr_core::PartKind::PcieSlot;
            if !show {
                continue;
            }
            let (x, z) = part_center(part, flip);
            let sx = rect.pos.x + ((x as f64 / 12.8) + 0.5) * rect.size.x;
            let sy = rect.pos.y + ((z as f64 / 8.0) + 0.5) * rect.size.y;
            let tag = if snapshot.thermal {
                format!("{} {:.0}C", part.label, part.temp)
            } else {
                part.label.clone()
            };
            self.draw_text.draw_abs(cx, dvec2(sx, sy), &tag);
        }
        if snapshot.meter {
            if let Some(id) = snapshot.selected.as_deref() {
                if let Some(part) = snapshot.parts.iter().find(|p| p.id == id) {
                    let (x, z) = part_center(part, flip);
                    let sx = rect.pos.x + ((x as f64 / 12.8) + 0.5) * rect.size.x;
                    let sy = rect.pos.y + ((z as f64 / 8.0) + 0.5) * rect.size.y;
                    self.draw_text
                        .draw_abs(cx, dvec2(sx - 10.0, sy - 16.0), "● ●");
                }
            }
        }
        if snapshot.thermal {
            let mut hottest = 24.0f32;
            for part in snapshot
                .parts
                .iter()
                .filter(|p| p.back == snapshot.side_back)
            {
                hottest = hottest.max(part.temp);
                let heat = ((part.temp - 24.0) / 70.0).clamp(0.0, 1.0);
                let (x, z) = part_center(part, flip);
                let sx = rect.pos.x + ((x as f64 / 12.8) + 0.5) * rect.size.x;
                let sy = rect.pos.y + ((z as f64 / 8.0) + 0.5) * rect.size.y;
                let bloom = if snapshot.injecting && part.id == snapshot.fault_part {
                    1.0
                } else if heat > 0.55 {
                    0.55
                } else {
                    0.08
                };
                self.draw_thermal
                    .set_uniform(cx, live_id!(heat), &[heat.max(0.12)]);
                self.draw_thermal.set_uniform(cx, live_id!(bloom), &[bloom]);
                let size = 22.0 + heat as f64 * 54.0 + if bloom > 0.8 { 28.0 } else { 0.0 };
                self.draw_thermal.draw_abs(
                    cx,
                    Rect {
                        pos: dvec2(sx - size * 0.5, sy - size * 0.5),
                        size: dvec2(size, size),
                    },
                );
            }
            self.draw_text.draw_abs(
                cx,
                dvec2(rect.pos.x + 12.0, rect.pos.y + 28.0),
                &format!("THERMAL  peak {:.0} C", hottest),
            );
        }
        let origin = snapshot
            .parts
            .iter()
            .find(|part| part.id == snapshot.fault_part && part.back == snapshot.side_back)
            .or_else(|| {
                snapshot
                    .parts
                    .iter()
                    .find(|part| part.burned && part.back == snapshot.side_back)
            });
        let smoking = snapshot.smoke > 0.05 || snapshot.parts.iter().any(|part| part.burned);
        if smoking {
            if let Some(part) = origin {
                let (x, z) = part_center(part, flip);
                let sx = rect.pos.x + ((x as f64 / 12.8) + 0.5) * rect.size.x;
                let sy = rect.pos.y + ((z as f64 / 8.0) + 0.5) * rect.size.y;
                if self.particles.len() < 48 {
                    let spark = snapshot.parts.iter().any(|part| part.burned);
                    self.particles.push(Particle {
                        x: sx,
                        y: sy,
                        vx: if spark { 1.6 } else { 0.3 },
                        vy: if spark { -0.4 } else { -1.4 },
                        life: 1.0,
                        spark,
                    });
                    if spark {
                        self.particles.push(Particle {
                            x: sx + 6.0,
                            y: sy,
                            vx: -1.4,
                            vy: -1.1,
                            life: 0.6,
                            spark: true,
                        });
                    }
                }
            }
        }
        for particle in &self.particles {
            let mark = if particle.spark { "*" } else { "o" };
            self.draw_text
                .draw_abs(cx, dvec2(particle.x, particle.y), mark);
        }
        for part in snapshot
            .parts
            .iter()
            .filter(|part| part.burned && part.back == snapshot.side_back)
        {
            let (x, z) = part_center(part, flip);
            let sx = rect.pos.x + ((x as f64 / 12.8) + 0.5) * rect.size.x;
            let sy = rect.pos.y + ((z as f64 / 8.0) + 0.5) * rect.size.y;
            self.draw_thermal.set_uniform(cx, live_id!(heat), &[0.0]);
            self.draw_thermal.set_uniform(cx, live_id!(bloom), &[0.0]);
            self.draw_fx.draw_abs(
                cx,
                Rect {
                    pos: dvec2(sx - 16.0, sy - 10.0),
                    size: dvec2(32.0, 20.0),
                },
            );
            self.draw_text
                .draw_abs(cx, dvec2(sx - 14.0, sy + 8.0), "CHAR");
        }
        if snapshot.won {
            let fan_x = rect.pos.x + 28.0;
            let fan_y = rect.pos.y + 64.0;
            let blade = match (self.fan_spin as i32).rem_euclid(4) {
                0 => "+",
                1 => "x",
                2 => "+",
                _ => "x",
            };
            self.draw_text
                .draw_abs(cx, dvec2(fan_x, fan_y), &format!("{blade} FAN {blade}"));
            self.draw_fx.draw_abs(
                cx,
                Rect {
                    pos: dvec2(rect.pos.x + rect.size.x - 168.0, rect.pos.y + 56.0),
                    size: dvec2(140.0, 78.0),
                },
            );
            self.draw_text.draw_abs(
                cx,
                dvec2(rect.pos.x + rect.size.x - 150.0, rect.pos.y + 84.0),
                "POST  IMAGE",
            );
            self.draw_text.draw_abs(
                cx,
                dvec2(rect.pos.x + rect.size.x * 0.32, rect.pos.y + 52.0),
                &format!("SCORE {}", snapshot.score),
            );
        }
    }
}

pub fn part_center(part: &PartDraw, flip: f32) -> (f32, f32) {
    let x = ((part.x + part.w * 0.5) - 500.0) / 80.0;
    let z = (((part.y + part.h * 0.5) - 310.0) / 80.0) * flip;
    (x, z)
}

fn board_tint(model: &str, back: bool) -> Vec4f {
    if back {
        return vec4(0.08, 0.28, 0.4, 1.0);
    }
    if model.contains("7900") {
        vec4(0.12, 0.28, 0.22, 1.0)
    } else if model.contains("5090") {
        vec4(0.05, 0.22, 0.18, 1.0)
    } else if model.contains("3090") {
        vec4(0.08, 0.32, 0.2, 1.0)
    } else {
        vec4(0.07, 0.36, 0.24, 1.0)
    }
}

fn part_height(kind: esr_core::PartKind) -> f32 {
    match kind {
        esr_core::PartKind::GpuDie => 0.18,
        esr_core::PartKind::Vram => 0.12,
        esr_core::PartKind::PowerConnector | esr_core::PartKind::PcieSlot => 0.16,
        esr_core::PartKind::Capacitor => 0.14,
        _ => 0.08,
    }
}

fn part_color(part: &PartDraw, thermal: bool, selected: Option<&str>) -> Vec4f {
    if selected == Some(part.id.as_str()) {
        return vec4(0.55, 0.95, 1.0, 1.0);
    }
    if part.burned {
        return vec4(0.07, 0.05, 0.04, 1.0);
    }
    if part.removed {
        return vec4(0.12, 0.2, 0.16, 1.0);
    }
    if thermal {
        let t = ((part.temp - 24.0) / 180.0).clamp(0.0, 1.0);
        return vec4(0.15 + t * 0.85, 0.2 + (1.0 - t) * 0.3, 0.85 - t * 0.7, 1.0);
    }
    match part.kind {
        esr_core::PartKind::GpuDie => vec4(0.12, 0.13, 0.16, 1.0),
        esr_core::PartKind::Vram => vec4(0.16, 0.2, 0.28, 1.0),
        esr_core::PartKind::Mosfet => vec4(0.28, 0.2, 0.12, 1.0),
        esr_core::PartKind::Capacitor => vec4(0.45, 0.38, 0.16, 1.0),
        esr_core::PartKind::PcieSlot => vec4(0.78, 0.64, 0.22, 1.0),
        esr_core::PartKind::PowerConnector => vec4(0.15, 0.15, 0.16, 1.0),
        _ => vec4(0.32, 0.34, 0.38, 1.0),
    }
}

fn build_cube_mesh(cx: &mut Cx) -> Geometry {
    let faces = [
        (
            vec3(1.0, 0.0, 0.0),
            vec3(0.0, 1.0, 0.0),
            vec3(0.0, 0.0, 1.0),
        ),
        (
            vec3(-1.0, 0.0, 0.0),
            vec3(0.0, 0.0, 1.0),
            vec3(0.0, 1.0, 0.0),
        ),
        (
            vec3(0.0, 1.0, 0.0),
            vec3(0.0, 0.0, 1.0),
            vec3(1.0, 0.0, 0.0),
        ),
        (
            vec3(0.0, -1.0, 0.0),
            vec3(1.0, 0.0, 0.0),
            vec3(0.0, 0.0, 1.0),
        ),
        (
            vec3(0.0, 0.0, 1.0),
            vec3(1.0, 0.0, 0.0),
            vec3(0.0, 1.0, 0.0),
        ),
        (
            vec3(0.0, 0.0, -1.0),
            vec3(0.0, 1.0, 0.0),
            vec3(1.0, 0.0, 0.0),
        ),
    ];
    let mut vertices: Vec<f32> = Vec::new();
    let mut indices: Vec<u32> = Vec::new();
    for (normal, along_u, along_v) in faces {
        let first = (vertices.len() / 8) as u32;
        let corners: [(f32, f32); 4] = [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)];
        for (u, v) in corners {
            let corner = normal + along_u * u + along_v * v;
            vertices.extend_from_slice(&[corner.x, corner.y, corner.z, 1.0]);
            vertices.extend_from_slice(&[normal.x, normal.y, normal.z, 0.0]);
        }
        indices.extend_from_slice(&[first, first + 1, first + 2]);
        indices.extend_from_slice(&[first, first + 2, first + 3]);
    }
    let mesh = Geometry::new(cx);
    mesh.update(cx, indices, vertices);
    mesh
}

pub trait BoardWidgetExt {
    fn set_session_snapshot(&self, session: &esr_core::Session);
}

impl BoardWidgetExt for WidgetRef {
    fn set_session_snapshot(&self, session: &esr_core::Session) {
        if let Some(mut view) = self.borrow_mut::<BoardView>() {
            view.set_snapshot(BoardSnapshot::from_session(session));
        }
    }
}
