//! EastSideRepair 3D repair bench.
//! The board is a lit mesh scene. Case logic stays in esr-core.

pub use makepad_widgets;

mod board_map;
mod board_view;
mod panel;
mod sfx;
mod tile;

use makepad_widgets::*;

app_main!(App);

pub fn low_effects() -> bool {
    std::env::args().any(|arg| arg == "--low")
        || std::env::var("LIBGL_ALWAYS_SOFTWARE").ok().as_deref() == Some("1")
        || std::env::var("ESR_LOW").ok().as_deref() == Some("1")
}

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
            let ambient = 0.52
            let diffuse = max(dot(normal, to_light), 0.0) * 0.92
            let rim = pow(1.0 - max(dot(normal, to_camera), 0.0), 2.0) * 0.48
            let half_dir = normalize(to_light + to_camera)
            let specular = pow(max(dot(normal, half_dir), 0.0), 28.0) * 0.42
            let rgb = self.color.xyz * (ambient + diffuse + rim) + vec3(specular, specular, specular)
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
            vertex: fn() {
                self.vertex_pos = self.clip_and_transform_vertex(self.rect_pos, self.rect_size)
            }
            pixel: fn() {
                return self.scene_texture.sample(self.pos)
            }
        }
        draw_thermal +: {
            heat_texture: texture_2d(float)
            pixel: fn() {
                return self.heat_texture.sample(self.pos)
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
                        text: "EASTSIDE REPAIR  ·  INTERCHOUETTE"
                        draw_text.color: #x7dffb0
                        draw_text.text_style.font_size: 18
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
                            Label{text: "MESURE" draw_text.color: #x7dffb0 draw_text.text_style.font_size: 11}
                            tool_inspect := mod.widgets.ToolTile{text: "◉ Inspecter"}
                            tool_meter := mod.widgets.ToolTile{text: "Ω Multimètre"}
                            tool_thermal := mod.widgets.ToolTile{text: "▣ Thermique"}
                            tool_scope := mod.widgets.ToolTile{text: "◎ Microscope"}
                            Label{text: "ALIMENTATION" draw_text.color: #x7dffb0 draw_text.text_style.font_size: 11}
                            tool_psu := mod.widgets.ToolTile{text: "⚡ Injection"}
                            power := mod.widgets.ToolTile{text: "⏻ Tension"}
                            Label{text: "CHAUFFE" draw_text.color: #x7dffb0 draw_text.text_style.font_size: 11}
                            tool_flux := mod.widgets.ToolTile{text: "≈ Flux"}
                            tool_iron := mod.widgets.ToolTile{text: "† Fer"}
                            tool_air := mod.widgets.ToolTile{text: "≋ Air chaud"}
                            tool_reball := mod.widgets.ToolTile{text: "▦ Reball"}
                            Label{text: "PIÈCES" draw_text.color: #x7dffb0 draw_text.text_style.font_size: 11}
                            tool_tweezer := mod.widgets.ToolTile{text: "⌖ Pince"}
                            tool_spare := mod.widgets.ToolTile{text: "✚ Pièce neuve"}
                            flip := mod.widgets.ToolTile{text: "↻ Retourner"}
                            shroud := mod.widgets.ToolTile{text: "▣ Retirer le carénage"}
                            Label{text: "PARTIE" draw_text.color: #x7dffb0 draw_text.text_style.font_size: 11}
                            hint := Button{text: "? Indice"}
                            mute := Button{text: "♪ Son: on"}
                            case_000 := Button{text: "Niv.0  Ohm  ★"}
                            case_001 := Button{text: "Niv.1  5090  ★★★"}
                            case_048 := Button{text: "Niv.2  EVGA 3090  ★★★"}
                            case_002 := Button{text: "Niv.3  Strix 3090  ★★★"}
                            case_019 := Button{text: "Niv.4  7900 XTX  ★★★"}
                            case_013 := Button{text: "Niv.5  MSI 3080  ★★"}
                            case_042 := Button{text: "Niv.6  Strix vis  ★★★★"}
                            case_071 := Button{text: "Niv.7  4080 sag  ★★★★"}
                            case_025 := Button{text: "Niv.8  5070 Ti  ★★★★★"}
                            case_033 := Button{text: "Niv.9  4090 drink  ★★★★★"}
                            case_044 := Button{text: "Niv.10  5090 SUPRIM  ★★"}
                            case_035 := Button{text: "Niv.11  5090 fusible  ★★★"}
                            case_015 := Button{text: "Niv.12  5090 mastic  ★★"}
                            case_038 := Button{text: "Niv.13  7900 U-gate  ★★★"}
                            case_050 := Button{text: "Niv.14  3080 Ti  ★★"}
                            case_040 := Button{text: "Niv.15  cœur mort  ★★★★★"}
                            stop_case := mod.widgets.ToolTile{text: "Cœur mort — arrêter"}
                            screens_1 := Button{text: "1 écran"}
                            screens_2 := Button{text: "2 écrans"}
                            screens_3 := Button{text: "3 écrans"}
                        }
                        board := mod.widgets.BoardView{}
                        side := ScrollYView{
                            width: 300
                            height: Fill
                            flow: Down
                            spacing: 6
                            meter_face := mod.widgets.MeterFace{}
                            mode_r := mod.widgets.ToolTile{text: "Cadran Ω"}
                            mode_d := mod.widgets.ToolTile{text: "Cadran diode"}
                            mode_v := mod.widgets.ToolTile{text: "Cadran V"}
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
                            heat := mod.widgets.ToolTile{text: "Chauffer"}
                            stop_heat := mod.widgets.ToolTile{text: "Arrêter la chauffe"}
                            stop_inject := mod.widgets.ToolTile{text: "Stop injection"}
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
            rack_window := Window{
                create_on_start: false
                window.title: "EastSideRepair · instruments"
                window.inner_size: vec2(520, 900)
                pass.clear_color: #x07080c
                body +: {
                    flow: Down
                    spacing: 6
                    padding: 10
                    Label{text: "Rack instruments" draw_text.color: #x99eeff}
                    rack_meter := mod.widgets.MeterFace{}
                    rack_mode_r := mod.widgets.ToolTile{text: "Cadran Ω"}
                    rack_mode_d := mod.widgets.ToolTile{text: "Cadran diode"}
                    rack_mode_v := mod.widgets.ToolTile{text: "Cadran V"}
                    View{
                        width: Fill
                        height: Fit
                        flow: Right
                        spacing: 4
                        rack_inject := mod.widgets.BenchKnob{label: "Inject" unit: "V" min: 0.5 max: 12.0}
                        rack_limit := mod.widgets.BenchKnob{label: "Limite" unit: "A" min: 0.5 max: 5.0}
                    }
                    View{
                        width: Fill
                        height: Fit
                        flow: Right
                        spacing: 4
                        rack_air_temp := mod.widgets.BenchKnob{label: "Air" unit: "C" min: 180.0 max: 500.0}
                        rack_air_flow := mod.widgets.BenchKnob{label: "Débit" unit: "%" min: 10.0 max: 100.0}
                        rack_iron_temp := mod.widgets.BenchKnob{label: "Fer" unit: "C" min: 250.0 max: 450.0}
                    }
                    rack_heat := mod.widgets.ToolTile{text: "Chauffer"}
                    rack_stop_heat := mod.widgets.ToolTile{text: "Arrêter la chauffe"}
                    rack_stop_inject := mod.widgets.ToolTile{text: "Stop injection"}
                    rack_thermal := Label{
                        text: "Caméra thermique : le point chaud suit l'injection."
                        draw_text.color: #xffcc66
                        draw_text.text_style.font_size: 12
                    }
                    rack_scope := Label{
                        text: "Oscilloscope : plus tard."
                        draw_text.color: #x88a0b8
                        draw_text.text_style.font_size: 12
                    }
                    rack_notes := Label{
                        width: Fill
                        text: "Notes du cas"
                        draw_text.color: #x88ff88
                        draw_text.text_style.font_size: 12
                    }
                }
            }
            notes_window := Window{
                create_on_start: false
                window.title: "EastSideRepair · boardview"
                window.inner_size: vec2(560, 900)
                pass.clear_color: #x07080c
                body +: {
                    flow: Down
                    spacing: 6
                    padding: 10
                    notes_score := Label{
                        text: "Score"
                        draw_text.color: #x99eeff
                    }
                    board_map := mod.widgets.BoardMap{}
                    notes_flip := Button{text: "Boardview recto/verso"}
                    schematic := mod.widgets.Schematic{}
                    notes_hint := Label{
                        width: Fill
                        text: "Notes"
                        draw_text.color: #x88ff88
                        draw_text.text_style.font_size: 12
                    }
                    notes_log := Label{
                        width: Fill
                        text: ""
                        draw_text.color: #xc5cde0
                        draw_text.text_style.font_size: 12
                    }
                    notes_debrief := Label{
                        width: Fill
                        text: ""
                        draw_text.color: #x99eeff
                        draw_text.text_style.font_size: 12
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
    #[rust]
    sfx: Option<sfx::Sfx>,
    #[rust]
    announced_win: bool,
    #[rust]
    screens: u8,
    #[rust]
    layout_ready: bool,
    #[rust]
    hiss_frames: u32,
    #[rust]
    place_frames: u8,
}

impl App {
    fn boot(&mut self, cx: &mut Cx) {
        if self.sfx.is_none() {
            self.sfx = Some(sfx::Sfx::new());
        }
        if self.session.is_some() {
            return;
        }
        let case_id = cli_case()
            .unwrap_or_else(|| std::env::var("ESR_CASE").unwrap_or_else(|_| "nwr-001".into()));
        #[cfg(target_arch = "wasm32")]
        let case_id = "nwr-001".to_string();
        if let Some(case) = esr_core::case_by_id(&case_id) {
            let title = case.title.fr.clone();
            let mut session = esr_core::Session::start(case);
            if std::env::var("ESR_SIDE").ok().as_deref() == Some("back") {
                session.flip();
            }
            match std::env::var("ESR_DEMO").ok().as_deref() {
                Some("thermal") => {
                    session.inject_volts = 1.0;
                    session.set_tool(esr_core::Tool::BenchPsu);
                    session.select("J12");
                    for _ in 0..50 {
                        session.tick(0.05);
                    }
                    session.set_tool(esr_core::Tool::Thermal);
                }
                Some("burn") => {
                    session.set_tool(esr_core::Tool::HotAir);
                    session.hot_temp_c = 480.0;
                    session.hot_flow = 90.0;
                    session.select("J12");
                    session.start_heat();
                    for _ in 0..80 {
                        session.tick(0.25);
                    }
                }
                Some("post") => {
                    session.won = true;
                }
                _ => {}
            }
            self.session = Some(session);
            self.ui.label(cx, ids!(status)).set_text(cx, &title);
            self.apply_layout(cx);
            self.refresh(cx);
        }
    }

    fn apply_layout(&mut self, cx: &mut Cx) {
        if self.screens == 0 {
            self.screens = requested_screens();
        }
        let screens = self.screens.clamp(1, 3);
        self.screens = screens;
        self.ui.widget(cx, ids!(side)).set_visible(cx, screens == 1);
        if screens >= 2 {
            self.ui.window(cx, ids!(rack_window)).show(cx);
        } else {
            self.ui.window(cx, ids!(rack_window)).set_visible(cx, false);
        }
        if screens >= 3 {
            self.ui.window(cx, ids!(notes_window)).show(cx);
            place_window(
                cx,
                &self.ui,
                ids!(notes_window),
                "notes",
                dvec2(1450.0, 40.0),
                dvec2(450.0, 860.0),
            );
        } else {
            self.ui
                .window(cx, ids!(notes_window))
                .set_visible(cx, false);
        }
        if screens >= 2 {
            place_window(
                cx,
                &self.ui,
                ids!(main_window),
                "board",
                dvec2(20.0, 40.0),
                dvec2(940.0, 860.0),
            );
        }
        self.layout_ready = true;
        self.place_frames = 8;
        save_layout(screens);
    }

    fn place_layout(&mut self, cx: &mut Cx) {
        let screens = self.screens.clamp(1, 3);
        if screens >= 2 {
            place_window(
                cx,
                &self.ui,
                ids!(main_window),
                "board",
                dvec2(8.0, 36.0),
                dvec2(900.0, 980.0),
            );
            place_window(
                cx,
                &self.ui,
                ids!(rack_window),
                "rack",
                dvec2(920.0, 36.0),
                dvec2(480.0, 980.0),
            );
        }
        if screens >= 3 {
            place_window(
                cx,
                &self.ui,
                ids!(notes_window),
                "notes",
                dvec2(1410.0, 36.0),
                dvec2(500.0, 980.0),
            );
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
        let amps = format!("{:.2} A", session.supply_amps());
        self.ui
            .widget(cx, ids!(meter_face))
            .set_meter(reading.clone(), mode.into(), amps.clone());
        self.ui
            .widget(cx, ids!(rack_meter))
            .set_meter(reading, mode.into(), amps);
        let tool = session.tool;
        self.ui
            .widget(cx, ids!(tool_inspect))
            .set_tile_active(tool == esr_core::Tool::Inspect);
        self.ui
            .widget(cx, ids!(tool_meter))
            .set_tile_active(tool == esr_core::Tool::Multimeter);
        self.ui
            .widget(cx, ids!(tool_thermal))
            .set_tile_active(tool == esr_core::Tool::Thermal);
        self.ui
            .widget(cx, ids!(tool_scope))
            .set_tile_active(tool == esr_core::Tool::Microscope);
        self.ui
            .widget(cx, ids!(tool_psu))
            .set_tile_active(tool == esr_core::Tool::BenchPsu);
        self.ui
            .widget(cx, ids!(tool_flux))
            .set_tile_active(tool == esr_core::Tool::Flux);
        self.ui
            .widget(cx, ids!(tool_iron))
            .set_tile_active(tool == esr_core::Tool::Iron);
        self.ui
            .widget(cx, ids!(tool_air))
            .set_tile_active(tool == esr_core::Tool::HotAir);
        self.ui
            .widget(cx, ids!(tool_reball))
            .set_tile_active(tool == esr_core::Tool::Reball);
        self.ui
            .widget(cx, ids!(tool_tweezer))
            .set_tile_active(tool == esr_core::Tool::Tweezers);
        self.ui
            .widget(cx, ids!(tool_spare))
            .set_tile_active(tool == esr_core::Tool::Spare);
        self.ui
            .widget(cx, ids!(power))
            .set_tile_active(session.powered);
        self.ui
            .widget(cx, ids!(shroud))
            .set_tile_active(session.shroud_on);
        let meter_mode = session.meter_mode;
        self.ui
            .widget(cx, ids!(mode_r))
            .set_tile_active(meter_mode == esr_core::MeterMode::Resistance);
        self.ui
            .widget(cx, ids!(mode_d))
            .set_tile_active(meter_mode == esr_core::MeterMode::Diode);
        self.ui
            .widget(cx, ids!(mode_v))
            .set_tile_active(meter_mode == esr_core::MeterMode::Voltage);
        self.ui
            .widget(cx, ids!(rack_mode_r))
            .set_tile_active(meter_mode == esr_core::MeterMode::Resistance);
        self.ui
            .widget(cx, ids!(rack_mode_d))
            .set_tile_active(meter_mode == esr_core::MeterMode::Diode);
        self.ui
            .widget(cx, ids!(rack_mode_v))
            .set_tile_active(meter_mode == esr_core::MeterMode::Voltage);
        self.ui
            .widget(cx, ids!(heat))
            .set_tile_active(session.heating);
        self.ui
            .widget(cx, ids!(rack_heat))
            .set_tile_active(session.heating);
        self.ui
            .widget(cx, ids!(board_map))
            .set_map_snapshot(session);
        self.ui.widget(cx, ids!(schematic)).set_schematic(session);
        self.ui.label(cx, ids!(notes_score)).set_text(
            cx,
            &format!(
                "Score {} · ★{} · combo {}",
                session.score,
                session.stars(),
                session.streak
            ),
        );
        if !session.why.is_empty() {
            self.ui
                .label(cx, ids!(hint_text))
                .set_text(cx, &session.why);
        }
        if session.heating {
            self.hiss_frames = self.hiss_frames.wrapping_add(1);
            if self.hiss_frames % 28 == 1 {
                if let Some(sfx) = self.sfx.as_ref() {
                    sfx.play("hiss.wav");
                }
            }
        }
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
        self.ui.label(cx, ids!(notes_log)).set_text(cx, &log);
        if self.screens == 2 {
            self.ui.label(cx, ids!(rack_notes)).set_text(
                cx,
                &format!("Score {} · {}", session.score, session.case.goal.fr),
            );
        }
        if session.won {
            let debrief = format!(
                "{}\n{}\n{}",
                session.case.debrief.fr, session.case.practices.fr, session.case.video_url
            );
            self.ui
                .label(cx, ids!(notes_debrief))
                .set_text(cx, &debrief);
        }
        let score = format!(
            "{} · score {} · {:.2} A",
            session.case.title.fr,
            session.score,
            session.supply_amps()
        );
        self.ui
            .label(cx, ids!(status))
            .set_text(cx, &format!("{score} · combo {}", session.streak));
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
        if self.ui.widget(cx, ids!(tool_inspect)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Inspect));
        }
        if self.ui.widget(cx, ids!(tool_meter)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Multimeter));
            if let Some(sfx) = self.sfx.as_ref() {
                sfx.play("beep.wav");
            }
        }
        if self.ui.widget(cx, ids!(tool_psu)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::BenchPsu));
        }
        if self.ui.widget(cx, ids!(tool_thermal)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Thermal));
        }
        if self.ui.widget(cx, ids!(tool_scope)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Microscope));
        }
        if self.ui.widget(cx, ids!(tool_flux)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Flux));
        }
        if self.ui.widget(cx, ids!(tool_iron)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Iron));
        }
        if self.ui.widget(cx, ids!(tool_air)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::HotAir));
        }
        if self.ui.widget(cx, ids!(tool_tweezer)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Tweezers));
        }
        if self.ui.widget(cx, ids!(tool_spare)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Spare));
        }
        if self.ui.widget(cx, ids!(tool_reball)).tile_clicked(actions) {
            self.with_session(cx, |s| s.set_tool(esr_core::Tool::Reball));
        }
        if self.ui.widget(cx, ids!(shroud)).tile_clicked(actions) {
            self.with_session(cx, |s| s.remove_shroud());
        }
        if self.ui.widget(cx, ids!(stop_case)).tile_clicked(actions) {
            self.with_session(cx, |s| s.declare_unrepairable());
        }
        if self.ui.widget(cx, ids!(flip)).tile_clicked(actions)
            || self.ui.button(cx, ids!(notes_flip)).clicked(actions)
        {
            self.with_session(cx, |s| s.flip());
        }
        if self.ui.widget(cx, ids!(power)).tile_clicked(actions) {
            self.with_session(cx, |s| s.toggle_power());
        }
        if self.ui.button(cx, ids!(hint)).clicked(actions) {
            let mut hint = String::new();
            self.with_session(cx, |s| {
                hint = s.use_hint().fr;
            });
            self.ui.label(cx, ids!(hint_text)).set_text(cx, &hint);
            self.ui.label(cx, ids!(notes_hint)).set_text(cx, &hint);
            self.ui.label(cx, ids!(rack_notes)).set_text(cx, &hint);
        }
        if self.ui.button(cx, ids!(screens_1)).clicked(actions) {
            self.screens = 1;
            self.apply_layout(cx);
        }
        if self.ui.button(cx, ids!(screens_2)).clicked(actions) {
            self.screens = 2;
            self.apply_layout(cx);
        }
        if self.ui.button(cx, ids!(screens_3)).clicked(actions) {
            self.screens = 3;
            self.apply_layout(cx);
        }
        if self.ui.widget(cx, ids!(rack_heat)).tile_clicked(actions) {
            self.with_session(cx, |s| s.start_heat());
        }
        if self
            .ui
            .widget(cx, ids!(rack_stop_heat))
            .tile_clicked(actions)
        {
            self.with_session(cx, |s| s.stop_heat());
        }
        if self
            .ui
            .widget(cx, ids!(rack_stop_inject))
            .tile_clicked(actions)
        {
            self.with_session(cx, |s| s.stop_inject());
        }
        if self.ui.widget(cx, ids!(rack_mode_r)).tile_clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Resistance);
        }
        if self.ui.widget(cx, ids!(rack_mode_d)).tile_clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Diode);
        }
        if self.ui.widget(cx, ids!(rack_mode_v)).tile_clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Voltage);
        }
        if self.ui.widget(cx, ids!(mode_r)).tile_clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Resistance);
        }
        if self.ui.widget(cx, ids!(mode_d)).tile_clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Diode);
        }
        if self.ui.widget(cx, ids!(mode_v)).tile_clicked(actions) {
            self.with_session(cx, |s| s.meter_mode = esr_core::MeterMode::Voltage);
        }
        if self.ui.widget(cx, ids!(heat)).tile_clicked(actions) {
            self.with_session(cx, |s| s.start_heat());
            if let Some(sfx) = self.sfx.as_ref() {
                sfx.play("hiss.wav");
            }
        }
        if self.ui.button(cx, ids!(mute)).clicked(actions) {
            if let Some(sfx) = self.sfx.as_mut() {
                sfx.muted = !sfx.muted;
                let label = if sfx.muted { "Son: off" } else { "Son: on" };
                self.ui.button(cx, ids!(mute)).set_text(cx, label);
            }
        }
        for (id, case_id) in [
            (ids!(case_000), "niveau-0"),
            (ids!(case_001), "nwr-001"),
            (ids!(case_048), "nwr-048"),
            (ids!(case_002), "nwr-002"),
            (ids!(case_019), "nwr-019"),
            (ids!(case_013), "nwr-013"),
            (ids!(case_042), "nwr-042"),
            (ids!(case_071), "nwr-071"),
            (ids!(case_025), "nwr-025"),
            (ids!(case_033), "nwr-033"),
            (ids!(case_044), "nwr-044"),
            (ids!(case_035), "nwr-035"),
            (ids!(case_015), "nwr-015"),
            (ids!(case_038), "nwr-038"),
            (ids!(case_050), "nwr-050"),
            (ids!(case_040), "nwr-040"),
        ] {
            if self.ui.button(cx, id).clicked(actions) {
                if let Some(case) = esr_core::case_by_id(case_id) {
                    self.session = Some(esr_core::Session::start(case));
                    self.announced_win = false;
                    self.refresh(cx);
                }
            }
        }
        if self.ui.widget(cx, ids!(stop_heat)).tile_clicked(actions) {
            self.with_session(cx, |s| s.stop_heat());
        }
        if self.ui.widget(cx, ids!(stop_inject)).tile_clicked(actions) {
            self.with_session(cx, |s| s.stop_inject());
        }
        if let Some(v) = self
            .ui
            .widget(cx, ids!(inject))
            .knob_changed(actions)
            .or_else(|| self.ui.widget(cx, ids!(rack_inject)).knob_changed(actions))
        {
            self.with_session(cx, |s| s.inject_volts = v as f32);
        }
        if let Some(v) = self
            .ui
            .widget(cx, ids!(limit))
            .knob_changed(actions)
            .or_else(|| self.ui.widget(cx, ids!(rack_limit)).knob_changed(actions))
        {
            self.with_session(cx, |s| s.inject_limit_a = v as f32);
        }
        if let Some(v) = self
            .ui
            .widget(cx, ids!(air_temp))
            .knob_changed(actions)
            .or_else(|| {
                self.ui
                    .widget(cx, ids!(rack_air_temp))
                    .knob_changed(actions)
            })
        {
            self.with_session(cx, |s| s.hot_temp_c = v as f32);
        }
        if let Some(v) = self
            .ui
            .widget(cx, ids!(air_flow))
            .knob_changed(actions)
            .or_else(|| {
                self.ui
                    .widget(cx, ids!(rack_air_flow))
                    .knob_changed(actions)
            })
        {
            self.with_session(cx, |s| s.hot_flow = v as f32);
        }
        if let Some(v) = self
            .ui
            .widget(cx, ids!(iron_temp))
            .knob_changed(actions)
            .or_else(|| {
                self.ui
                    .widget(cx, ids!(rack_iron_temp))
                    .knob_changed(actions)
            })
        {
            self.with_session(cx, |s| s.iron_temp_c = v as f32);
        }
        if self.session.as_ref().is_some_and(|s| s.won) && !self.announced_win {
            self.announced_win = true;
            if let Some(sfx) = self.sfx.as_ref() {
                sfx.play("post.wav");
            }
            if let Some(session) = self.session.as_ref() {
                let payload = serde_json::json!({
                    "event": "won",
                    "case": session.case.id,
                    "score": session.score,
                    "stars": session.stars(),
                });
                println!("ESR_BENCH {payload}");
                let mut progress = match esr_core::load_progress_file() {
                    Some(saved) => saved,
                    None => esr_core::Progress::new(),
                };
                progress.complete_case(&session.case.id, session.score, session.stars());
                progress.note_practice(
                    session.burned.is_empty(),
                    !session.injecting,
                    !session.flux.is_empty(),
                );
                let _ = esr_core::save_progress_file(&progress);
            }
        }
    }
}

