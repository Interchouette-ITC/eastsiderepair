use esr_core::game::{MeterMode, Session, Tool};
use esr_core::{case_by_id, cases, nwr_catalog, solve_ohm, OhmTriple, PLAYABLE_IDS};

fn gentle_replace(session: &mut Session, part: &str, temp: f32) {
    session.remove_shroud();
    session.set_tool(Tool::Flux);
    session.select(part);
    session.set_tool(Tool::HotAir);
    session.hot_temp_c = temp;
    session.hot_flow = 40.0;
    session.select(part);
    session.start_heat();
    for _ in 0..50 {
        session.tick(0.25);
    }
    session.stop_heat();
    session.set_tool(Tool::Tweezers);
    session.select(part);
    session.set_tool(Tool::Flux);
    session.select(part);
    session.set_tool(Tool::HotAir);
    session.select(part);
    session.start_heat();
    for _ in 0..30 {
        session.tick(0.25);
    }
    session.stop_heat();
    session.set_tool(Tool::Spare);
    session.select(part);
}

fn finish_replace(session: &mut Session, part: &str) {
    session.remove_shroud();
    session.set_tool(Tool::Flux);
    session.select(part);
    session.set_tool(Tool::HotAir);
    session.hot_temp_c = 360.0;
    session.hot_flow = 40.0;
    session.select(part);
    session.start_heat();
    for _ in 0..40 {
        session.tick(0.25);
    }
    session.stop_heat();
    session.set_tool(Tool::Tweezers);
    session.select(part);
    session.set_tool(Tool::Flux);
    session.select(part);
    session.set_tool(Tool::HotAir);
    session.select(part);
    session.start_heat();
    for _ in 0..20 {
        session.tick(0.25);
    }
    session.stop_heat();
    session.set_tool(Tool::Spare);
    session.select(part);
}

#[test]
fn catalog_has_83_cases_and_keeps_nulls() {
    let catalog = nwr_catalog();
    assert_eq!(catalog.len(), 83);
    let first = catalog.iter().find(|c| c.case_id == "NWR-001").unwrap();
    assert!(first.video_part.is_none());
    assert_eq!(
        first.video_url,
        "https://www.youtube.com/watch?v=FNO89k7qKVM"
    );
    for id in PLAYABLE_IDS {
        assert!(catalog.iter().any(|c| c.case_id == id), "{id}");
    }
}

#[test]
fn five_playable_cases_credit_northwestrepair() {
    let playable = cases();
    assert_eq!(playable.len(), 21);
    for case in playable
        .into_iter()
        .filter(|case| !case.id.starts_with("niveau-"))
    {
        assert!(case.debrief.fr.contains("NorthWestRepair"));
        assert!(case.debrief.en.contains("https://www.youtube.com/watch?v="));
        assert!(case
            .video_url
            .starts_with("https://www.youtube.com/watch?v="));
    }
}

#[test]
fn day1_ohm() {
    let s = solve_ohm(OhmTriple {
        volts: Some(12.0),
        amps: None,
        ohms: Some(4.0),
    })
    .unwrap();
    assert!((s.amps - 3.0).abs() < 1e-9);
}

#[test]
fn nwr_001_driver_mosfet_happy_path() {
    let mut s = Session::start(case_by_id("nwr-001").unwrap());
    s.remove_shroud();
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("J12");
    assert!(s.last_reading.as_deref().unwrap().contains("0.2"));
    s.inject_volts = 1.0;
    s.set_tool(Tool::BenchPsu);
    s.select("L1");
    s.set_tool(Tool::Thermal);
    s.select("DRV");
    assert!(s.diagnosed);
    s.stop_inject();
    finish_replace(&mut s, "DRV");
    assert!(s.fault_cleared(), "burned={:?}", s.burned);
    s.toggle_power();
    assert!(s.won);
}

