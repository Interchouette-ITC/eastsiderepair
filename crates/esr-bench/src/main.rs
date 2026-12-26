//! EastSideRepair 3D repair bench.
//! The board is a lit mesh scene. Case logic stays in esr-core.

pub use makepad_widgets;

mod board_view;
mod panel;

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
                    objective := Label{
                        text: "Objectif"
                        draw_text.color: #xf9a894
                        draw_text.text_style.font_size: 13
                    }
                    View{
                        width: Fill
                        height: Fill
                        flow: Right
                        spacing: 8
                        tools := ScrollYView{
                            width: 168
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
                        side := ScrollYView{
                            width: 300
                            height: Fill
                            flow: Down
                            spacing: 6
                            meter_face := mod.widgets.MeterFace{}
                            mode_r := Button{text: "Cadran Ω"}
                            mode_d := Button{text: "Cadran diode"}
                            mode_v := Button{text: "Cadran V"}
                            View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 4
                                inject := mod.widgets.BenchKnob{label: "Inject" unit: "V" min: 0.5 max: 12.0}
                                limit := mod.widgets.BenchKnob{label: "Limite" unit: "A" min: 0.5 max: 5.0}
                            }
                            View{
                                width: Fill
                                height: Fit
                                flow: Right
                                spacing: 4
                                air_temp := mod.widgets.BenchKnob{label: "Air" unit: "C" min: 180.0 max: 500.0}
                                air_flow := mod.widgets.BenchKnob{label: "Débit" unit: "%" min: 10.0 max: 100.0}
                                iron_temp := mod.widgets.BenchKnob{label: "Fer" unit: "C" min: 250.0 max: 450.0}
                            }
                            heat := Button{text: "Chauffer"}
                            stop_heat := Button{text: "Arrêter la chauffe"}
                            hint_text := Label{
                                text: "Indice : observe, mesure, puis chauffe."
                                draw_text.color: #x88ff88
                                draw_text.text_style.font_size: 12
                            }
                            log := Label{
                                width: Fill
                                text: ""
                                draw_text.color: #xc5cde0
                                draw_text.text_style.font_size: 12
                            }
                            debrief := Label{
                                text: ""
                                draw_text.color: #x99eeff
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
        let mode = match session.meter_mode {
            esr_core::MeterMode::Resistance => "Ω",
            esr_core::MeterMode::Diode => "DIODE",
            esr_core::MeterMode::Voltage => "V",
        };
        self.ui.widget(cx, ids!(meter_face)).set_meter(
            reading,
            mode.into(),
            format!("{:.2} A", session.supply_amps()),
        );
        self.ui
            .widget(cx, ids!(inject))
            .set_knob_value(session.inject_volts as f64);
        self.ui
            .widget(cx, ids!(limit))
            .set_knob_value(session.inject_limit_a as f64);
        self.ui
            .widget(cx, ids!(air_temp))
            .set_knob_value(session.hot_temp_c as f64);
        self.ui
            .widget(cx, ids!(air_flow))
            .set_knob_value(session.hot_flow as f64);
        self.ui
            .widget(cx, ids!(iron_temp))
            .set_knob_value(session.iron_temp_c as f64);
        self.ui
            .label(cx, ids!(objective))
            .set_text(cx, &session.case.goal.fr);
        if session.won {
            let debrief = format!(
                "{}\n{}\n{}",
                session.case.debrief.fr, session.case.practices.fr, session.case.video_url
            );
            self.ui.label(cx, ids!(debrief)).set_text(cx, &debrief);
        }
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
            let mut hint = String::new();
            self.with_session(cx, |s| {
                hint = s.use_hint().fr;
            });
            self.ui.label(cx, ids!(hint_text)).set_text(cx, &hint);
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
        if let Some(v) = self.ui.widget(cx, ids!(inject)).knob_changed(actions) {
            self.with_session(cx, |s| s.inject_volts = v as f32);
        }
        if let Some(v) = self.ui.widget(cx, ids!(limit)).knob_changed(actions) {
            self.with_session(cx, |s| s.inject_limit_a = v as f32);
        }
        if let Some(v) = self.ui.widget(cx, ids!(air_temp)).knob_changed(actions) {
            self.with_session(cx, |s| s.hot_temp_c = v as f32);
        }
        if let Some(v) = self.ui.widget(cx, ids!(air_flow)).knob_changed(actions) {
            self.with_session(cx, |s| s.hot_flow = v as f32);
        }
        if let Some(v) = self.ui.widget(cx, ids!(iron_temp)).knob_changed(actions) {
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
        crate::panel::script_mod(vm);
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
pub use panel::{BenchKnob, MeterFace, PanelWidgetExt};
