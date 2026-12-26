use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::board::{board_by_id, GpuBoard, PartKind, Side};
use crate::i18n::Text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Inspect,
    Multimeter,
    BenchPsu,
    Thermal,
    Microscope,
    Flux,
    Iron,
    HotAir,
    Tweezers,
    Spare,
    Reflow,
    Reball,
    BiosClip,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MeterMode {
    Resistance,
    Diode,
    Voltage,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Fault {
    /// NWR-001: one driver MOSFET shorts both 12 V and memory.
    DriverMosfetDualShort,
    /// NWR-048: blown fuse plus dead driver MOSFET; PMIC may still run warm.
    BlownFuseDriver,
    /// NWR-002: PEX regulator has enable/VCC/VIN but no output.
    DeadPexRegulator,
    /// NWR-019: dropped card, 0.75 V rail shorted by a back-side capacitor.
    Shorted075Cap,
    /// NWR-013: B0 resistor reads 6K instead of the neighbour 360 ohm.
    BadB0Resistor,
    /// NWR-042: long screw punched the Strix 3090; 12 V short, about 3 A.
    ScrewOfDeath,
    /// NWR-071: sag ripped pads under the MSI 4080 core.
    SagRippedPads,
    /// NWR-025: cracked 5070 Ti PCB; only 5 V present.
    CrackedPcb,
    /// NWR-033: energy drink, chain of shorts, corroded fingers.
    EnergyDrink,
    /// NWR-044: half-broken resistor on the back of the MSI 5090 SUPRIM.
    HalfBrokenResistor,
    /// Niveau 0: measure R0 and compute current from the bench supply.
    TutorialOhm,
    /// NWR-035: fuse cracked inside, then memory A1.
    CrackedFuseMemory,
    /// NWR-015: excess thermal putty and a dirty BIOS switch.
    DirtyBiosSwitch,
    /// NWR-038: back-side U-gate torn off by the motherboard heatsink.
    TornUgate,
    /// NWR-050: both 8-pin power connectors melted.
    MeltedConnectors,
    /// NWR-040: dead core. Diagnose, then stop.
    DeadCore,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RepairCase {
    pub id: String,
    pub gpu_id: String,
    pub title: Text,
    pub ticket: Text,
    pub symptoms: Text,
    pub goal: Text,
    pub fault: Fault,
    pub fault_part: String,
    pub requires_lessons: Vec<String>,
    pub requires_cases: Vec<String>,
    pub tips: Vec<Text>,
    pub debrief: Text,
    pub practices: Text,
    pub source_id: String,
    pub video_url: String,
    pub video_title: String,
    pub start_removed: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct LogLine {
    pub fr: String,
    pub en: String,
    pub kind: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FxEvent {
    pub kind: String,
    pub part_id: Option<String>,
    pub intensity: f32,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub case: RepairCase,
    pub board: GpuBoard,
    pub side: Side,
    pub tool: Tool,
    pub meter_mode: MeterMode,
    pub selected: Option<String>,
    pub hover: Option<String>,
    pub powered: bool,
    pub injecting: bool,
    pub inject_volts: f32,
    pub inject_limit_a: f32,
    pub hot_temp_c: f32,
    pub hot_flow: f32,
    pub iron_temp_c: f32,
    pub heating: bool,
    pub temps: HashMap<String, f32>,
    pub flux: HashSet<String>,
    pub removed: HashSet<String>,
    pub replaced: HashSet<String>,
    pub burned: HashSet<String>,
    pub lifted_ok: HashSet<String>,
    pub reflowed: bool,
    pub reballed: bool,
    pub bios_ok: bool,
    pub diagnosed: bool,
    pub hints_used: usize,
    pub score: i32,
    pub mistakes: u32,
    pub elapsed_s: f32,
    pub log: Vec<LogLine>,
    pub fx: Vec<FxEvent>,
    pub last_reading: Option<String>,
    pub overlay: bool,
    pub won: bool,
    pub smoke: f32,
    pub held_part: Option<String>,
    pub streak: u32,
    pub why: String,
    pub shroud_on: bool,
}

impl Session {
    pub fn start(case: RepairCase) -> Self {
        let board = board_by_id(&case.gpu_id).expect("case gpu exists");
        let shroud_on = case.fault != Fault::TutorialOhm && !case.id.starts_with("niveau-");
        let mut temps = HashMap::new();
        for p in &board.parts {
            temps.insert(p.id.clone(), 24.0);
        }
        let mut s = Self {
            case,
            board,
            side: Side::Front,
            tool: Tool::Inspect,
            meter_mode: MeterMode::Resistance,
            selected: None,
            hover: None,
            powered: false,
            injecting: false,
            inject_volts: 1.0,
            inject_limit_a: 2.0,
            hot_temp_c: 380.0,
            hot_flow: 45.0,
            iron_temp_c: 350.0,
            heating: false,
            temps,
            flux: HashSet::new(),
            removed: HashSet::new(),
            replaced: HashSet::new(),
            burned: HashSet::new(),
            lifted_ok: HashSet::new(),
            reflowed: false,
            reballed: false,
            bios_ok: false,
            diagnosed: false,
            hints_used: 0,
            score: 1000,
            mistakes: 0,
            elapsed_s: 0.0,
            log: Vec::new(),
            fx: Vec::new(),
            last_reading: None,
            overlay: false,
            won: false,
            smoke: 0.0,
            held_part: None,
            streak: 0,
            why: String::new(),
            shroud_on,
        };
        for id in &s.case.start_removed {
            s.removed.insert(id.clone());
        }
        s.push_log(
            "Carte sur le tapis. Commence par un contrôle visuel, carte hors tension.",
            "Board on the mat. Start with a visual check, power off.",
            "info",
        );
        s
    }

    fn push_log(&mut self, fr: &str, en: &str, kind: &str) {
        self.log.push(LogLine {
            fr: fr.into(),
            en: en.into(),
            kind: kind.into(),
        });
        if self.log.len() > 80 {
            self.log.remove(0);
        }
    }

    fn fx(&mut self, kind: &str, part: Option<&str>, intensity: f32) {
        self.fx.push(FxEvent {
            kind: kind.into(),
            part_id: part.map(|s| s.to_string()),
            intensity,
        });
    }

    pub fn take_fx(&mut self) -> Vec<FxEvent> {
        std::mem::take(&mut self.fx)
    }

    pub fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
        self.heating = false;
    }

    pub fn flip(&mut self) {
        self.side = match self.side {
            Side::Front => Side::Back,
            Side::Back => Side::Front,
        };
        self.heating = false;
    }

    pub fn select(&mut self, id: &str) {
        if self.board.part(id).is_none() {
            return;
        }
        if self.shroud_on && id != "SHROUD" {
            self.push_log(
                "Retire d'abord le carénage : on ne sonde pas à travers les ventilateurs.",
                "Remove the shroud first: you cannot probe through the fans.",
                "warn",
            );
            return;
        }
        if id == "SHROUD" {
            self.remove_shroud();
            return;
        }
        self.selected = Some(id.to_string());
        match self.tool {
            Tool::Inspect => self.inspect(id),
            Tool::Multimeter => self.probe(id),
            Tool::Thermal => self.thermal(id),
            Tool::Microscope => self.microscope(id),
            Tool::Flux => self.apply_flux(id),
            Tool::Tweezers => self.tweezer(id),
            Tool::Spare => self.place_spare(id),
            Tool::BiosClip => self.flash_bios(id),
            Tool::BenchPsu => self.inject_on(id),
            Tool::Iron | Tool::HotAir | Tool::Reflow | Tool::Reball => {}
        }
    }

    fn inspect(&mut self, id: &str) {
        let Some(part) = self.board.part(id).cloned() else {
            return;
        };
        if self.burned.contains(id) {
            self.push_log(
                &format!("{} : traces de brûlure, odeur de vernis.", part.label),
                &format!("{}: burn marks, varnish smell.", part.label),
                "warn",
            );
            return;
        }
        if self.removed.contains(id) {
            self.push_log(
                &format!("{} : empreinte vide, pads visibles.", part.label),
                &format!("{}: empty footprint, pads visible.", part.label),
                "info",
            );
            return;
        }
        match (self.case.fault, id) {
            (Fault::DriverMosfetDualShort, "DRV") => {
                self.push_log(
                    "Zone fondue près du driver MOSFET. Le connecteur d'alimentation a l'air correct.",
                    "Melted area near the driver MOSFET. The power connector looks OK.",
                    "clue",
                );
            }
            (Fault::BlownFuseDriver, "FUSE") => {
                self.push_log(
                    "Le fusible n'a pas l'air franc. Il faudra le mesurer.",
                    "The fuse does not look conclusive. It needs a measurement.",
                    "info",
                );
            }
            (Fault::DeadPexRegulator, "GPU") => {
                self.push_log(
                    "Autocollant jauni et cœur plus sombre : la carte a déjà subi un reflow.",
                    "Yellowed sticker and a darker die: this board was already reflowed.",
                    "clue",
                );
            }
            (Fault::Shorted075Cap, "C075B") | (Fault::Shorted075Cap, "C075C") => {
                self.push_log(
                    "Empreinte vide au dos : un petit composant a été arraché.",
                    "Empty footprint on the back: a small part was knocked off.",
                    "clue",
                );
            }
            (Fault::BadB0Resistor, "RB0") => {
                self.push_log(
                    "La résistance près de B0 ressemble à ses voisines. Il faut la mesurer.",
                    "The resistor near B0 looks like its neighbours. It has to be measured.",
                    "info",
                );
            }
            _ => {
                self.push_log(
                    &format!("{} : rien d'anormal à l'œil.", part.label),
                    &format!("{}: nothing obvious by eye.", part.label),
                    "info",
                );
            }
        }
    }

    fn probe(&mut self, id: &str) {
        let Some(part) = self.board.part(id).cloned() else {
            return;
        };
        if self.removed.contains(id) && !self.replaced.contains(id) {
            self.last_reading = Some("OL".into());
            self.push_log(
                "Sonde dans le vide : OL.",
                "Probe on empty pads: OL.",
                "meter",
            );
            self.fx("probe", Some(id), 0.4);
            return;
        }
        let reading = match self.meter_mode {
            MeterMode::Resistance => {
                if self.powered || self.injecting {
                    self.mistakes += 1;
                    self.score -= 40;
                    self.push_log(
                        "Ne mesure jamais une résistance sous tension !",
                        "Never measure resistance on a live board!",
                        "warn",
                    );
                    "---".into()
                } else {
                    self.resistance_reading(id, &part.rail)
                }
            }
            MeterMode::Diode => {
                if self.powered || self.injecting {
                    self.mistakes += 1;
                    self.score -= 40;
                    "---".into()
                } else {
                    format!("{:.3} V", self.diode_drop(id, part.kind))
                }
            }
            MeterMode::Voltage => {
                if !self.powered && !self.injecting {
                    "0.00 V".into()
                } else {
                    format!("{:.2} V", self.voltage_on(id, &part.rail))
                }
            }
        };
        self.last_reading = Some(reading.clone());
        self.fx("probe", Some(id), 0.6);
        self.push_log(
            &format!("{} → {}", part.label, reading),
            &format!("{} → {}", part.label, reading),
            "meter",
        );
        self.maybe_diagnose(id, &reading);
    }

    fn resistance_reading(&self, id: &str, rail: &str) -> String {
        if self.removed.contains(id) && !self.replaced.contains(id) {
            return "OL".into();
        }
        if id == "R0" {
            return "4.0 Ω".into();
        }
        if id == "RDP"
            && self.case.fault == Fault::HalfBrokenResistor
            && !self.replaced.contains("RDP")
        {
            return "1000 Ω".into();
        }
        if id == "RB0" || id == "RN1" {
            let ohms = if id == "RN1" || self.replaced.contains("RB0") {
                360.0
            } else if self.case.fault == Fault::BadB0Resistor {
                6000.0
            } else {
                360.0
            };
            return format!("{:.0} Ω", ohms);
        }
        if id == "FUSE" {
            if (self.case.fault == Fault::BlownFuseDriver
                || self.case.fault == Fault::CrackedFuseMemory)
                && !self.replaced.contains("FUSE")
            {
                return "440000 Ω".into();
            }
            return "20000 Ω".into();
        }
        format!("{:.1} Ω", self.resistance_to_gnd(rail, id))
    }

    fn resistance_to_gnd(&self, rail: &str, id: &str) -> f32 {
        if self.burned.contains(id) {
            return 0.4;
        }
        let cleared = self.fault_cleared();
        match self.case.fault {
            Fault::DriverMosfetDualShort if !cleared => {
                if rail == "12v" || rail == "vram" || id == "DRV" || id == "J12" {
                    0.2
                } else if rail == "core" {
                    12.0
                } else {
                    80.0
                }
            }
            Fault::BlownFuseDriver if !cleared => {
                if id == "J12" {
                    440000.0
                } else if rail == "12v" || id == "AL00" {
                    0.3
                } else if rail == "vram" {
                    50.0
                } else {
                    90.0
                }
            }
            Fault::BlownFuseDriver => {
                if rail == "12v" && !self.replaced.contains("PMIC") {
                    480.0
                } else if rail == "12v" {
                    4000.0
                } else {
                    80.0
                }
            }
            Fault::Shorted075Cap if !self.removed.contains("C075") => {
                if rail == "075" || id == "C075" {
                    0.3
                } else if rail == "12v" {
                    800.0
                } else {
                    70.0
                }
            }
            Fault::Shorted075Cap => {
                if rail == "075" {
                    45.0
                } else {
                    80.0
                }
            }
            Fault::ScrewOfDeath if !cleared => {
                if rail == "12v" || id == "DRV" || id == "J12" {
                    0.2
                } else {
                    80.0
                }
            }
            Fault::EnergyDrink if !cleared => {
                if rail == "12v" && self.replaced.contains("QM1") && self.replaced.contains("DRV") {
                    6.0
                } else if rail == "12v" || rail == "5v" || id == "J12" {
                    0.3
                } else {
                    70.0
                }
            }
            Fault::TutorialOhm if self.case.id == "niveau-07" => {
                if rail == "12v" || id == "J12" || id == "GPU" {
                    0.2
                } else {
                    80.0
                }
            }
            Fault::TutorialOhm => 4.0,
            Fault::CrackedFuseMemory if !cleared => {
                if id == "FUSE" || rail == "12v" {
                    440000.0
                } else if id == "U2" || rail == "vram" {
                    0.4
                } else {
                    80.0
                }
            }
            Fault::DeadCore if !self.won => {
                if rail == "core" || rail == "075" || rail == "1v8" || id == "GPU" {
                    0.2
                } else if rail == "12v" {
                    360.0
                } else {
                    70.0
                }
            }
            Fault::TornUgate if !cleared => {
                if rail == "pex" || rail == "pcie" || id == "UGATE" {
                    0.4
                } else {
                    90.0
                }
            }
            Fault::DirtyBiosSwitch
            | Fault::MeltedConnectors
            | Fault::CrackedFuseMemory
            | Fault::DeadCore
            | Fault::TornUgate => {
                if rail == "12v" {
                    900.0
                } else {
                    80.0
                }
            }
            Fault::HalfBrokenResistor if id == "RDP" && !cleared => 1000.0,
            Fault::HalfBrokenResistor if rail == "vram" => 4.0,
            Fault::CrackedPcb
            | Fault::SagRippedPads
            | Fault::ScrewOfDeath
            | Fault::EnergyDrink
            | Fault::HalfBrokenResistor => {
                if rail == "12v" {
                    900.0
                } else if rail == "vram" {
                    52.0
                } else {
                    80.0
                }
            }
            Fault::DeadPexRegulator | Fault::BadB0Resistor | Fault::DriverMosfetDualShort => {
                if rail == "pex" || rail == "pcie" {
                    6.0
                } else if rail == "12v" {
                    900.0
                } else if rail == "core" {
                    10.5
                } else if rail == "vram" {
                    52.0
                } else {
                    120.0
                }
            }
        }
    }

    fn diode_drop(&self, id: &str, kind: PartKind) -> f32 {
        if !self.fault_cleared()
            && self.case.fault == Fault::DriverMosfetDualShort
            && (id == "DRV" || id == "J12")
        {
            return 0.004;
        }
        if !self.fault_cleared() && self.case.fault == Fault::BlownFuseDriver && id == "AL00" {
            return 0.004;
        }
        if self.case.fault == Fault::DeadPexRegulator && (id == "PCIE" || id == "GS9216") {
            return 0.800;
        }
        match kind {
            PartKind::Mosfet => 0.462,
            PartKind::GpuDie => 0.380,
            PartKind::Vram => 0.510,
            PartKind::Bios => 0.620,
            _ => 0.700,
        }
    }

    fn voltage_on(&self, id: &str, rail: &str) -> f32 {
        if self.injecting {
            if rail == "12v" || rail == self.inject_rail() {
                return self.inject_volts;
            }
            return 0.0;
        }
        if !self.powered {
            return 0.0;
        }
        if !self.fault_cleared() {
            return match self.case.fault {
                Fault::DriverMosfetDualShort | Fault::BlownFuseDriver | Fault::Shorted075Cap => {
                    if rail == "12v" && self.case.fault != Fault::Shorted075Cap {
                        0.2
                    } else {
                        0.0
                    }
                }
                Fault::DeadPexRegulator => match rail {
                    "12v" => 12.1,
                    "core" => 0.90,
                    "vram" => 1.35,
                    "3v3" => 3.30,
                    "pex" | "pcie" => 0.0,
                    _ => 1.8,
                },
                Fault::CrackedPcb => match rail {
                    "5v" | "3v3" => 5.0,
                    _ => 0.0,
                },
                Fault::HalfBrokenResistor => match rail {
                    "12v" => 12.1,
                    "3v3" => 5.0,
                    "1v8" => 1.8,
                    "core" => 0.0,
                    "vram" | "pex" | "pcie" => 0.0,
                    _ => 1.2,
                },
                Fault::SagRippedPads => match rail {
                    "12v" => 12.1,
                    _ => 0.0,
                },
                Fault::ScrewOfDeath | Fault::EnergyDrink => 0.0,
                Fault::TutorialOhm => 12.0,
                Fault::DeadCore => 0.0,
                Fault::CrackedFuseMemory | Fault::DirtyBiosSwitch | Fault::MeltedConnectors => {
                    match rail {
                        "12v" => 12.1,
                        "core" => 0.90,
                        "vram" => 1.35,
                        "3v3" => 3.3,
                        _ => 0.0,
                    }
                }
                Fault::TornUgate => match rail {
                    "12v" => 12.1,
                    "pex" | "pcie" => 0.0,
                    _ => 1.0,
                },
                Fault::BadB0Resistor => match rail {
                    "12v" => 12.1,
                    "core" => 0.90,
                    "vram" => 1.35,
                    "3v3" => 3.3,
                    "pex" => 1.0,
                    _ => 0.0,
                },
            };
        }
        let _ = id;
        match rail {
            "12v" => 12.10,
            "core" => 0.92,
            "vram" => 1.35,
            "3v3" => 3.31,
            "pcie" | "pex" => 1.00,
            "075" => 0.75,
            _ => 0.0,
        }
    }

    fn inject_rail(&self) -> &str {
        match self.case.fault {
            Fault::Shorted075Cap => "075",
            Fault::DriverMosfetDualShort => "12v",
            _ => "12v",
        }
    }

    fn maybe_diagnose(&mut self, id: &str, reading: &str) {
        let hit = match self.case.fault {
            Fault::DriverMosfetDualShort => {
                (id == "J12" || id == "DRV" || id.starts_with('U'))
                    && (reading.contains("0.2") || reading.contains("0.004"))
            }
            Fault::BlownFuseDriver => id == "FUSE" && reading.contains("440000"),
            Fault::DeadPexRegulator => id == "GS9216" && reading.contains("0.00"),
            Fault::Shorted075Cap => id == "C075" && reading.contains("0.3"),
            Fault::BadB0Resistor => id == "RB0" && reading.contains("6000"),
            Fault::ScrewOfDeath => (id == "J12" || id == "DRV") && reading.contains("0.2"),
            Fault::SagRippedPads => id == "GPU",
            Fault::CrackedPcb => id == "CRACK",
            Fault::EnergyDrink => (id == "J12" || id == "QM1") && reading.contains("0.3"),
            Fault::HalfBrokenResistor => id == "RDP" && reading.contains("1000"),
            Fault::TutorialOhm => match self.case.id.as_str() {
                "niveau-05" => id == "RN1" && reading.contains("360"),
                "niveau-07" => (id == "J12" || id == "GPU") && reading.contains("0.2"),
                "niveau-04" => (id == "R0" && reading.contains("4.0")) || reading.contains("12."),
                _ => id == "R0" && reading.contains("4.0"),
            },
            Fault::CrackedFuseMemory => id == "FUSE" && reading.contains("440000"),
            Fault::DirtyBiosSwitch => id == "BIOS",
            Fault::TornUgate => id == "UGATE" || id == "PAD",
            Fault::MeltedConnectors => id == "J12" || id == "J81",
            Fault::DeadCore => id == "GPU" && reading.contains("0.2"),
        };
        if hit && !self.diagnosed {
            self.diagnosed = true;
            self.streak += 1;
            self.why = why_for(self.case.fault).into();
            self.score += 80;
            if self.case.fault == Fault::TutorialOhm {
                self.push_log(
                    "Mesure confirmée. Règle 12 V si besoin, puis mise sous tension pour lire le courant.",
                    "Measurement confirmed. Set 12 V if needed, then power on to read the current.",
                    "ok",
                );
            } else {
                self.push_log(
                    "Diagnostic confirmé par la mesure. Passe à la réparation, carte hors tension.",
                    "Diagnosis confirmed by measurement. Move to repair, board powered off.",
                    "ok",
                );
            }
        }
    }

    fn thermal(&mut self, id: &str) {
        if !self.powered && !self.injecting && !self.heating {
            self.push_log(
                "Caméra thermique : tout est froid. Injecte 1 V ou chauffe pour voir un point chaud.",
                "Thermal camera: everything is cold. Inject 1 V or apply heat to see a hot spot.",
                "info",
            );
            return;
        }
        let t = *self.temps.get(id).unwrap_or(&24.0);
        let hot = (self.injecting
            && !self.fault_cleared()
            && ((self.case.fault == Fault::DriverMosfetDualShort && id == "DRV")
                || (self.case.fault == Fault::BlownFuseDriver && id == "AL00")
                || (self.case.fault == Fault::Shorted075Cap && id == "C075")
                || (self.case.fault == Fault::ScrewOfDeath && id == "DRV")
                || (self.case.fault == Fault::EnergyDrink && id == "QM1")))
            || (self.powered
                && self.case.fault == Fault::BlownFuseDriver
                && id == "PMIC"
                && self.replaced.contains("AL00")
                && !self.replaced.contains("PMIC"));
        let shown = if hot && id == "PMIC" {
            36.0
        } else if hot {
            78.0
        } else {
            t
        };
        self.last_reading = Some(format!("{shown:.0} °C"));
        self.fx("thermal", Some(id), if hot { 1.0 } else { 0.3 });
        if hot {
            if !self.diagnosed {
                self.diagnosed = true;
                self.score += 80;
            }
            self.push_log(
                &format!("{id} chauffe tout de suite sous injection : le court est ici."),
                &format!("{id} heats immediately under injection: the short is here."),
                "clue",
            );
        } else {
            self.push_log(
                &format!("{id} : {shown:.0} °C"),
                &format!("{id}: {shown:.0} °C"),
                "meter",
            );
        }
    }

    fn microscope(&mut self, id: &str) {
        self.fx("zoom", Some(id), 1.0);
        match (self.case.fault, id) {
            (Fault::DriverMosfetDualShort, "DRV") => {
                if !self.diagnosed {
                    self.diagnosed = true;
                    self.score += 40;
                }
                self.push_log(
                    "Microscope : zone fondue / explosée près du driver MOSFET. Connecteur OK.",
                    "Microscope: melted or exploded area near the driver MOSFET. Connector OK.",
                    "clue",
                );
            }
            (Fault::DeadPexRegulator, "GPU") => {
                self.push_log(
                    "Cœur noirci, traces d'un reflow précédent. Le reflow n'est pas la réparation.",
                    "Darkened die, signs of a previous reflow. Reflow is not the repair.",
                    "clue",
                );
            }
            (Fault::Shorted075Cap, "C075") => {
                self.push_log(
                    "Au dos : ce condensateur est sur le rail 0,75 V. D'autres petits composants manquent à côté.",
                    "On the back: this capacitor sits on the 0.75 V rail. Other tiny parts are missing nearby.",
                    "clue",
                );
            }
            (Fault::BlownFuseDriver, "FUSE") => {
                self.push_log(
                    "Le fusible se mesure, il ne se juge pas seulement à l'œil.",
                    "The fuse is judged by measurement, not only by eye.",
                    "info",
                );
            }
            (Fault::BadB0Resistor, "RB0") => {
                self.push_log(
                    "Rien de spectaculaire. Compare sa valeur avec la résistance voisine.",
                    "Nothing dramatic. Compare its value with the neighbour resistor.",
                    "info",
                );
            }
            (Fault::DirtyBiosSwitch, "BIOS") => {
                self.diagnosed = true;
                self.push_log(
                    "Mastic en excès, puis switch BIOS encrassé. Nettoie avant de conclure.",
                    "Excess putty, then a dirty BIOS switch. Clean before concluding.",
                    "clue",
                );
            }
            (Fault::TornUgate, "UGATE") | (Fault::TornUgate, "PAD") => {
                self.diagnosed = true;
                self.push_log(
                    "Au dos : le U-gate est arraché, un pad est parti avec lui.",
                    "On the back: the U-gate is torn off, and a pad went with it.",
                    "clue",
                );
            }
            (Fault::MeltedConnectors, "J12") | (Fault::MeltedConnectors, "J81") => {
                self.diagnosed = true;
                self.push_log(
                    "Les deux connecteurs 8 broches sont fondus. Pas de court sur les rails.",
                    "Both 8-pin connectors are melted. The rails are not shorted.",
                    "clue",
                );
            }
            (Fault::DeadCore, "GPU") => {
                self.push_log(
                    "Le coin du cœur est suspect. Mesure les rails du cœur avant de remplacer quoi que ce soit.",
                    "A corner of the die looks suspect. Measure the core rails before replacing anything.",
                    "clue",
                );
            }
            (Fault::CrackedFuseMemory, "FUSE") => {
                self.push_log(
                    "Le fusible a l'air intact. Il faut le mesurer : une fissure interne ne se voit pas.",
                    "The fuse looks intact. Measure it: an internal crack does not show.",
                    "info",
                );
            }
            _ => {
                self.push_log(
                    "Microscope : pads et marquages lisibles, rien de décisif.",
                    "Microscope: pads and markings readable, nothing decisive.",
                    "info",
                );
            }
        }
    }

    fn apply_flux(&mut self, id: &str) {
        if self.powered {
            self.punish_live("Le flux sur une carte sous tension, non.");
            return;
        }
        self.flux.insert(id.to_string());
        self.streak += 1;
        self.why = "Le flux aide la chaleur à passer et limite l'oxydation des pads.".into();
        self.fx("flux", Some(id), 0.7);
        self.push_log(
            &format!("Flux posé sur {id}. Ça aide la chaleur à passer et limite l'oxydation."),
            &format!("Flux applied on {id}. It helps heat transfer and limits oxidation."),
            "ok",
        );
    }

    fn tweezer(&mut self, id: &str) {
        if self.powered {
            self.punish_live("Pince sous tension : risque de court et de brûlure.");
            return;
        }
        if self.removed.contains(id) {
            return;
        }
        let t = *self.temps.get(id).unwrap_or(&24.0);
        let needs_heat = matches!(
            self.board.part(id).map(|p| p.kind),
            Some(
                PartKind::Mosfet
                    | PartKind::Capacitor
                    | PartKind::Pwm
                    | PartKind::Vram
                    | PartKind::Bios
                    | PartKind::Fuse
                    | PartKind::Regulator
                    | PartKind::Resistor
            )
        );
        if needs_heat && t < 180.0 {
            self.mistakes += 1;
            self.score -= 30;
            self.push_log(
                "Les pads n'ont pas fondu. Chauffe d'abord, sinon tu arraches les pistes.",
                "The pads have not melted. Heat first, or you will rip the traces.",
                "warn",
            );
            self.fx("spark", Some(id), 0.5);
            return;
        }
        if needs_heat && !self.flux.contains(id) {
            self.score -= 20;
            self.push_log(
                "Sans flux, la pièce vient mal. Les pads souffrent.",
                "Without flux the part comes off poorly. The pads suffer.",
                "warn",
            );
        }
        self.removed.insert(id.to_string());
        self.held_part = Some(id.to_string());
        self.fx("lift", Some(id), 0.8);
        self.push_log(
            &format!("{id} retiré. Pose une pièce neuve identique."),
            &format!("{id} removed. Fit an identical new part."),
            "ok",
        );
    }

    fn place_spare(&mut self, id: &str) {
        if id == "CRACK" && self.case.fault == Fault::CrackedPcb {
            self.replaced.insert(id.to_string());
            self.push_log(
                "Fils de pontage posés sur la fissure, 35 AWG pour l'alimentation et 40 AWG pour le signal.",
                "Jumper wires placed on the crack, 35 AWG for power and 40 AWG for signal.",
                "ok",
            );
            return;
        }
        if !self.removed.contains(id) {
            self.push_log(
                "Il faut d'abord retirer la pièce défectueuse.",
                "Remove the failed part first.",
                "warn",
            );
            return;
        }
        if self.replaced.contains(id) {
            return;
        }
        let t = *self.temps.get(id).unwrap_or(&24.0);
        if t < 160.0 && !self.flux.contains(id) {
            self.push_log(
                "Remets du flux et un peu de chaleur pour asseoir la pièce neuve.",
                "Add flux and a little heat to seat the new part.",
                "warn",
            );
            return;
        }
        self.replaced.insert(id.to_string());
        self.held_part = None;
        self.fx("place", Some(id), 0.7);
        self.push_log(
            &format!("Pièce neuve soudée sur {id}."),
            &format!("New part soldered on {id}."),
            "ok",
        );
    }

    fn flash_bios(&mut self, id: &str) {
        if id != "BIOS" && id != "BIOSB" {
            self.push_log(
                "Le clip SPI se pose sur la puce BIOS.",
                "The SPI clip goes on the BIOS chip.",
                "warn",
            );
            return;
        }
        if self.powered {
            self.punish_live("Débranche avant de clipser le BIOS.");
            return;
        }
        if true {
            self.push_log(
                "Dump BIOS : contenu cohérent. Ce n'est pas le défaut de cette carte.",
                "BIOS dump: contents look coherent. That is not this board's fault.",
                "info",
            );
            return;
        }
        self.bios_ok = true;
        self.diagnosed = true;
        self.fx("flash", Some(id), 1.0);
        self.push_log(
            "BIOS relu, fichier corrompu, flash de l'image saine. Vérifie le checksum.",
            "BIOS dumped, file corrupt, healthy image flashed. Check the checksum.",
            "ok",
        );
    }

    fn inject_on(&mut self, id: &str) {
        if self.powered {
            self.push_log(
                "Coupe l'alim de la carte avant d'injecter.",
                "Turn the board PSU off before injecting.",
                "warn",
            );
            return;
        }
        let Some(part) = self.board.part(id).cloned() else {
            return;
        };
        if part.rail != "12v" && part.rail != "vram" && part.rail != "core" && part.rail != "075" {
            self.push_log(
                "Injecte sur le rail suspect, pas au hasard.",
                "Inject on the suspect rail, not at random.",
                "warn",
            );
            return;
        }
        if self.inject_volts > 1.2 {
            self.mistakes += 1;
            self.score -= 80;
            self.smoke = 1.0;
            self.fx("smoke", Some(id), 1.0);
            self.fx("spark", Some(id), 1.0);
            if self.inject_volts >= 5.0 {
                self.burned.insert(id.to_string());
                self.push_log(
                    "Injection trop haute : tu viens de stresser un rail déjà en court. Baisse à 1 V.",
                    "Injection too high: you stressed a rail that is already shorted. Drop to 1 V.",
                    "bad",
                );
            } else {
                self.push_log(
                    "Un peu haut pour un court. Reste autour de 1 V, courant limité.",
                    "A bit high for a short. Stay around 1 V, current limited.",
                    "warn",
                );
            }
        }
        self.injecting = true;
        self.fx("inject", Some(id), 0.8);
        self.push_log(
            &format!(
                "Injection {:.2} V / {:.1} A sur {}. Passe la caméra thermique.",
                self.inject_volts, self.inject_limit_a, part.rail
            ),
            &format!(
                "Injecting {:.2} V / {:.1} A on {}. Use the thermal camera.",
                self.inject_volts, self.inject_limit_a, part.rail
            ),
            "ok",
        );
    }

    pub fn stop_inject(&mut self) {
        self.injecting = false;
        self.why =
            "Couper l'injection avant de chauffer : on ne soude pas une carte alimentée.".into();
        self.push_log("Injection coupée.", "Injection stopped.", "info");
    }

    pub fn toggle_power(&mut self) {
        if self.injecting {
            self.push_log(
                "Coupe d'abord l'injection.",
                "Stop injection first.",
                "warn",
            );
            return;
        }
        if self.heating {
            self.push_log(
                "Pas d'alimentation pendant que tu chauffes.",
                "No power while you are heating.",
                "warn",
            );
            return;
        }
        self.powered = !self.powered;
        if self.powered {
            self.fx("power", None, 0.6);
            if self.fault_cleared() && self.burned.is_empty() {
                self.won = true;
                self.score += 120;
                self.push_log(
                    "Mise sous tension : les rails montent, pas de fumée. Carte réparée.",
                    "Power on: rails come up, no smoke. Board repaired.",
                    "ok",
                );
            } else if !self.fault_cleared() {
                self.mistakes += 1;
                self.score -= 60;
                match self.case.fault {
                    Fault::DriverMosfetDualShort
                    | Fault::BlownFuseDriver
                    | Fault::Shorted075Cap
                    | Fault::ScrewOfDeath
                    | Fault::EnergyDrink => {
                        self.smoke = 1.0;
                        let fault_part = self.case.fault_part.clone();
                        self.fx("smoke", Some(&fault_part), 1.0);
                        self.fx("spark", Some(&fault_part), 1.0);
                        self.push_log(
                            "Court-circuit ou fusible ouvert : l'alim limite. Coupe tout de suite.",
                            "Short or open fuse: the PSU limits. Cut power now.",
                            "bad",
                        );
                    }
                    Fault::DeadPexRegulator => {
                        self.push_log(
                            "La carte tire du courant, mais la tension PEX reste à 0. Pas de détection.",
                            "The card draws current, but PEX voltage stays at 0. No detect.",
                            "warn",
                        );
                    }
                    Fault::BadB0Resistor => {
                        self.push_log(
                            "Erreur 43 / erreurs mémoire sur B0. Les rails sont là : ce n'est pas un court.",
                            "Error 43 / memory errors on B0. Rails are present: this is not a short.",
                            "warn",
                        );
                    }
                    Fault::SagRippedPads => {
                        self.push_log(
                            "Détectée, mais pas d'image. Le microscope montre des pads arrachés sous le cœur.",
                            "Detected, but no picture. The microscope shows ripped pads under the die.",
                            "warn",
                        );
                    }
                    Fault::CrackedPcb => {
                        self.push_log(
                            "Seul le 5 V est présent. 1,8 V, 1,2 V et PEX manquent. La fissure se voit des deux côtés.",
                            "Only 5 V is present. 1.8 V, 1.2 V and PEX are missing. The crack shows on both sides.",
                            "warn",
                        );
                    }
                    Fault::HalfBrokenResistor => {
                        self.push_log(
                            "Environ 1 A. 5 V, 1,8 V et 1,2 V sont là. PEX, mémoire, MSVDD et NVVDD manquent.",
                            "About 1 A. 5 V, 1.8 V and 1.2 V are present. PEX, memory, MSVDD and NVVDD are missing.",
                            "warn",
                        );
                    }
                    Fault::TutorialOhm => {
                        self.push_log(
                            "Exercice : R0 = 4 Ω, U = 12 V, I = 3 A.",
                            "Exercise: R0 = 4 Ω, V = 12 V, I = 3 A.",
                            "ok",
                        );
                    }
                    Fault::CrackedFuseMemory => {
                        self.push_log(
                            "Aucun courant : le 12 V entre et ne sort pas. Mesure le fusible.",
                            "No current: 12 V comes in and does not leave. Measure the fuse.",
                            "warn",
                        );
                    }
                    Fault::DirtyBiosSwitch => {
                        self.push_log(
                            "Environ 3,2 A, écran noir. Regarde le mastic et le switch BIOS.",
                            "About 3.2 A, black screen. Look at the putty and the BIOS switch.",
                            "warn",
                        );
                    }
                    Fault::TornUgate => {
                        self.push_log(
                            "Carte non détectée. Retourne-la : un composant du dos a pu être arraché.",
                            "Card not detected. Flip it: a back-side part may have been torn off.",
                            "warn",
                        );
                    }
                    Fault::MeltedConnectors => {
                        self.push_log(
                            "Pas de court. Les connecteurs d'alimentation sont fondus.",
                            "No short. The power connectors are melted.",
                            "warn",
                        );
                    }
                    Fault::DeadCore => {
                        self.push_log(
                            "Seulement 0,8 A. Les rails du cœur sont en court. Ce n'est pas une pièce autour.",
                            "Only 0.8 A. The core rails are shorted. This is not a nearby part.",
                            "warn",
                        );
                    }
                }
                self.powered = false;
            } else {
                self.smoke = 0.8;
                self.fx("smoke", None, 0.8);
                self.push_log(
                    "Une pièce a été brûlée pendant la réparation. La carte n'est pas saine.",
                    "A part was burned during the repair. The board is not healthy.",
                    "bad",
                );
                self.powered = false;
            }
        } else {
            self.push_log("Carte hors tension.", "Board powered off.", "info");
        }
    }

    pub fn start_heat(&mut self) {
        if self.powered || self.injecting {
            self.punish_live("On ne chauffe pas une carte alimentée.");
            return;
        }
        if self.selected.is_none() {
            self.push_log(
                "Choisis un composant à chauffer.",
                "Pick a component to heat.",
                "warn",
            );
            return;
        }
        self.heating = true;
    }

    pub fn stop_heat(&mut self) {
        self.heating = false;
    }

    pub fn tick(&mut self, dt: f32) {
        self.elapsed_s += dt;
        if self.smoke > 0.0 {
            self.smoke = (self.smoke - dt * 0.25).max(0.0);
        }
        // cool
        let ids: Vec<String> = self.temps.keys().cloned().collect();
        let fault_part = self.case.fault_part.clone();
        let hold_fault = self.injecting && !self.fault_cleared();
        let heating = self.heating;
        for id in &ids {
            if let Some(t) = self.temps.get_mut(id) {
                let held_hot = hold_fault && id == &fault_part;
                if !heating && !held_hot {
                    *t += (24.0 - *t) * (0.35 * dt);
                }
            }
        }
        if self.injecting && !self.fault_cleared() {
            let fault = self.case.fault_part.clone();
            if let Some(temp) = self.temps.get_mut(&fault) {
                // 1 V into a short warms the failed part; the camera reads this rise.
                *temp += (82.0 - *temp) * (1.6 * dt).min(1.0);
            }
        }
        if self.powered
            && self.case.fault == Fault::BlownFuseDriver
            && self.replaced.contains("AL00")
            && !self.replaced.contains("PMIC")
        {
            if let Some(temp) = self.temps.get_mut("PMIC") {
                *temp += (36.0 - *temp) * (0.8 * dt).min(1.0);
            }
        }
        if !self.heating {
            return;
        }
        let Some(target) = self.selected.clone() else {
            return;
        };
        let tool = self.tool;
        let (setpoint, radius, rate) = match tool {
            Tool::HotAir | Tool::Reflow | Tool::Reball => {
                let flow = (self.hot_flow / 100.0).clamp(0.15, 1.0);
                let rate = if matches!(tool, Tool::Reflow | Tool::Reball) {
                    90.0 * flow
                } else {
                    55.0 * flow
                };
                (self.hot_temp_c, 70.0 + self.hot_flow * 0.6, rate)
            }
            Tool::Iron => (self.iron_temp_c, 22.0, 70.0),
            _ => return,
        };

        if matches!(tool, Tool::Reflow | Tool::Reball) && target != "GPU" {
            // still heats, but reflow is meant for the die
        }

        let neighbor_ids: Vec<String> = self
            .board
            .neighbors(&target, radius)
            .into_iter()
            .map(|p| p.id.clone())
            .collect();

        self.heat_one(&target, setpoint, rate, dt);
        for nid in neighbor_ids {
            self.heat_one(&nid, setpoint * 0.72, rate * 0.45, dt);
        }

        if self.flux.contains(&target) {
            let t = *self.temps.get(&target).unwrap_or(&24.0);
            if t > 160.0 {
                self.smoke = (self.smoke + dt * 0.15).min(0.55);
                self.fx("fume", Some(&target), 0.3);
            }
        }

        if matches!(tool, Tool::Reflow) && target == "GPU" {
            let t = *self.temps.get("GPU").unwrap_or(&24.0);
            if (220.0..=255.0).contains(&t) && self.flux.contains("GPU") && false {
                self.reflowed = true;
            }
        }
        if matches!(tool, Tool::Reball) && (target == "GPU" || target == "U2") {
            let t = *self.temps.get(&target).unwrap_or(&24.0);
            if t >= 230.0
                && (self.removed.contains(&target)
                    || self.case.fault == Fault::SagRippedPads
                    || (target == "U2" && self.case.fault == Fault::CrackedFuseMemory))
            {
                self.reballed = true;
                if target == "U2" {
                    self.replaced.insert("U2".into());
                }
                self.push_log(
                    "Pads réparés, cœur rebillé.",
                    "Pads repaired, die reballed.",
                    "ok",
                );
            }
        }
    }

    fn heat_one(&mut self, id: &str, setpoint: f32, rate: f32, dt: f32) {
        let Some(part) = self.board.part(id).cloned() else {
            return;
        };
        let t = {
            let entry = self.temps.entry(id.to_string()).or_insert(24.0);
            *entry += (setpoint - *entry) * (rate / 100.0) * dt;
            *entry
        };
        let limit = part.kind.burn_c();
        if t > limit && !self.burned.contains(id) {
            self.burned.insert(id.to_string());
            self.mistakes += 1;
            self.score -= 150;
            self.smoke = 1.0;
            self.fx("smoke", Some(id), 1.0);
            self.fx("spark", Some(id), 0.9);
            let plastic = part.kind.plastic();
            self.push_log(
                &format!(
                    "{id} a brûlé ({t:.0} °C). {}",
                    if plastic {
                        "Le plastique du connecteur n'aime pas l'air chaud."
                    } else {
                        "Trop chaud ou trop longtemps."
                    }
                ),
                &format!(
                    "{id} burned ({t:.0} °C). {}",
                    if plastic {
                        "Connector plastic does not like hot air."
                    } else {
                        "Too hot, or held too long."
                    }
                ),
                "bad",
            );
        } else if t > limit - 30.0 {
            self.fx("warnheat", Some(id), 0.4);
        }
        if (Tool::Reflow == self.tool || Tool::Reball == self.tool)
            && id != "GPU"
            && t > 200.0
            && part.kind == PartKind::Vram
            && !self.flux.contains(id)
        {
            // nearby VRAM getting hot without flux is a warning, not instant burn
        }
    }

    fn punish_live(&mut self, fr: &str) {
        self.mistakes += 1;
        self.score -= 50;
        let selected = self.selected.clone();
        self.fx("spark", selected.as_deref(), 0.8);
        self.push_log(fr, "Power down first.", "bad");
        self.powered = false;
        self.injecting = false;
    }

    pub fn remove_shroud(&mut self) {
        if !self.shroud_on {
            return;
        }
        self.shroud_on = false;
        self.removed.insert("SHROUD".into());
        self.why =
            "Le carénage part en premier : on ne sonde pas à travers les ventilateurs.".into();
        self.push_log(
            "Carénage retiré. La carte est accessible.",
            "Shroud removed. The board is reachable.",
            "ok",
        );
    }

    pub fn fault_cleared(&self) -> bool {
        if !self.burned.is_empty() || self.shroud_on {
            return false;
        }
        match self.case.fault {
            Fault::DriverMosfetDualShort => {
                self.removed.contains("DRV") && self.replaced.contains("DRV")
            }
            Fault::BlownFuseDriver => {
                self.removed.contains("FUSE")
                    && self.replaced.contains("FUSE")
                    && self.removed.contains("AL00")
                    && self.replaced.contains("AL00")
            }
            Fault::DeadPexRegulator => {
                self.removed.contains("GS9216") && self.replaced.contains("GS9216")
            }
            Fault::Shorted075Cap => {
                self.removed.contains("C075")
                    && self.replaced.contains("C075B")
                    && self.replaced.contains("C075C")
            }
            Fault::BadB0Resistor => self.removed.contains("RB0") && self.replaced.contains("RB0"),
            Fault::ScrewOfDeath => ["DRV", "AL00", "Q10", "PWM"]
                .iter()
                .all(|id| self.removed.contains(*id) && self.replaced.contains(*id)),
            Fault::SagRippedPads => self.reballed,
            Fault::CrackedPcb => self.replaced.contains("CRACK"),
            Fault::EnergyDrink => ["QM1", "DRV", "C12A", "LM1"]
                .iter()
                .all(|id| self.replaced.contains(*id)),
            Fault::HalfBrokenResistor => {
                self.removed.contains("RDP") && self.replaced.contains("RDP")
            }
            Fault::TutorialOhm => self.drill_cleared(),
            Fault::CrackedFuseMemory => {
                self.replaced.contains("FUSE") && (self.replaced.contains("U2") || self.reballed)
            }
            Fault::DirtyBiosSwitch => self.replaced.contains("BIOS"),
            Fault::TornUgate => self.replaced.contains("UGATE") && self.replaced.contains("PAD"),
            Fault::MeltedConnectors => {
                self.replaced.contains("J12") && self.replaced.contains("J81")
            }
            Fault::DeadCore => false,
        }
    }

    fn drill_cleared(&self) -> bool {
        match self.case.id.as_str() {
            "niveau-0" | "niveau-06" => self.diagnosed && (self.inject_volts - 12.0).abs() < 0.2,
            "niveau-03" | "niveau-05" => self.diagnosed,
            "niveau-04" => self.diagnosed && self.mistakes == 0,
            "niveau-07" => self.diagnosed,
            _ => self.diagnosed && (self.inject_volts - 12.0).abs() < 0.2,
        }
    }

    pub fn declare_unrepairable(&mut self) {
        if self.case.fault != Fault::DeadCore {
            return;
        }
        if !self.diagnosed {
            self.push_log(
                "Mesure d'abord le cœur : un arrêt se justifie, il ne se devine pas.",
                "Measure the die first: stopping has to be justified, not guessed.",
                "warn",
            );
            return;
        }
        self.won = true;
        self.score += 80;
        self.push_log(
            "Cœur mort confirmé. On s'arrête : remplacer le GPU n'est pas une réparation d'établi.",
            "Dead core confirmed. Stop: replacing the GPU is not a bench repair.",
            "ok",
        );
    }

    pub fn use_hint(&mut self) -> Text {
        let idx = self.hints_used.min(self.case.tips.len().saturating_sub(1));
        self.hints_used += 1;
        self.score -= 40;
        self.case.tips.get(idx).cloned().unwrap_or_else(|| {
            Text::new(
                "Observe, mesure, puis seulement ensuite tu chauffes.",
                "Look, measure, and only then apply heat.",
            )
        })
    }

    pub fn stars(&self) -> u8 {
        if !self.won {
            return 0;
        }
        if self.score >= 900 && self.burned.is_empty() && self.hints_used == 0 {
            3
        } else if self.score >= 650 && self.burned.is_empty() {
            2
        } else {
            1
        }
    }

    pub fn temp_of(&self, id: &str) -> f32 {
        *self.temps.get(id).unwrap_or(&24.0)
    }

    /// Bench supply current for the animated ammeter.
    pub fn supply_amps(&self) -> f32 {
        if self.injecting {
            let short = matches!(
                self.case.fault,
                Fault::DriverMosfetDualShort
                    | Fault::BlownFuseDriver
                    | Fault::Shorted075Cap
                    | Fault::ScrewOfDeath
                    | Fault::EnergyDrink
            ) && !self.fault_cleared();
            let r = if self.case.fault == Fault::ScrewOfDeath && short {
                0.33
            } else if short {
                0.35
            } else {
                18.0
            };
            (self.inject_volts / r).min(self.inject_limit_a)
        } else if self.powered {
            if !self.fault_cleared()
                && matches!(
                    self.case.fault,
                    Fault::DriverMosfetDualShort | Fault::BlownFuseDriver | Fault::Shorted075Cap
                )
            {
                8.5
            } else if self.fault_cleared() {
                if matches!(self.case.id.as_str(), "niveau-0" | "niveau-06") {
                    3.0
                } else {
                    2.4
                }
            } else {
                0.9
            }
        } else {
            0.0
        }
    }
}

pub fn cases() -> Vec<RepairCase> {
    vec![
        RepairCase {
            id: "niveau-0".into(),
            gpu_id: "msi3080".into(),
            title: Text::new("Niveau 0 — Mesurer et calculer", "Level 0 — Measure and compute"),
            ticket: Text::new(
                "Exercice d'établi pour le Jour 1.",
                "Bench exercise for Day 1.",
            ),
            symptoms: Text::new(
                "Pas de panne. R0 doit se mesurer, puis on calcule le courant.",
                "No fault. R0 must be measured, then current is computed.",
            ),
            goal: Text::new(
                "Mesurer R0 hors tension, régler 12 V, vérifier I = U / R = 3 A.",
                "Measure R0 power-off, set 12 V, check I = V / R = 3 A.",
            ),
            fault: Fault::TutorialOhm,
            fault_part: "R0".into(),
            requires_lessons: vec![],
            requires_cases: vec![],
            tips: vec![Text::new(
                "Hors tension pour les ohms. I = U / R.",
                "Power off for ohms. I = V / R.",
            )],
            debrief: Text::new(
                "R0 = 4 Ω, U = 12 V, donc I = 3 A. C'est la loi d'Ohm du Jour 1.",
                "R0 = 4 Ω, V = 12 V, so I = 3 A. That is Day 1 Ohm's law.",
            ),
            practices: Text::new(
                "Toujours mesurer la résistance hors tension.",
                "Always measure resistance with power off.",
            ),
            source_id: "NIVEAU-0".into(),
            video_url: String::new(),
            video_title: String::new(),
            start_removed: vec![],
        },
        drill_case(
            "niveau-03",
            "msi3080",
            "Niveau 0.3 — Lire R0 au multimètre",
            "Level 0.3 — Read R0 on the meter",
            "Cadran Ω, hors tension, mesurer R0.",
            "Ω dial, power off, measure R0.",
            "day-03",
        ),
        drill_case(
            "niveau-04",
            "msi3080",
            "Niveau 0.4 — Mesurer sans risque",
            "Level 0.4 — Measure safely",
            "Mesurer R0 hors tension, puis lire 12 V sous tension.",
            "Measure R0 power-off, then read 12 V with power on.",
            "day-04",
        ),
        drill_case(
            "niveau-05",
            "msi3080",
            "Niveau 0.5 — Lire RN1",
            "Level 0.5 — Read RN1",
            "Mesurer RN1 et retrouver 360 Ω.",
            "Measure RN1 and find 360 Ω.",
            "day-05",
        ),
        drill_case(
            "niveau-06",
            "msi3080",
            "Niveau 0.6 — Puissance dans R0",
            "Level 0.6 — Power in R0",
            "Mesurer R0, régler 12 V, calculer P = 36 W.",
            "Measure R0, set 12 V, compute P = 36 W.",
            "day-06",
        ),
        drill_case(
            "niveau-07",
            "zotac5090",
            "Niveau 0.7 — Rail 12 V en court",
            "Level 0.7 — Shorted 12 V rail",
            "Mesurer J12 hors tension. 0,2 Ω veut dire court.",
            "Measure J12 power-off. 0.2 Ω means a short.",
            "day-07",
        ),
        RepairCase {
            id: "nwr-001".into(),
            gpu_id: "zotac5090".into(),
            title: Text::new(
                "NWR-001 · Zotac RTX 5090 a fumé",
                "NWR-001 · Zotac RTX 5090 emitted smoke",
            ),
            ticket: Text::new(
                "NorthWestRepair : la carte a émis de la fumée. Le connecteur a l'air correct.",
                "NorthWestRepair: the card emitted smoke. The connector looks OK.",
            ),
            symptoms: Text::new(
                "Court-circuit franc sur le 12 V et court-circuit sur la mémoire.",
                "Dead short on 12 V and a short on the memory rail.",
            ),
            goal: Text::new(
                "Trouver le driver MOSFET en court par injection, le remplacer, puis vérifier que les deux courts ont disparu.",
                "Find the shorted driver MOSFET by injection, replace it, then confirm both shorts are gone.",
            ),
            fault: Fault::DriverMosfetDualShort,
            fault_part: "DRV".into(),
            requires_lessons: vec!["day-01".into()],
            requires_cases: vec![],
            tips: vec![
                Text::new(
                    "Microscope d'abord : zone fondue, connecteur OK. Puis résistances hors tension sur le 12 V et la mémoire.",
                    "Microscope first: melted area, connector OK. Then power-off resistance on 12 V and memory.",
                ),
                Text::new(
                    "Injecte dans la bobine 12 V, courant limité, puis caméra thermique. Un seul driver MOSFET peut court-circuiter deux rails.",
                    "Inject into the 12 V coil, current limited, then thermal camera. One driver MOSFET can short two rails.",
                ),
                Text::new(
                    "Remplace ce driver MOSFET. Dans la vidéo, un MOSFET mémoire chauffait autrement et a été changé par précaution ; les condensateurs ont été reposés.",
                    "Replace that driver MOSFET. In the video, one memory MOSFET heated differently and was changed as a precaution; capacitors were put back.",
                ),
            ],
            debrief: Text::new(
                "Cause retenue par NorthWestRepair : un driver MOSFET en court-circuit, responsable à la fois du court 12 V et du court mémoire. Remplacement du driver : les deux courts disparaissent. Source : NorthWestRepair, « Why did this Zotac 5090 emit smoke ? », https://www.youtube.com/watch?v=FNO89k7qKVM",
                "NorthWestRepair's cause: one shorted driver MOSFET, responsible for both the 12 V short and the memory short. Replacing the driver cleared both shorts. Source: NorthWestRepair, \"Why did this Zotac 5090 emit smoke ?\", https://www.youtube.com/watch?v=FNO89k7qKVM",
            ),
            practices: Text::new(
                "Carte qui a fumé : ne pas la remettre sous tension sans vérifier les courts. Injection basse tension, courant limité. Difficulté 3/5 : estimation pour le jeu, pas une note de la vidéo.",
                "A card that smoked: do not power it again without checking the shorts. Low-voltage injection, current limited. Difficulty 3/5 is a game estimate, not a score from the video.",
            ),
            source_id: "NWR-001".into(),
            video_url: "https://www.youtube.com/watch?v=FNO89k7qKVM".into(),
            video_title: "Why did this Zotac 5090 emit smoke ?".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-048".into(),
            gpu_id: "evga3090".into(),
            title: Text::new(
                "NWR-048 · EVGA RTX 3090 voyant rouge",
                "NWR-048 · EVGA RTX 3090 red light",
            ),
            ticket: Text::new(
                "Voyant rouge. NorthWestRepair s'attendait à une réparation simple.",
                "Red light. NorthWestRepair expected an easy fix.",
            ),
            symptoms: Text::new(
                "Fusible grillé, court-circuit après le fusible. Mémoire, 1,8 V et PEX OK d'après la vidéo.",
                "Blown fuse, short after the fuse. Memory, 1.8 V and PEX OK according to the video.",
            ),
            goal: Text::new(
                "Mesurer le fusible, trouver le driver MOSFET à la caméra thermique, remplacer fusible et driver.",
                "Measure the fuse, find the driver MOSFET on the thermal camera, replace fuse and driver.",
            ),
            fault: Fault::BlownFuseDriver,
            fault_part: "AL00".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-001".into()],
            tips: vec![
                Text::new(
                    "Le fusible lit environ 440 kΩ, au lieu d'une montée normale vers environ 20 kΩ.",
                    "The fuse reads about 440 kΩ, instead of a normal climb toward about 20 kΩ.",
                ),
                Text::new(
                    "Injecte après le fusible et passe la caméra thermique : le driver MOSFET AL00 est mort.",
                    "Inject after the fuse and use the thermal camera: driver MOSFET AL00 is dead.",
                ),
                Text::new(
                    "Après fusible et driver, la vidéo note encore une résistance 12 V basse (environ 350-640 Ω) et un PMIC vers 30-39 °C. Presque toujours, quand un fusible grille, le PMIC est abîmé.",
                    "After fuse and driver, the video still notes low 12 V resistance (about 350-640 Ω) and a PMIC around 30-39 °C. Almost always, when a fuse blows, the PMIC is damaged.",
                ),
            ],
            debrief: Text::new(
                "Driver MOSFET mort et fusible grillé. Les deux ont été remplacés. Le PMIC a ensuite été changé par précaution : il ne chauffait plus et la résistance 12 V s'est normalisée. Source : NorthWestRepair, « Almost every EVGA graphics card has this problem Part 2 », https://www.youtube.com/watch?v=tklaBHjFcyw",
                "Dead driver MOSFET and blown fuse. Both were replaced. The PMIC was then changed as a precaution: it stopped heating and 12 V resistance normalized. Source: NorthWestRepair, \"Almost every EVGA graphics card has this problem Part 2\", https://www.youtube.com/watch?v=tklaBHjFcyw",
            ),
            practices: Text::new(
                "Pré-étamer les puces neuves. Méfiance envers les puces fausses ou d'occasion. Injecter après un fusible grillé.",
                "Pre-tin new chips. Be wary of fake or used chips. Inject after a blown fuse.",
            ),
            source_id: "NWR-048".into(),
            video_url: "https://www.youtube.com/watch?v=tklaBHjFcyw".into(),
            video_title: "Almost every EVGA graphics card has this problem Part 2".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-002".into(),
            gpu_id: "strix3090".into(),
            title: Text::new(
                "NWR-002 · Strix RTX 3090 non détectée",
                "NWR-002 · Strix RTX 3090 no detect",
            ),
            ticket: Text::new(
                "Carte non détectée. Elle a déjà été passée au four / reflow.",
                "Card not detected. It was already baked / reflowed.",
            ),
            symptoms: Text::new(
                "Courant correct. Changer de BIOS n'aide pas. PEX 6 Ω normal, mode diode 0,8 OK. Tension PEX absente.",
                "Current draw is adequate. BIOS swap does not help. PEX 6 Ω is normal, diode mode 0.8 OK. PEX voltage missing.",
            ),
            goal: Text::new(
                "Vérifier que 12 V, 1,8 V, mémoire et cœur sont présents, puis prouver que le GS9216 n'a pas de sortie.",
                "Check that 12 V, 1.8 V, memory and core are present, then prove the GS9216 has no output.",
            ),
            fault: Fault::DeadPexRegulator,
            fault_part: "GS9216".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-048".into()],
            tips: vec![
                Text::new(
                    "Ce n'est pas un court : PEX 6 Ω. Mesure les tensions sous alimentation limitée.",
                    "This is not a short: PEX is 6 Ω. Measure voltages under a limited supply.",
                ),
                Text::new(
                    "GS9216 : enable 3,3 V, VCC 5 V, VIN 12 V, sortie 0. La puce est morte sans être en court-circuit.",
                    "GS9216: enable 3.3 V, VCC 5 V, VIN 12 V, output 0. The chip is dead without being shorted.",
                ),
                Text::new(
                    "Remplace le GS9216. Après réparation, la vidéo lit 1 V après la bobine. Le reflow est décrit comme la pire réparation pour ces cartes sans plomb.",
                    "Replace the GS9216. After the repair, the video reads 1 V after the coil. Reflow is described as the worst fix for these lead-free boards.",
                ),
            ],
            debrief: Text::new(
                "Régulateur PEX GS9216 mort : pas en court-circuit, simplement sans sortie. Remplacé, la carte poste. Source : NorthWestRepair, « Asus Strix 3090 NO DETECT repair », https://www.youtube.com/watch?v=4N5iT1xBfnk",
                "Dead PEX regulator GS9216: not shorted, simply no output. Replaced, the card posts. Source: NorthWestRepair, \"Asus Strix 3090 NO DETECT repair\", https://www.youtube.com/watch?v=4N5iT1xBfnk",
            ),
            practices: Text::new(
                "Une puce peut être morte sans court-circuit : enable, VCC, VIN, puis la sortie. Ne pas commencer par un reflow.",
                "A chip can be dead without a short: enable, VCC, VIN, then the output. Do not start with a reflow.",
            ),
            source_id: "NWR-002".into(),
            video_url: "https://www.youtube.com/watch?v=4N5iT1xBfnk".into(),
            video_title: "Asus Strix 3090 NO DETECT repair".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-019".into(),
            gpu_id: "sapphire7900".into(),
            title: Text::new(
                "NWR-019 · Sapphire RX 7900 XTX tombée",
                "NWR-019 · Sapphire RX 7900 XTX dropped",
            ),
            ticket: Text::new(
                "Carte tombée, morte.",
                "Dropped card, dead.",
            ),
            symptoms: Text::new(
                "Pic d'environ 0,4-0,5 A. Caméra thermique : rien ne brille à l'avant. Fusibles OK. Rail 0,75 V en court-circuit.",
                "Spike of about 0.4-0.5 A. Thermal camera: nothing glowing on the front. Fuses OK. 0.75 V rail shorted.",
            ),
            goal: Text::new(
                "Retourner la carte, trouver le condensateur qui chauffe sous injection 1 V, le retirer, reposer les petits condensateurs arrachés.",
                "Flip the board, find the capacitor that heats under 1 V injection, remove it, refit the knocked-off tiny capacitors.",
            ),
            fault: Fault::Shorted075Cap,
            fault_part: "C075".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-002".into()],
            tips: vec![
                Text::new(
                    "Rien à l'avant. Mesure le rail 0,75 V hors tension, puis injecte 1 V / 2 A et regarde le dos.",
                    "Nothing on the front. Measure the 0.75 V rail power-off, then inject 1 V / 2 A and look at the back.",
                ),
                Text::new(
                    "Le condensateur en court chauffe au dos. Trois composants étaient arrachés au dos.",
                    "The shorted capacitor heats on the back. Three components had been knocked off on the back.",
                ),
                Text::new(
                    "Après retrait du condensateur en court, la vidéo note environ 1 A, puis 0,75 V à 40-50 Ω une fois les petits condensateurs reposés. Le cœur derrière absorbe la chaleur.",
                    "After removing the shorted capacitor, the video notes about 1 A, then 0.75 V at 40-50 Ω once the tiny capacitors are refitted. The die behind soaks up heat.",
                ),
            ],
            debrief: Text::new(
                "Chute : condensateur en court-circuit et composants arrachés au dos. Condensateur en court retiré, petits condensateurs remplacés depuis un donneur. Tensions 0,75, VPP, 1,8, SoC, mémoire et VDDC présentes. Source : NorthWestRepair, « AMD 7900xtx dropped and no longer works », https://www.youtube.com/watch?v=6UzehYqv7n0",
                "Drop: shorted capacitor and knocked-off parts on the back. Shorted capacitor removed, tiny capacitors replaced from a donor. 0.75, VPP, 1.8, SoC, memory and VDDC voltages present. Source: NorthWestRepair, \"AMD 7900xtx dropped and no longer works\", https://www.youtube.com/watch?v=6UzehYqv7n0",
            ),
            practices: Text::new(
                "Regarder aussi le dos. Flux adapté : dans la vidéo, un flux s'évaporait trop vite. Le cœur derrière rend la soudure plus dure.",
                "Look at the back as well. Use suitable flux: in the video, one flux evaporated too fast. The die behind makes soldering harder.",
            ),
            source_id: "NWR-019".into(),
            video_url: "https://www.youtube.com/watch?v=6UzehYqv7n0".into(),
            video_title: "AMD 7900xtx dropped and no longer works".into(),
            start_removed: vec!["C075B".into(), "C075C".into()],
        },
        RepairCase {
            id: "nwr-013".into(),
            gpu_id: "msi3080".into(),
            title: Text::new(
                "NWR-013 · MSI RTX 3080 erreur 43",
                "NWR-013 · MSI RTX 3080 error 43",
            ),
            ticket: Text::new(
                "Erreur 43, erreurs mémoire sur B0, la puce du milieu.",
                "Error 43, memory errors on B0, the middle-side chip.",
            ),
            symptoms: Text::new(
                "Pas un court franc. La panne se voit en comparant les résistances autour de B0.",
                "Not a hard short. The fault shows up by comparing resistors around B0.",
            ),
            goal: Text::new(
                "Comparer RB0 avec la résistance voisine, puis remplacer la résistance à 6 kΩ.",
                "Compare RB0 with the neighbour resistor, then replace the 6 kΩ resistor.",
            ),
            fault: Fault::BadB0Resistor,
            fault_part: "RB0".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-019".into()],
            tips: vec![
                Text::new(
                    "Les voisines font 360 Ω. La mauvaise fait 6K.",
                    "Neighbours read 360 Ω. The bad one reads 6K.",
                ),
                Text::new(
                    "Puce du milieu en erreur : vérifier les résistances avant de reballer. Puce de coin : souvent un reball.",
                    "Middle chip error: check resistors before reballing. Corner chip: often a reball.",
                ),
                Text::new(
                    "Remplace la résistance, fer à petite panne, soudure au plomb comme dans la vidéo.",
                    "Replace the resistor, small iron tip, leaded solder as in the video.",
                ),
            ],
            debrief: Text::new(
                "Résistance défectueuse associée à la puce mémoire B0. Remplacée, la carte poste. Source : NorthWestRepair, « Rare and easy to fix reason for your GPU not posting (Error code 43) », https://www.youtube.com/watch?v=p5-XHB6m-PY",
                "Failed resistor associated with memory chip B0. Replaced, the card posts. Source: NorthWestRepair, \"Rare and easy to fix reason for your GPU not posting (Error code 43)\", https://www.youtube.com/watch?v=p5-XHB6m-PY",
            ),
            practices: Text::new(
                "Comparer avec le composant voisin identique. Le silicone des pads peut s'infiltrer ; un reflow peut aggraver.",
                "Compare with the identical neighbour part. Pad silicone can seep in; a reflow can make it worse.",
            ),
            source_id: "NWR-013".into(),
            video_url: "https://www.youtube.com/watch?v=p5-XHB6m-PY".into(),
            video_title: "Rare and easy to fix reason for your GPU not posting (Error code 43)".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-042".into(),
            gpu_id: "strix3090".into(),
            title: Text::new(
                "NWR-042 · Strix 3090, vis de la mort",
                "NWR-042 · Strix 3090, screw of death",
            ),
            ticket: Text::new(
                "Vis trop longue enfoncée dans le PCB après un changement de pads.",
                "A too-long screw driven into the PCB after a pad change.",
            ),
            symptoms: Text::new(
                "Court-circuit 12 V. Environ 3 A en injection.",
                "12 V short. About 3 A under injection.",
            ),
            goal: Text::new(
                "Trouver les drivers MOSFET et le contrôleur détruits, les remplacer.",
                "Find the destroyed driver MOSFETs and controller, then replace them.",
            ),
            fault: Fault::ScrewOfDeath,
            fault_part: "DRV".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-013".into()],
            tips: vec![Text::new(
                "Soulever une résistance pour savoir si le court vient du contrôleur ou du MOSFET.",
                "Lift a resistor to tell whether the short is the controller or the MOSFET.",
            )],
            debrief: Text::new(
                "Vis trop longue : 3 driver MOSFET et le contrôleur de phases détruits. Cœur survécu. Source : NorthWestRepair, « Common problem with Asus STRIX 3090 (screw of death) », https://www.youtube.com/watch?v=lzKnpMOzWAY",
                "Too-long screw: 3 driver MOSFETs and the phase controller destroyed. The die survived. Source: NorthWestRepair, \"Common problem with Asus STRIX 3090 (screw of death)\", https://www.youtube.com/watch?v=lzKnpMOzWAY",
            ),
            practices: Text::new(
                "Pas de fusibles 12 V sur ces Asus. Une vis trop longue perce les couches.",
                "These Asus boards have no 12 V fuses. A too-long screw punches the layers.",
            ),
            source_id: "NWR-042".into(),
            video_url: "https://www.youtube.com/watch?v=lzKnpMOzWAY".into(),
            video_title: "Common problem with Asus STRIX 3090 (screw of death)".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-071".into(),
            gpu_id: "msi4080".into(),
            title: Text::new(
                "NWR-071 · MSI 4080 affaissée",
                "NWR-071 · sagging MSI 4080",
            ),
            ticket: Text::new(
                "Plante, pas d'affichage, détectée, test mémoire OK, tourne en x8.",
                "Crashes, no display, detected, memory test passes, runs at x8.",
            ),
            symptoms: Text::new(
                "Sur riser elle fonctionne. Dans le slot, ventilateurs à fond. Environ 1,6 A.",
                "Works on a riser. In the slot, fans at full speed. About 1.6 A.",
            ),
            goal: Text::new(
                "Voir les pads arrachés sous le cœur, réparer et rebiller.",
                "See the ripped pads under the die, repair them and reball.",
            ),
            fault: Fault::SagRippedPads,
            fault_part: "GPU".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-042".into()],
            tips: vec![Text::new(
                "Le testeur de lignes ne montre que la continuité, pas la qualité du signal.",
                "A data-line tester only shows continuity, not signal quality.",
            )],
            debrief: Text::new(
                "Affaissement : environ 9-10 pads arrachés sous le cœur. Pads réparés, cœur rebillé, la carte poste. Source : NorthWestRepair, « MSI 4080 regular gamer what can go wrong ? », https://www.youtube.com/watch?v=YRG0CkS4p0k",
                "Sag: about 9-10 pads ripped under the die. Pads repaired, die reballed, the card posts. Source: NorthWestRepair, \"MSI 4080 regular gamer what can go wrong ?\", https://www.youtube.com/watch?v=YRG0CkS4p0k",
            ),
            practices: Text::new(
                "Soutenir la carte. Un slot qui plie peut arracher les pads du cœur.",
                "Support the card. A slot that bends can rip the die pads.",
            ),
            source_id: "NWR-071".into(),
            video_url: "https://www.youtube.com/watch?v=YRG0CkS4p0k".into(),
            video_title: "MSI 4080 regular gamer what can go wrong ?".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-025".into(),
            gpu_id: "rtx5070ti".into(),
            title: Text::new(
                "NWR-025 · RTX 5070 Ti PCB fissuré",
                "NWR-025 · cracked RTX 5070 Ti PCB",
            ),
            ticket: Text::new(
                "PCB fissuré, la carte ne s'allume pas.",
                "Cracked PCB, the card does not power on.",
            ),
            symptoms: Text::new(
                "Seul le 5 V est présent. 1,8 V, 1,2 V et PEX absents. Fissure des deux côtés.",
                "Only 5 V is present. 1.8 V, 1.2 V and PEX are missing. Crack on both sides.",
            ),
            goal: Text::new(
                "Voir la fissure, puis poser les fils de pontage.",
                "See the crack, then place the jumper wires.",
            ),
            fault: Fault::CrackedPcb,
            fault_part: "CRACK".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-071".into()],
            tips: vec![Text::new(
                "Photographier chaque couche pour savoir quelles pistes reconnecter.",
                "Photograph each layer to know which traces to reconnect.",
            )],
            debrief: Text::new(
                "Pistes internes coupées par la fissure. Fils 35 AWG et 40 AWG, masque UV. Image, test à froid OK. Source : NorthWestRepair, « How to repair cracked graphics card », https://www.youtube.com/watch?v=eefe7j0TWqk",
                "Inner traces cut by the crack. 35 AWG and 40 AWG jumpers, UV mask. Picture, cold test OK. Source: NorthWestRepair, \"How to repair cracked graphics card\", https://www.youtube.com/watch?v=eefe7j0TWqk",
            ),
            practices: Text::new(
                "Poussière de cuivre conductrice. Alcool comme fluide de coupe.",
                "Copper dust is conductive. Alcohol as the cutting fluid.",
            ),
            source_id: "NWR-025".into(),
            video_url: "https://www.youtube.com/watch?v=eefe7j0TWqk".into(),
            video_title: "How to repair cracked graphics card".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-033".into(),
            gpu_id: "msi4090".into(),
            title: Text::new(
                "NWR-033 · RTX 4090 et boisson énergisante",
                "NWR-033 · RTX 4090 and energy drink",
            ),
            ticket: Text::new(
                "Liquide renversé, carte morte.",
                "Spilled drink, dead card.",
            ),
            symptoms: Text::new(
                "Courts sur 12 V et 5 V. Doigts PCIe corrodés. Plus tard, 12 V encore à 6 ohms.",
                "Shorts on 12 V and 5 V. Corroded PCIe fingers. Later, 12 V still at 6 ohms.",
            ),
            goal: Text::new(
                "Traiter la chaîne : MOSFET mémoire, autre MOSFET, condensateur, doigts, bobine. Revérifier après chaque pièce.",
                "Work the chain: memory MOSFET, other MOSFET, capacitor, fingers, coil. Recheck after each part.",
            ),
            fault: Fault::EnergyDrink,
            fault_part: "QM1".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-025".into()],
            tips: vec![Text::new(
                "Après chaque réparation, revérifier les courts-circuits : il peut y en avoir plusieurs.",
                "After each repair, recheck the shorts: there can be more than one.",
            )],
            debrief: Text::new(
                "Liquide : MOSFET, condensateur, via, bobine, doigts PCIe. Chaîne réparée. Source : NorthWestRepair, « Nvidia RTX 4090 killed by energy drink », https://www.youtube.com/watch?v=QoWOYNPwqwE",
                "Liquid: MOSFET, capacitor, via, coil, PCIe fingers. Chain repaired. Source: NorthWestRepair, \"Nvidia RTX 4090 killed by energy drink\", https://www.youtube.com/watch?v=QoWOYNPwqwE",
            ),
            practices: Text::new(
                "La corrosion cache des dégâts dans les couches internes.",
                "Corrosion hides damage in the inner layers.",
            ),
            source_id: "NWR-033".into(),
            video_url: "https://www.youtube.com/watch?v=QoWOYNPwqwE".into(),
            video_title: "Nvidia RTX 4090 killed by energy drink".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-044".into(),
            gpu_id: "msi5090".into(),
            title: Text::new(
                "NWR-044 · MSI 5090 SUPRIM, résistance cassée",
                "NWR-044 · MSI 5090 SUPRIM, broken resistor",
            ),
            ticket: Text::new(
                "Ventilateurs tournent, seulement environ 1 A.",
                "Fans spin, only about 1 A.",
            ),
            symptoms: Text::new(
                "Mémoire 4 ohms. 5 V, 1,8 V, 1,2 V présents. PEX, mémoire, MSVDD, NVVDD absents.",
                "Memory 4 ohms. 5 V, 1.8 V, 1.2 V present. PEX, memory, MSVDD, NVVDD missing.",
            ),
            goal: Text::new(
                "Au dos, près du DisplayPort, mesurer la résistance à moitié cassée et la remplacer.",
                "On the back, near the DisplayPort, measure the half-broken resistor and replace it.",
            ),
            fault: Fault::HalfBrokenResistor,
            fault_part: "RDP".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec!["nwr-033".into()],
            tips: vec![Text::new(
                "5090 sans cœur, mémoire et PEX, autres rails présents : vérifier cette résistance. Pas de fusibles sur les MSI série 50.",
                "5090 with no core, memory and PEX, other rails present: check this resistor. No fuses on MSI 50-series boards.",
            )],
            debrief: Text::new(
                "Résistance à moitié cassée au dos près du DisplayPort, encore 1 kΩ. Remplacée, cœur, MSVDD, mémoire et PEX reviennent. Source : NorthWestRepair, « MSI 5090 SUPRIM repair. does MSI make good 5090 ? », https://www.youtube.com/watch?v=uAxUqMkU9fk",
                "Half-broken resistor on the back near the DisplayPort, still 1 kohm. Replaced, core, MSVDD, memory and PEX return. Source: NorthWestRepair, \"MSI 5090 SUPRIM repair. does MSI make good 5090 ?\", https://www.youtube.com/watch?v=uAxUqMkU9fk",
            ),
            practices: Text::new(
                "Retourner la carte. Une résistance peut encore lire une valeur tout en étant coupée.",
                "Flip the board. A resistor can still read a value while broken.",
            ),
            source_id: "NWR-044".into(),
            video_url: "https://www.youtube.com/watch?v=uAxUqMkU9fk".into(),
            video_title: "MSI 5090 SUPRIM repair. does MSI make good 5090 ?".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-035".into(),
            gpu_id: "gigabyte5090".into(),
            title: Text::new(
                "NWR-035 · Gigabyte 5090, aucun signe de vie",
                "NWR-035 · Gigabyte 5090, no sign of life",
            ),
            ticket: Text::new(
                "NorthWestRepair : aucun signe de vie après un autre atelier.",
                "NorthWestRepair: no sign of life after another shop.",
            ),
            symptoms: Text::new(
                "Aucun courant. Le 12 V entre et ne sort pas. Le fusible a l'air intact.",
                "No current. 12 V comes in and does not leave. The fuse looks intact.",
            ),
            goal: Text::new(
                "Mesurer le fusible fissuré, le remplacer, puis traiter la mémoire A1.",
                "Measure the cracked fuse, replace it, then deal with memory A1.",
            ),
            fault: Fault::CrackedFuseMemory,
            fault_part: "FUSE".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec![],
            tips: vec![Text::new(
                "Un fusible peut être fissuré à l'intérieur. 440 kΩ, ce n'est pas une bonne continuité.",
                "A fuse can be cracked inside. 440 kohm is not good continuity.",
            )],
            debrief: Text::new(
                "Fusible fissuré par flexion, puis puce mémoire A1 rebillée. Source : NorthWestRepair, « Gigabyte 5090 NO SIGN OF LIFE repair », https://www.youtube.com/watch?v=cHOFRilFcSM",
                "Fuse cracked by flex, then memory chip A1 reballed. Source: NorthWestRepair, \"Gigabyte 5090 NO SIGN OF LIFE repair\", https://www.youtube.com/watch?v=cHOFRilFcSM",
            ),
            practices: Text::new(
                "Ne juge pas un fusible à l'œil.",
                "Do not judge a fuse by eye.",
            ),
            source_id: "NWR-035".into(),
            video_url: "https://www.youtube.com/watch?v=cHOFRilFcSM".into(),
            video_title: "Gigabyte 5090 NO SIGN OF LIFE repair".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-015".into(),
            gpu_id: "gigabyte5090putty".into(),
            title: Text::new(
                "NWR-015 · 5090, mastic et switch BIOS",
                "NWR-015 · 5090, putty and BIOS switch",
            ),
            ticket: Text::new(
                "NorthWestRepair : écran noir, deux ateliers ont échoué.",
                "NorthWestRepair: black screen, two shops failed.",
            ),
            symptoms: Text::new(
                "Environ 3,2 A. Excès de mastic thermique, puis switch BIOS encrassé.",
                "About 3.2 A. Excess thermal putty, then a dirty BIOS switch.",
            ),
            goal: Text::new(
                "Voir le mastic, puis nettoyer et actionner le switch BIOS.",
                "See the putty, then clean and work the BIOS switch.",
            ),
            fault: Fault::DirtyBiosSwitch,
            fault_part: "BIOS".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec![],
            tips: vec![Text::new(
                "Après le nettoyage du mastic, un switch BIOS sale peut encore empêcher le post.",
                "After the putty is cleaned, a dirty BIOS switch can still stop POST.",
            )],
            debrief: Text::new(
                "Mastic en excès, puis switch BIOS encrassé. Nettoyage, la carte poste. Source : NorthWestRepair, « Two repair shops failed to fix this 5090 », https://www.youtube.com/watch?v=vkSna4cbLwg",
                "Excess putty, then a dirty BIOS switch. After cleaning, the card posts. Source: NorthWestRepair, \"Two repair shops failed to fix this 5090\", https://www.youtube.com/watch?v=vkSna4cbLwg",
            ),
            practices: Text::new(
                "Le mastic conducteur ou en excès se nettoie avant de condamner la carte.",
                "Excess or conductive putty is cleaned before the board is condemned.",
            ),
            source_id: "NWR-015".into(),
            video_url: "https://www.youtube.com/watch?v=vkSna4cbLwg".into(),
            video_title: "Two repair shops failed to fix this 5090".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-038".into(),
            gpu_id: "amd7900".into(),
            title: Text::new(
                "NWR-038 · 7900 XTX non détectée",
                "NWR-038 · 7900 XTX not detected",
            ),
            ticket: Text::new(
                "NorthWestRepair : la carte n'est pas détectée.",
                "NorthWestRepair: the card is not detected.",
            ),
            symptoms: Text::new(
                "Le dissipateur NVMe de la carte mère a arraché un U-gate au dos.",
                "The motherboard NVMe heatsink tore a back-side U-gate off.",
            ),
            goal: Text::new(
                "Retourner la carte, remplacer le U-gate et ponter le pad arraché.",
                "Flip the board, replace the U-gate, and bridge the torn pad.",
            ),
            fault: Fault::TornUgate,
            fault_part: "UGATE".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec![],
            tips: vec![Text::new(
                "Une insertion peut arracher un composant au dos. Retourne la carte.",
                "Insertion can tear a back-side part off. Flip the board.",
            )],
            debrief: Text::new(
                "U-gate remplacé, pad ponté. Source : NorthWestRepair, « How your motherboard can damage 7900xtx graphics card », https://www.youtube.com/watch?v=a_0s5TYqsgk",
                "U-gate replaced, pad bridged. Source: NorthWestRepair, \"How your motherboard can damage 7900xtx graphics card\", https://www.youtube.com/watch?v=a_0s5TYqsgk",
            ),
            practices: Text::new(
                "Regarder le dos avant de conclure à une carte morte.",
                "Look at the back before calling the board dead.",
            ),
            source_id: "NWR-038".into(),
            video_url: "https://www.youtube.com/watch?v=a_0s5TYqsgk".into(),
            video_title: "How your motherboard can damage 7900xtx graphics card".into(),
            start_removed: vec!["UGATE".into()],
        },
        RepairCase {
            id: "nwr-050".into(),
            gpu_id: "zotac3080ti".into(),
            title: Text::new(
                "NWR-050 · Zotac 3080 Ti, connecteurs fondus",
                "NWR-050 · Zotac 3080 Ti, melted connectors",
            ),
            ticket: Text::new(
                "NorthWestRepair : quelque chose a brûlé.",
                "NorthWestRepair: something burned.",
            ),
            symptoms: Text::new(
                "Pas de court. Les deux connecteurs 8 broches sont fondus.",
                "No short. Both 8-pin connectors are melted.",
            ),
            goal: Text::new(
                "Constater l'absence de court, puis remplacer les deux connecteurs.",
                "Confirm there is no short, then replace both connectors.",
            ),
            fault: Fault::MeltedConnectors,
            fault_part: "J12".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec![],
            tips: vec![Text::new(
                "Pas de court ne veut pas dire que la carte est saine. Regarde les connecteurs.",
                "No short does not mean the board is healthy. Look at the connectors.",
            )],
            debrief: Text::new(
                "Les deux connecteurs fondus ont été remplacés, orientation respectée. Source : NorthWestRepair, « Zotac 3080Ti », https://www.youtube.com/watch?v=t0Nq_AwsiDc",
                "Both melted connectors were replaced, orientation respected. Source: NorthWestRepair, \"Zotac 3080Ti\", https://www.youtube.com/watch?v=t0Nq_AwsiDc",
            ),
            practices: Text::new(
                "Un connecteur mal enfoncé peut fondre sans court-circuiter le rail.",
                "A half-seated connector can melt without shorting the rail.",
            ),
            source_id: "NWR-050".into(),
            video_url: "https://www.youtube.com/watch?v=t0Nq_AwsiDc".into(),
            video_title: "Zotac 3080Ti".into(),
            start_removed: vec![],
        },
        RepairCase {
            id: "nwr-040".into(),
            gpu_id: "xfx7900".into(),
            title: Text::new(
                "NWR-040 · XFX 7900 XTX, cœur mort",
                "NWR-040 · XFX 7900 XTX, dead core",
            ),
            ticket: Text::new(
                "NorthWestRepair : seulement 0,8 A.",
                "NorthWestRepair: only 0.8 A.",
            ),
            symptoms: Text::new(
                "Courts sur les rails du cœur. L'injection allume le coin du GPU.",
                "Core rails shorted. Injection lights a corner of the GPU.",
            ),
            goal: Text::new(
                "Mesurer le cœur, confirmer qu'il est mort, puis s'arrêter.",
                "Measure the die, confirm it is dead, then stop.",
            ),
            fault: Fault::DeadCore,
            fault_part: "GPU".into(),
            requires_lessons: vec!["day-02".into()],
            requires_cases: vec![],
            tips: vec![Text::new(
                "Si le cœur lui-même est en court, remplacer les pièces autour ne répare pas la carte.",
                "If the die itself is shorted, replacing nearby parts does not repair the board.",
            )],
            debrief: Text::new(
                "Cœur mort, irréparable à l'établi. On s'arrête. Source : NorthWestRepair, « Another AMD 7900xtx died », https://www.youtube.com/watch?v=1alAiTouG_Y",
                "Dead core, not repairable on the bench. Stop. Source: NorthWestRepair, \"Another AMD 7900xtx died\", https://www.youtube.com/watch?v=1alAiTouG_Y",
            ),
            practices: Text::new(
                "Savoir s'arrêter fait partie du diagnostic.",
                "Knowing when to stop is part of the diagnosis.",
            ),
            source_id: "NWR-040".into(),
            video_url: "https://www.youtube.com/watch?v=1alAiTouG_Y".into(),
            video_title: "Another AMD 7900xtx died. Why you should stick to Nvidia ?".into(),
            start_removed: vec![],
        },
    ]
}

fn why_for(fault: Fault) -> &'static str {
    match fault {
        Fault::DriverMosfetDualShort | Fault::ScrewOfDeath | Fault::EnergyDrink => {
            "Injecter 1 V d'abord : le courant limité chauffe le court sans nourrir toute la carte."
        }
        Fault::BlownFuseDriver => {
            "Un fusible se juge à l'ohmmètre. 440 kΩ veut dire ouvert, pas une bonne continuité."
        }
        Fault::DeadPexRegulator | Fault::HalfBrokenResistor | Fault::CrackedPcb => {
            "Mesurer hors tension, puis sous tension. Un rail absent oriente la pièce, il ne la condamne pas seul."
        }
        Fault::Shorted075Cap => {
            "Rien de chaud à l'avant : retourner la carte avant de conclure."
        }
        Fault::BadB0Resistor => {
            "Comparer avec la résistance voisine. 6 kΩ contre 360 Ω, ce n'est pas une tolérance."
        }
        Fault::SagRippedPads => {
            "Le testeur de lignes voit la continuité, pas la qualité du contact sous le cœur."
        }
        Fault::TutorialOhm => "Niveau 0 : mesurer R0, puis I = U / R avec l'alimentation.",
        Fault::CrackedFuseMemory => {
            "Un fusible peut être fissuré sans paraître grillé. Mesure-le, puis la mémoire."
        }
        Fault::DirtyBiosSwitch => {
            "Après le mastic, un switch BIOS sale peut empêcher le post."
        }
        Fault::TornUgate => "Une carte non détectée se retourne : le dos compte autant que l'avant.",
        Fault::MeltedConnectors => {
            "Pas de court ne veut pas dire pas de panne. Regarde les connecteurs."
        }
        Fault::DeadCore => {
            "Quand le cœur est en court et que l'injection l'allume, on s'arrête."
        }
    }
}

fn drill_case(
    id: &str,
    gpu_id: &str,
    title_fr: &str,
    title_en: &str,
    goal_fr: &str,
    goal_en: &str,
    lesson: &str,
) -> RepairCase {
    RepairCase {
        id: id.into(),
        gpu_id: gpu_id.into(),
        title: Text::new(title_fr, title_en),
        ticket: Text::new("Exercice d'établi du Mois 1.", "Month 1 bench exercise."),
        symptoms: Text::new(goal_fr, goal_en),
        goal: Text::new(goal_fr, goal_en),
        fault: Fault::TutorialOhm,
        fault_part: if id == "niveau-07" {
            "J12".into()
        } else if id == "niveau-05" {
            "RN1".into()
        } else {
            "R0".into()
        },
        requires_lessons: vec![lesson.into()],
        requires_cases: vec![],
        tips: vec![Text::new(goal_fr, goal_en)],
        debrief: Text::new(goal_fr, goal_en),
        practices: Text::new(
            "Hors tension pour les ohms. Sous tension seulement pour les volts.",
            "Power off for ohms. Power on only for volts.",
        ),
        source_id: id.to_uppercase(),
        video_url: String::new(),
        video_title: String::new(),
        start_removed: vec![],
    }
}

pub fn case_by_id(id: &str) -> Option<RepairCase> {
    cases().into_iter().find(|c| c.id == id)
}