#[test]
fn nwr_048_fuse_and_driver_happy_path() {
    let mut s = Session::start(case_by_id("nwr-048").unwrap());
    s.remove_shroud();
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("FUSE");
    assert_eq!(s.last_reading.as_deref(), Some("440000 Ω"));
    s.inject_volts = 1.0;
    s.set_tool(Tool::BenchPsu);
    s.select("RSH");
    s.set_tool(Tool::Thermal);
    s.select("AL00");
    assert!(s.diagnosed);
    s.stop_inject();
    finish_replace(&mut s, "FUSE");
    finish_replace(&mut s, "AL00");
    assert!(s.fault_cleared(), "burned={:?}", s.burned);
    s.toggle_power();
    assert!(s.won);
}

#[test]
fn nwr_002_pex_regulator_happy_path() {
    let mut s = Session::start(case_by_id("nwr-002").unwrap());
    s.remove_shroud();
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("PCIE");
    assert!(s.last_reading.as_deref().unwrap().contains("6.0"));
    s.meter_mode = MeterMode::Voltage;
    s.toggle_power();
    s.select("GS9216");
    assert_eq!(s.last_reading.as_deref(), Some("0.00 V"));
    assert!(s.diagnosed);
    s.toggle_power();
    finish_replace(&mut s, "GS9216");
    assert!(s.fault_cleared(), "burned={:?}", s.burned);
    s.meter_mode = MeterMode::Voltage;
    s.toggle_power();
    assert!(s.won);
}

#[test]
fn nwr_019_back_cap_happy_path() {
    let mut s = Session::start(case_by_id("nwr-019").unwrap());
    s.remove_shroud();
    assert!(s.removed.contains("C075B"));
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("C075");
    assert!(s.last_reading.as_deref().unwrap().contains("0.3"));
    s.inject_volts = 1.0;
    s.inject_limit_a = 2.0;
    s.set_tool(Tool::BenchPsu);
    s.select("C075");
    s.set_tool(Tool::Thermal);
    s.select("C075");
    assert!(s.diagnosed);
    s.stop_inject();
    s.set_tool(Tool::Flux);
    s.select("C075");
    s.set_tool(Tool::HotAir);
    s.hot_temp_c = 340.0;
    s.select("C075");
    s.start_heat();
    for _ in 0..40 {
        s.tick(0.25);
    }
    s.stop_heat();
    s.set_tool(Tool::Tweezers);
    s.select("C075");
    finish_replace(&mut s, "C075B");
    finish_replace(&mut s, "C075C");
    assert!(
        s.fault_cleared(),
        "burned={:?} removed={:?}",
        s.burned,
        s.removed
    );
    s.toggle_power();
    assert!(s.won);
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.powered = false;
    s.select("C075B");
    assert!(s.last_reading.as_deref().unwrap().contains("45.0"));
}

#[test]
fn nwr_013_resistor_compare_happy_path() {
    let mut s = Session::start(case_by_id("nwr-013").unwrap());
    s.remove_shroud();
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("RN1");
    assert_eq!(s.last_reading.as_deref(), Some("360 Ω"));
    s.select("RB0");
    assert_eq!(s.last_reading.as_deref(), Some("6000 Ω"));
    assert!(s.diagnosed);
    finish_replace(&mut s, "RB0");
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("RB0");
    assert_eq!(s.last_reading.as_deref(), Some("360 Ω"));
    assert!(s.fault_cleared());
    s.toggle_power();
    assert!(s.won);
}

#[test]
fn hot_air_can_burn_plastic() {
    let mut s = Session::start(case_by_id("nwr-001").unwrap());
    s.remove_shroud();
    s.set_tool(Tool::HotAir);
    s.hot_temp_c = 480.0;
    s.hot_flow = 90.0;
    s.select("J12");
    s.start_heat();
    for _ in 0..80 {
        s.tick(0.25);
    }
    s.stop_heat();
    assert!(s.burned.contains("J12") || s.temp_of("J12") > 200.0);
}

#[test]
fn injection_warms_the_shorted_driver() {
    let mut s = Session::start(case_by_id("nwr-001").unwrap());
    s.remove_shroud();
    s.inject_volts = 1.0;
    s.set_tool(Tool::BenchPsu);
    s.select("J12");
    assert!(s.injecting);
    for _ in 0..40 {
        s.tick(0.05);
    }
    assert!(
        s.temp_of("DRV") > 60.0,
        "DRV stayed at {}",
        s.temp_of("DRV")
    );
    assert!(s.temp_of("GPU") < 40.0);
}

