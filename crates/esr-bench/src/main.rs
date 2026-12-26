//! EastSideRepair 3D repair bench.
//! The board is a lit mesh scene. Case logic stays in esr-core.

pub use makepad_widgets;

mod board_view;

use makepad_widgets::*;

app_main!(App);

script_mod! {
    use mod.prelude.widgets.*
    use mod.widgets.*
    use mod.math.*
    use mod.shader.*
    use mod.draw
    use mod.geom

    mod.draw.DrawLitMesh = mod.std.set_type_default() do #(DrawLitMesh::script_shader(vm)){
        alpha_blend: false
        cull_mode: @Back
        vertex_pos: vertex_position(vec4f)
        fb0: fragment_output(0, vec4f)
        draw_call: uniform_buffer(draw.DrawCallUniforms)
        draw_pass: uniform_buffer(draw.DrawPassUniforms)
        draw_list: uniform_buffer(draw.DrawListUniforms)
        geom: vertex_buffer(geom.IcoVertex, geom.IcoGeom)
        light_dir: uniform(vec3(0.45, 0.85, 0.28))
        world_pos: varying(vec3f)
        world_normal: varying(vec3f)

        vertex: fn() {
            let world = self.model * self.geom.pos
            self.world_pos = world.xyz
            self.world_normal = (self.model * self.geom.normal).xyz
            let view_pos = self.draw_pass.camera_view * world
            self.vertex_pos = self.draw_pass.camera_projection * view_pos
        }

        pixel: fn() {
            let normal = normalize(self.world_normal)
            let to_light = normalize(self.light_dir)
            let camera_pos = (self.draw_pass.camera_inv * vec4(0.0, 0.0, 0.0, 1.0)).xyz
            let to_camera = normalize(camera_pos - self.world_pos)
            let ambient = 0.22
            let diffuse = max(dot(normal, to_light), 0.0) * 0.72
            let half_dir = normalize(to_light + to_camera)
            let specular = pow(max(dot(normal, half_dir), 0.0), 36.0) * 0.28
            let rgb = self.color.xyz * (ambient + diffuse) + vec3(specular, specular, specular)
            return vec4(rgb, 1.0)
        }

        fragment: fn() {
            self.fb0 = self.pixel()
        }
    }

    mod.widgets.BoardView = set_type_default() do #(BoardView::register_widget(vm)){
        width: Fill
        height: Fill
        draw_image +: {
            scene_texture: texture_2d(float)
            pixel: fn() {
                return self.scene_texture.sample(self.pos)
            }
        }
    }

    startup() do #(App::script_component(vm)){
        ui: Root{
            main_window := Window{
                window.title: "EastSideRepair bench"
                window.inner_size: vec2(1440, 900)
                pass.clear_color: #x07080c
                body +: {
                    flow: Down
                    spacing: 8
                    padding: 10
                    header := Label{
                        text: "EastSideRepair · établi 3D · Interchouette"
                        draw_text.color: #x99eeff
                        draw_text.text_style.font_size: 16
                    }
                    status := Label{
                        text: "Chargement du cas…"
                        draw_text.color: #xf3efe6
                    }
                    View{
                        width: Fill
                        height: Fill
                        flow: Right
                        spacing: 8
                        tools := View{
                            width: 170
                            height: Fill
                            flow: Down
                            spacing: 4
                            tool_inspect := Button{text: "Inspecter"}
                            tool_meter := Button{text: "Multimètre"}
                            tool_psu := Button{text: "Alim / injection"}
                            tool_thermal := Button{text: "Caméra thermique"}
                            tool_scope := Button{text: "Microscope"}
                            tool_flux := Button{text: "Flux"}
                            tool_iron := Button{text: "Fer"}
                            tool_air := Button{text: "Air chaud"}
                            tool_tweezer := Button{text: "Pince"}
                            tool_spare := Button{text: "Pièce neuve"}
                            flip := Button{text: "Retourner"}
                            power := Button{text: "Mise sous tension"}
                            hint := Button{text: "Indice"}
                        }
                        board := mod.widgets.BoardView{}
                        side := View{
                            width: 280
                            height: Fill
                            flow: Down
                            spacing: 6
                            meter := Label{
                                text: "----"
                                draw_text.color: #x88ff88
                                draw_text.text_style.font_size: 22
                            }
                            mode_r := Button{text: "Ω résistance"}
                            mode_d := Button{text: "Diode"}
                            mode_v := Button{text: "Tension"}
                            Label{text: "Injection V" draw_text.color: #xff99cc}
                            inject := Slider{min: 0.5 max: 12.0 default: 1.0}
                            Label{text: "Air chaud °C" draw_text.color: #xf9a894}
                            air_temp := Slider{min: 180.0 max: 500.0 default: 360.0}
                            Label{text: "Débit air" draw_text.color: #xf9a894}
                            air_flow := Slider{min: 10.0 max: 100.0 default: 40.0}
                            Label{text: "Fer °C" draw_text.color: #x99eeff}
                            iron_temp := Slider{min: 250.0 max: 450.0 default: 350.0}
                            heat := Button{text: "Chauffer (maintenir)"}
                            stop_heat := Button{text: "Arrêter la chauffe"}
                            log := Label{
                                text: ""
                                draw_text.color: #xc5cde0
                                draw_text.text_style.font_size: 12
                            }
                        }
                    }
                }
            }
        }
    }
}

#[derive(Script, ScriptHook)]
pub struct App {
    #[live]
    ui: WidgetRef,
    #[rust]
    session: Option<esr_core::Session>,
}

impl App {
    fn boot(&mut self, cx: &mut Cx) {
        if self.session.is_some() {
            return;
        }
        let case_id = std::env::var("ESR_CASE").unwrap_or_else(|_| "nwr-001".into());
        #[cfg(target_arch = "wasm32")]
        let case_id = "nwr-001".to_string();
        if let Some(case) = esr_core::case_by_id(&case_id) {
            let title = case.title.fr.clone();
            self.session = Some(esr_core::Session::start(case));
            self.ui.label(cx, ids!(status)).set_text(cx, &title);
            self.refresh(cx);
        }
    }

    fn refresh(&mut self, cx: &mut Cx) {
        let Some(session) = self.session.as_ref() else {
            return;
        };
        let reading = session
            .last_reading
            .clone()
            .unwrap_or_else(|| "----".into());
        self.ui.label(cx, ids!(meter)).set_text(cx, &reading);
        let log = session
            .log
            .iter()
            .rev()
            .take(4)
            .map(|line| line.fr.clone())
            .collect::<Vec<_>>()
            .join("\n");
        self.ui.label(cx, ids!(log)).set_text(cx, &log);
        let score = format!(
            "{} · score {} · {:.2} A",
            session.case.title.fr,
            session.score,
            session.supply_amps()
        );
        self.ui.label(cx, ids!(status)).set_text(cx, &score);
        self.ui
            .widget(cx, ids!(board))
            .set_session_snapshot(session);
    }

    fn with_session(&mut self, cx: &mut Cx, f: impl FnOnce(&mut esr_core::Session)) {
        if let Some(session) = self.session.as_mut() {
            f(session);
        }
        self.refresh(cx);
    }
}

impl MatchEvent for App {
    fn handle_actions(&mut self, cx: &mut Cx, actions: &Actions) {
        self.boot(cx);
        if self.ui.button(cx, ids!(tool_inspect)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Inspect));
        }
        if self.ui.button(cx, ids!(tool_meter)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Multimeter));
        }
        if self.ui.button(cx, ids!(tool_psu)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::BenchPsu));
        }
        if self.ui.button(cx, ids!(tool_thermal)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Thermal));
        }
        if self.ui.button(cx, ids!(tool_scope)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Microscope));
        }
        if self.ui.button(cx, ids!(tool_flux)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Flux));
        }
        if self.ui.button(cx, ids!(tool_iron)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Iron));
        }
        if self.ui.button(cx, ids!(tool_air)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::HotAir));
        }
        if self.ui.button(cx, ids!(tool_tweezer)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Tweezers));
        }
        if self.ui.button(cx, ids!(tool_spare)).clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Spare));
        }
        if self.ui.button(cx, ids!(flip)).clicked(actions) {
            self.with_session(cx, |s| s.flip());
        }
        if self.ui.button(cx, ids!(power)).clicked(actions) {
            self.with_session(cx, |s| s.toggle_power());
        }
        if self.ui.button(cx, ids!(hint)).clicked(actions) {
            self.with_session(cx, |s| {
                let _ = s.use_hint();
            });
        }
        if self.ui.button(cx, ids!(mode_r)).clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Resistance);
        }
        if self.ui.button(cx, ids!(mode_d)).clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Diode);
        }
        if self.ui.button(cx, ids!(mode_v)).clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Voltage);
        }
        if self.ui.button(cx, ids!(heat)).clicked(actions) {
            self.with_session(cx, |s| s.start_heat());
        }
        if self.ui.button(cx, ids!(stop_heat)).clicked(actions) {
            self.with_session(cx, |s| s.stop_heat());
        }
        if let Some(v) = self.ui.slider(cx, ids!(inject)).slided(actions) {
            self.with_session(cx, |s| s.inject_volts = v as f32);
        }
        if let Some(v) = self.ui.slider(cx, ids!(air_temp)).slided(actions) {
            self.with_session(cx, |s| s.hot_temp_c = v as f32);
        }
        if let Some(v) = self.ui.slider(cx, ids!(air_flow)).slided(actions) {
            self.with_session(cx, |s| s.hot_flow = v as f32);
        }
        if let Some(v) = self.ui.slider(cx, ids!(iron_temp)).slided(actions) {
            self.with_session(cx, |s| s.iron_temp_c = v as f32);
        }
        if self.session.as_ref().is_some_and(|s| s.won) {
            if let Some(session) = self.session.as_ref() {
                let payload = serde_json::json!({
                    "event": "won",
                    "case": session.case.id,
                    "score": session.score,
                    "stars": session.stars(),
                });
                println!("ESR_BENCH {payload}");
            }
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        crate::makepad_widgets::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.boot(cx);
        if matches!(event, Event::NextFrame(_)) {
            if let Some(session) = self.session.as_mut() {
                session.tick(0.016);
            }
            self.refresh(cx);
        }
        self.match_event(cx, event);
        self.ui.handle_event(cx, event, &mut Scope::empty());
        let pick = self
            .ui
            .widget(cx, ids!(board))
            .borrow_mut::<BoardView>()
            .and_then(|mut board| board.take_pick());
        if let Some(id) = pick {
            self.with_session(cx, |session| session.select(&id));
        }
    }
}

pub use board_view::{BoardView, BoardWidgetExt, DrawLitMesh};