impl AppMain for App {
    fn script_mod(vm: &mut ScriptVm) -> ScriptValue {
        crate::makepad_widgets::script_mod(vm);
        crate::panel::script_mod(vm);
        crate::board_map::script_mod(vm);
        crate::tile::script_mod(vm);
        self::script_mod(vm)
    }

    fn handle_event(&mut self, cx: &mut Cx, event: &Event) {
        self.boot(cx);
        if matches!(event, Event::NextFrame(_)) {
            if let Some(session) = self.session.as_mut() {
                session.tick(0.016);
            }
            if self.place_frames > 0 {
                self.place_frames -= 1;
                self.place_layout(cx);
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

fn cli_case() -> Option<String> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--case" {
            return args.next();
        }
        if let Some(value) = arg.strip_prefix("--case=") {
            return Some(value.to_string());
        }
    }
    None
}

fn requested_screens() -> u8 {
    let mut screens = std::env::var("ESR_SCREENS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(1);
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--screens" {
            if let Some(value) = args.next().and_then(|value| value.parse().ok()) {
                screens = value;
            }
        } else if let Some(value) = arg.strip_prefix("--screens=") {
            if let Ok(parsed) = value.parse() {
                screens = parsed;
            }
        } else if arg == "--case" {
            // Case is read from ESR_CASE; the flag is accepted so launchers can pass both.
            let _ = args.next();
        }
    }
    if let Ok(saved) = std::fs::read_to_string(layout_path()) {
        if std::env::var("ESR_SCREENS").is_err()
            && !std::env::args().any(|arg| arg.starts_with("--screens"))
        {
            if let Ok(value) = serde_json::from_str::<serde_json::Value>(&saved) {
                if let Some(saved_screens) = value.get("screens").and_then(|v| v.as_u64()) {
                    screens = saved_screens as u8;
                }
            }
        }
    }
    screens.clamp(1, 3)
}