#[test]
fn new_catalog_cases_can_be_cleared() {
    let mut screw = Session::start(case_by_id("nwr-042").unwrap());
    screw.remove_shroud();
    screw.inject_limit_a = 4.0;
    screw.inject_volts = 1.0;
    screw.set_tool(Tool::BenchPsu);
    screw.select("J12");
    assert!(screw.supply_amps() > 2.5);
    screw.stop_inject();
    for part in ["DRV", "AL00", "Q10", "PWM"] {
        finish_replace(&mut screw, part);
    }
    assert!(
        screw.fault_cleared(),
        "screw burned={:?} removed={:?}",
        screw.burned,
        screw.removed
    );

    let mut sag = Session::start(case_by_id("nwr-071").unwrap());
    sag.remove_shroud();
    sag.set_tool(Tool::Flux);
    sag.select("GPU");
    sag.set_tool(Tool::Reball);
    sag.select("GPU");
    sag.hot_temp_c = 260.0;
    sag.hot_flow = 40.0;
    sag.start_heat();
    for _ in 0..24 {
        sag.tick(0.25);
    }
    sag.stop_heat();
    assert!(sag.fault_cleared(), "temp={}", sag.temp_of("GPU"));

    let mut crack = Session::start(case_by_id("nwr-025").unwrap());
    crack.remove_shroud();
    crack.set_tool(Tool::Spare);
    crack.select("CRACK");
    assert!(crack.fault_cleared());

    let mut drink = Session::start(case_by_id("nwr-033").unwrap());
    for part in ["QM1", "DRV", "C12A", "LM1"] {
        finish_replace(&mut drink, part);
    }
    assert!(drink.fault_cleared(), "burned={:?}", drink.burned);

    let mut supr = Session::start(case_by_id("nwr-044").unwrap());
    supr.remove_shroud();
    supr.set_tool(Tool::Multimeter);
    supr.meter_mode = MeterMode::Resistance;
    supr.select("RDP");
    assert_eq!(supr.last_reading.as_deref(), Some("1000 Ω"));
    finish_replace(&mut supr, "RDP");
    assert!(supr.fault_cleared(), "burned={:?}", supr.burned);
}

#[test]
fn every_case_has_a_winning_playthrough() {
    for id in [
        "nwr-001",
        "nwr-048",
        "nwr-002",
        "nwr-019",
        "nwr-013",
        "nwr-042",
        "nwr-071",
        "nwr-025",
        "nwr-033",
        "nwr-044",
        "nwr-035",
        "nwr-015",
        "nwr-038",
        "nwr-050",
        "nwr-040",
        "niveau-0",
        "niveau-03",
        "niveau-04",
        "niveau-05",
        "niveau-06",
        "niveau-07",
    ] {
        let mut session = Session::start(case_by_id(id).unwrap());
        match id {
            "nwr-001" => finish_replace(&mut session, "DRV"),
            "nwr-048" => {
                finish_replace(&mut session, "FUSE");
                finish_replace(&mut session, "AL00");
            }
            "nwr-002" => finish_replace(&mut session, "GS9216"),
            "nwr-019" => {
                finish_replace(&mut session, "C075");
                finish_replace(&mut session, "C075B");
                finish_replace(&mut session, "C075C");
            }
            "nwr-013" => finish_replace(&mut session, "RB0"),
            "nwr-042" => {
                for part in ["DRV", "AL00", "Q10", "PWM"] {
                    finish_replace(&mut session, part);
                }
            }
            "nwr-071" => {
                session.remove_shroud();
                session.set_tool(Tool::Flux);
                session.select("GPU");
                session.set_tool(Tool::Reball);
                session.hot_temp_c = 260.0;
                session.select("GPU");
                session.start_heat();
                for _ in 0..24 {
                    session.tick(0.25);
                }
                session.stop_heat();
            }
            "nwr-025" => {
                session.remove_shroud();
                session.set_tool(Tool::Spare);
                session.select("CRACK");
            }
            "nwr-033" => {
                for part in ["QM1", "DRV", "C12A", "LM1"] {
                    finish_replace(&mut session, part);
                }
            }
            "nwr-044" => finish_replace(&mut session, "RDP"),
            "nwr-035" => {
                finish_replace(&mut session, "FUSE");
                session.remove_shroud();
                session.set_tool(Tool::Flux);
                session.select("U2");
                session.set_tool(Tool::Reball);
                session.hot_temp_c = 260.0;
                session.select("U2");
                session.start_heat();
                for _ in 0..24 {
                    session.tick(0.25);
                }
                session.stop_heat();
            }
            "nwr-015" => gentle_replace(&mut session, "BIOS", 300.0),
            "nwr-038" => {
                session.flip();
                finish_replace(&mut session, "UGATE");
                finish_replace(&mut session, "PAD");
            }
            "nwr-050" => {
                gentle_replace(&mut session, "J12", 200.0);
                gentle_replace(&mut session, "J81", 200.0);
            }
            "nwr-040" => {
                session.remove_shroud();
                session.set_tool(Tool::Multimeter);
                session.meter_mode = MeterMode::Resistance;
                session.select("GPU");
                session.declare_unrepairable();
            }
            "niveau-0" | "niveau-06" => {
                session.set_tool(Tool::Multimeter);
                session.meter_mode = MeterMode::Resistance;
                session.select("R0");
                session.inject_volts = 12.0;
            }
            "niveau-03" => {
                session.set_tool(Tool::Multimeter);
                session.meter_mode = MeterMode::Resistance;
                session.select("R0");
            }
            "niveau-04" => {
                session.set_tool(Tool::Multimeter);
                session.meter_mode = MeterMode::Resistance;
                session.select("R0");
            }
            "niveau-05" => {
                session.set_tool(Tool::Multimeter);
                session.meter_mode = MeterMode::Resistance;
                session.select("RN1");
            }
            "niveau-07" => {
                session.set_tool(Tool::Multimeter);
                session.meter_mode = MeterMode::Resistance;
                session.select("J12");
            }
            _ => {}
        }
        if id == "nwr-040" {
            assert!(session.won, "dead core was not closed");
            continue;
        }
        assert!(
            session.fault_cleared(),
            "{id} not cleared burned={:?}",
            session.burned
        );
        session.toggle_power();
        assert!(session.won, "{id} did not post");
    }
}

#[test]
fn shroud_blocks_probe_until_removed() {
    let mut s = Session::start(case_by_id("nwr-001").unwrap());
    assert!(s.shroud_on);
    s.set_tool(Tool::Multimeter);
    s.meter_mode = MeterMode::Resistance;
    s.select("J12");
    assert!(s.last_reading.is_none());
    s.remove_shroud();
    s.select("J12");
    assert!(s.last_reading.as_deref().unwrap().contains("0.2"));
}

#[test]
fn progress_file_roundtrip() {
    let dir = std::env::temp_dir().join("esr-save-test");
    let _ = std::fs::remove_dir_all(&dir);
    std::env::set_var("ESR_SAVE_DIR", &dir);
    let mut progress = esr_core::Progress::new();
    progress.complete_lesson("day-01", 80);
    progress.complete_case("nwr-001", 900, 3);
    esr_core::save_progress_file(&progress).unwrap();
    let loaded = esr_core::load_progress_file().unwrap();
    assert!(loaded.lesson_done("day-01"));
    assert_eq!(loaded.best_scores[0].1, 900);
    assert!(esr_core::progress_path().ends_with("progress.json"));

    let mut bench = esr_core::Progress::new();
    bench.complete_case("nwr-001", 950, 3);
    esr_core::save_progress_file(&bench).unwrap();
    let merged = esr_core::load_progress_file().unwrap();
    assert!(merged.lesson_done("day-01"));
    assert!(merged.case_done("nwr-001"));
    assert_eq!(merged.best_scores[0].1, 950);

    let mut ui = merged.clone();
    while ui.take_badge_popup().is_some() {}
    ui.merge(&merged);
    assert!(ui.badge_queue.is_empty());
}

#[test]
fn powering_a_short_does_not_win() {
    let mut s = Session::start(case_by_id("nwr-001").unwrap());
    s.toggle_power();
    assert!(!s.won);
    assert!(!s.powered);
}