fn layout_path() -> std::path::PathBuf {
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
    std::path::PathBuf::from(home).join(".config/eastsiderepair/bench-layout.json")
}

fn save_layout(screens: u8) {
    let path = layout_path();
    if let Some(dir) = path.parent() {
        let _ = std::fs::create_dir_all(dir);
    }
    let body = serde_json::json!({ "screens": screens });
    let _ = std::fs::write(path, body.to_string());
}

fn place_window(
    cx: &mut Cx,
    ui: &WidgetRef,
    id: &[LiveId],
    key: &str,
    fallback_pos: Vec2d,
    fallback_size: Vec2d,
) {
    let mut pos = fallback_pos;
    let mut size = fallback_size;
    if let Ok(saved) = std::fs::read_to_string(layout_path()) {
        if let Ok(value) = serde_json::from_str::<serde_json::Value>(&saved) {
            if let Some(window) = value.get(key) {
                if let (Some(x), Some(y), Some(w), Some(h)) = (
                    window.get("x").and_then(|v| v.as_f64()),
                    window.get("y").and_then(|v| v.as_f64()),
                    window.get("w").and_then(|v| v.as_f64()),
                    window.get("h").and_then(|v| v.as_f64()),
                ) {
                    pos = dvec2(x, y);
                    size = dvec2(w, h);
                }
            }
        }
    }
    let window = ui.window(cx, id);
    window.resize(cx, size);
    window.reposition(cx, pos);
    let title = match key {
        "rack" => "instruments",
        "notes" => "boardview",
        _ => "EastSideRepair bench",
    };
    // This X11 session ignores Makepad resize, so the saved size is applied with xdotool.
    if let Ok(output) = std::process::Command::new("xdotool")
        .args(["search", "--name", title])
        .output()
    {
        if let Some(xid) = String::from_utf8_lossy(&output.stdout).lines().next() {
            let _ = std::process::Command::new("xdotool")
                .args([
                    "windowsize",
                    xid,
                    &format!("{}", size.x as i32),
                    &format!("{}", size.y as i32),
                    "windowmove",
                    xid,
                    &format!("{}", pos.x as i32),
                    &format!("{}", pos.y as i32),
                ])
                .status();
        }
    }
}

pub use board_map::{BoardMap, BoardMapExt, SchematicView};
pub use board_view::{BoardView, BoardWidgetExt, DrawLitMesh};
pub use panel::{BenchKnob, MeterFace, PanelWidgetExt};
pub use tile::{ToolTile, ToolTileExt};
