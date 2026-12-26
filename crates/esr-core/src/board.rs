use serde::{Deserialize, Serialize};

use crate::i18n::Text;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Side {
    Front,
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PartKind {
    GpuDie,
    Vram,
    Mosfet,
    Capacitor,
    Inductor,
    Pwm,
    Bios,
    PcieSlot,
    PowerConnector,
    Shunt,
    Crystal,
    Fuse,
    Regulator,
    Resistor,
}

impl PartKind {
    pub fn burn_c(self) -> f32 {
        match self {
            PartKind::GpuDie => 275.0,
            PartKind::Vram => 295.0,
            PartKind::Mosfet => 500.0,
            PartKind::Capacitor => 400.0,
            PartKind::Inductor => 450.0,
            PartKind::Pwm => 410.0,
            PartKind::Bios => 340.0,
            PartKind::PcieSlot => 235.0,
            PartKind::PowerConnector => 225.0,
            PartKind::Shunt => 430.0,
            PartKind::Crystal => 280.0,
            PartKind::Fuse => 420.0,
            PartKind::Regulator => 400.0,
            PartKind::Resistor => 430.0,
        }
    }

    pub fn plastic(self) -> bool {
        matches!(self, PartKind::PcieSlot | PartKind::PowerConnector)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Part {
    pub id: String,
    pub kind: PartKind,
    pub label: String,
    pub name: Text,
    pub side: Side,
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub rail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct GpuBoard {
    pub id: String,
    pub vendor: String,
    pub model: String,
    pub year: u16,
    pub tdp_w: u16,
    pub parts: Vec<Part>,
}

impl GpuBoard {
    pub fn part(&self, id: &str) -> Option<&Part> {
        self.parts.iter().find(|p| p.id == id)
    }

    pub fn neighbors(&self, id: &str, radius: f32) -> Vec<&Part> {
        let Some(origin) = self.part(id) else {
            return Vec::new();
        };
        let ox = origin.x + origin.w / 2.0;
        let oy = origin.y + origin.h / 2.0;
        self.parts
            .iter()
            .filter(|p| p.id != id && p.side == origin.side)
            .filter(|p| {
                let px = p.x + p.w / 2.0;
                let py = p.y + p.h / 2.0;
                let dx = px - ox;
                let dy = py - oy;
                (dx * dx + dy * dy).sqrt() <= radius
            })
            .collect()
    }
}

#[allow(clippy::too_many_arguments)]
fn part(
    id: &str,
    kind: PartKind,
    label: &str,
    fr: &str,
    en: &str,
    side: Side,
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    rail: &str,
) -> Part {
    Part {
        id: id.into(),
        kind,
        label: label.into(),
        name: Text::new(fr, en),
        side,
        x,
        y,
        w,
        h,
        rail: rail.into(),
    }
}

struct BoardSpec {
    vram: usize,
    phases: usize,
    die_x: f32,
    die_y: f32,
    die: f32,
    length: f32,
    hpwr: bool,
    pins8: u8,
}

fn spec_for(id: &str) -> BoardSpec {
    match id {
        "zotac5090" | "msi5090" => BoardSpec {
            vram: 12,
            phases: 8,
            die_x: 400.0,
            die_y: 200.0,
            die: 168.0,
            length: 980.0,
            hpwr: true,
            pins8: 0,
        },
        "gigabyte5090" => BoardSpec {
            vram: 12,
            phases: 7,
            die_x: 420.0,
            die_y: 190.0,
            die: 160.0,
            length: 1000.0,
            hpwr: true,
            pins8: 0,
        },
        "gigabyte5090putty" => BoardSpec {
            vram: 12,
            phases: 6,
            die_x: 350.0,
            die_y: 240.0,
            die: 150.0,
            length: 920.0,
            hpwr: true,
            pins8: 0,
        },
        "zotac3080ti" => BoardSpec {
            vram: 12,
            phases: 5,
            die_x: 360.0,
            die_y: 230.0,
            die: 132.0,
            length: 800.0,
            hpwr: false,
            pins8: 2,
        },
        "amd7900" => BoardSpec {
            vram: 12,
            phases: 6,
            die_x: 340.0,
            die_y: 220.0,
            die: 128.0,
            length: 840.0,
            hpwr: false,
            pins8: 2,
        },
        "xfx7900" => BoardSpec {
            vram: 12,
            phases: 7,
            die_x: 390.0,
            die_y: 200.0,
            die: 154.0,
            length: 900.0,
            hpwr: false,
            pins8: 3,
        },
        "sapphire7900" | "rx7900xtx" => BoardSpec {
            vram: 12,
            phases: 6,
            die_x: 360.0,
            die_y: 230.0,
            die: 140.0,
            length: 860.0,
            hpwr: false,
            pins8: 2,
        },
        "strix3090" => BoardSpec {
            vram: 12,
            phases: 7,
            die_x: 410.0,
            die_y: 215.0,
            die: 150.0,
            length: 940.0,
            hpwr: false,
            pins8: 3,
        },
        "evga3090" => BoardSpec {
            vram: 12,
            phases: 6,
            die_x: 380.0,
            die_y: 220.0,
            die: 148.0,
            length: 900.0,
            hpwr: false,
            pins8: 3,
        },
        "msi3080" => BoardSpec {
            vram: 10,
            phases: 5,
            die_x: 370.0,
            die_y: 225.0,
            die: 136.0,
            length: 820.0,
            hpwr: false,
            pins8: 2,
        },
        "msi4080" => BoardSpec {
            vram: 8,
            phases: 6,
            die_x: 390.0,
            die_y: 210.0,
            die: 146.0,
            length: 880.0,
            hpwr: true,
            pins8: 0,
        },
        "rtx5070ti" => BoardSpec {
            vram: 8,
            phases: 5,
            die_x: 385.0,
            die_y: 218.0,
            die: 142.0,
            length: 840.0,
            hpwr: true,
            pins8: 0,
        },
        "msi4090" => BoardSpec {
            vram: 12,
            phases: 8,
            die_x: 405.0,
            die_y: 205.0,
            die: 160.0,
            length: 960.0,
            hpwr: true,
            pins8: 0,
        },
        _ => BoardSpec {
            vram: 8,
            phases: 4,
            die_x: 390.0,
            die_y: 210.0,
            die: 150.0,
            length: 900.0,
            hpwr: false,
            pins8: 1,
        },
    }
}

fn layout_for(id: &str) -> Vec<Part> {
    let spec = spec_for(id);
    let mut parts = layout(spec.vram, true);
    if let Some(gpu) = parts.iter_mut().find(|part| part.id == "GPU") {
        gpu.x = spec.die_x;
        gpu.y = spec.die_y;
        gpu.w = spec.die;
        gpu.h = spec.die;
    }
    if let Some(pcie) = parts.iter_mut().find(|part| part.id == "PCIE") {
        pcie.w = (spec.length * 0.28).clamp(220.0, 300.0);
    }
    if let Some(jack) = parts.iter_mut().find(|part| part.id == "J12") {
        if spec.hpwr {
            jack.label = "12VHPWR".into();
            jack.w = 150.0;
            jack.h = 42.0;
        } else {
            jack.label = "8-pin".into();
            jack.w = 70.0;
        }
    }
    for extra in 1..spec.pins8 {
        parts.push(part(
            &format!("J8{extra}"),
            PartKind::PowerConnector,
            "8-pin",
            "Connecteur PCIe 8 broches",
            "PCIe 8-pin connector",
            Side::Front,
            860.0 - extra as f32 * 78.0,
            36.0,
            68.0,
            42.0,
            "12v",
        ));
    }
    // Drop unused VRM phases so the phase count reads on the board.
    let keep_phase = spec.phases;
    parts.retain(|part| {
        if let Some(index) = part
            .id
            .strip_prefix('Q')
            .and_then(|n| n.parse::<usize>().ok())
        {
            let phase = if index >= 20 {
                index - 20
            } else {
                index.saturating_sub(10)
            };
            phase < keep_phase
        } else if let Some(index) = part
            .id
            .strip_prefix('L')
            .and_then(|n| n.parse::<usize>().ok())
        {
            index <= keep_phase
        } else {
            true
        }
    });
    for i in 0..12 {
        let x = 300.0 + (i % 6) as f32 * 28.0;
        let y = 250.0 + (i / 6) as f32 * 22.0;
        parts.push(part(
            &format!("ML{}", i + 1),
            PartKind::Capacitor,
            &format!("ML{}", i + 1),
            "MLCC arrière",
            "Back MLCC",
            Side::Back,
            x,
            y,
            12.0,
            8.0,
            "core",
        ));
    }
    if id == "amd7900" {
        parts.push(part(
            "UGATE",
            PartKind::Mosfet,
            "UGATE",
            "U-gate arraché au dos",
            "Torn back-side U-gate",
            Side::Back,
            180.0,
            420.0,
            28.0,
            22.0,
            "pex",
        ));
        parts.push(part(
            "PAD",
            PartKind::Resistor,
            "PAD",
            "Pad arraché",
            "Torn pad",
            Side::Back,
            220.0,
            430.0,
            16.0,
            12.0,
            "pex",
        ));
    }
    parts
}

/// Shared dual-slot layout. Positions are in a 1000×620 board space.
fn layout(vram_count: usize, back_caps: bool) -> Vec<Part> {
    let mut parts = vec![
        part(
            "PCIE",
            PartKind::PcieSlot,
            "PCIe",
            "Doigt PCIe",
            "PCIe fingers",
            Side::Front,
            80.0,
            560.0,
            520.0,
            42.0,
            "pcie",
        ),
        part(
            "GPU",
            PartKind::GpuDie,
            "GPU",
            "Puce GPU (BGA)",
            "GPU die (BGA)",
            Side::Front,
            390.0,
            210.0,
            150.0,
            150.0,
            "core",
        ),
        part(
            "PWM",
            PartKind::Pwm,
            "PWM",
            "Contrôleur PWM",
            "PWM controller",
            Side::Front,
            168.0,
            118.0,
            54.0,
            54.0,
            "core",
        ),
        part(
            "BIOS",
            PartKind::Bios,
            "BIOS",
            "Puce BIOS SPI",
            "SPI BIOS chip",
            Side::Front,
            820.0,
            430.0,
            48.0,
            36.0,
            "3v3",
        ),
        part(
            "XTAL",
            PartKind::Crystal,
            "Y1",
            "Quartz 27 MHz",
            "27 MHz crystal",
            Side::Front,
            560.0,
            250.0,
            28.0,
            16.0,
            "core",
        ),
        part(
            "J12",
            PartKind::PowerConnector,
            "8-pin",
            "Connecteur PCIe 8 broches",
            "PCIe 8-pin connector",
            Side::Front,
            860.0,
            36.0,
            110.0,
            48.0,
            "12v",
        ),
        part(
            "RSH",
            PartKind::Shunt,
            "R005",
            "Shunt 12 V",
            "12 V shunt",
            Side::Front,
            800.0,
            96.0,
            36.0,
            16.0,
            "12v",
        ),
        part(
            "C12A",
            PartKind::Capacitor,
            "C12A",
            "Condo entrée 12 V",
            "12 V input capacitor",
            Side::Front,
            760.0,
            48.0,
            28.0,
            28.0,
            "12v",
        ),
        part(
            "C12B",
            PartKind::Capacitor,
            "C12B",
            "Condo entrée 12 V",
            "12 V input capacitor",
            Side::Front,
            800.0,
            48.0,
            28.0,
            28.0,
            "12v",
        ),
    ];

    // Core VRM: high-side / low-side MOSFETs + inductors
    for i in 0..4 {
        let x = 150.0 + i as f32 * 52.0;
        parts.push(part(
            &format!("Q{}", 10 + i),
            PartKind::Mosfet,
            &format!("Q{}", 10 + i),
            "MOSFET high-side",
            "High-side MOSFET",
            Side::Front,
            x,
            188.0,
            36.0,
            28.0,
            "core",
        ));
        parts.push(part(
            &format!("Q{}", 20 + i),
            PartKind::Mosfet,
            &format!("Q{}", 20 + i),
            "MOSFET low-side",
            "Low-side MOSFET",
            Side::Front,
            x,
            228.0,
            36.0,
            28.0,
            "core",
        ));
        parts.push(part(
            &format!("L{}", 1 + i),
            PartKind::Inductor,
            &format!("L{}", 1 + i),
            "Bobine VRM cœur",
            "Core VRM inductor",
            Side::Front,
            x,
            272.0,
            36.0,
            32.0,
            "core",
        ));
    }

    // Memory VRM
    parts.push(part(
        "QM1",
        PartKind::Mosfet,
        "QM1",
        "MOSFET rail mémoire",
        "Memory rail MOSFET",
        Side::Front,
        150.0,
        340.0,
        36.0,
        28.0,
        "vram",
    ));
    parts.push(part(
        "LM1",
        PartKind::Inductor,
        "LM1",
        "Bobine rail mémoire",
        "Memory rail inductor",
        Side::Front,
        198.0,
        338.0,
        36.0,
        32.0,
        "vram",
    ));
    parts.push(part(
        "CVM",
        PartKind::Capacitor,
        "CVM",
        "Condo rail VRAM",
        "VRAM rail capacitor",
        Side::Front,
        248.0,
        342.0,
        26.0,
        26.0,
        "vram",
    ));

    let vram_pos = [
        (330.0, 150.0),
        (400.0, 150.0),
        (500.0, 150.0),
        (570.0, 150.0),
        (330.0, 380.0),
        (400.0, 380.0),
        (500.0, 380.0),
        (570.0, 380.0),
        (300.0, 250.0),
        (620.0, 250.0),
        (300.0, 310.0),
        (620.0, 310.0),
    ];
    for (i, (x, y)) in vram_pos.iter().take(vram_count).enumerate() {
        parts.push(part(
            &format!("U{}", 2 + i),
            PartKind::Vram,
            &format!("U{}", 2 + i),
            "Puce mémoire VRAM",
            "VRAM memory chip",
            Side::Front,
            *x,
            *y,
            52.0,
            40.0,
            "vram",
        ));
    }

    // Back side
    parts.push(part(
        "BIOSB",
        PartKind::Bios,
        "BIOS",
        "BIOS (vue arrière, parfois ici)",
        "BIOS (back, sometimes here)",
        Side::Back,
        820.0,
        430.0,
        48.0,
        36.0,
        "3v3",
    ));
    if back_caps {
        for i in 0..8 {
            let x = 360.0 + (i % 4) as f32 * 40.0;
            let y = 230.0 + (i / 4) as f32 * 40.0;
            parts.push(part(
                &format!("CB{}", i + 1),
                PartKind::Capacitor,
                &format!("CB{}", i + 1),
                "Condo découplage GPU (arrière)",
                "GPU decoupling capacitor (back)",
                Side::Back,
                x,
                y,
                22.0,
                22.0,
                "core",
            ));
        }
        parts.push(part(
            "CVM2",
            PartKind::Capacitor,
            "CVM2",
            "Condo VRAM arrière",
            "Back VRAM capacitor",
            Side::Back,
            250.0,
            340.0,
            24.0,
            24.0,
            "vram",
        ));
    }
    parts.push(part(
        "PCIEB",
        PartKind::PcieSlot,
        "PCIe",
        "Doigt PCIe (arrière)",
        "PCIe fingers (back)",
        Side::Back,
        80.0,
        560.0,
        520.0,
        42.0,
        "pcie",
    ));
    parts.push(part(
        "R0",
        PartKind::Resistor,
        "R0",
        "Résistance d'exercice 4 Ω",
        "Exercise resistor 4 Ω",
        Side::Front,
        640.0,
        500.0,
        28.0,
        14.0,
        "12v",
    ));
    parts.push(part(
        "SHROUD",
        PartKind::PowerConnector,
        "FAN",
        "Carénage ventilateurs",
        "Fan shroud",
        Side::Front,
        40.0,
        40.0,
        120.0,
        36.0,
        "fan",
    ));
    parts.push(part(
        "FUSE",
        PartKind::Fuse,
        "F1",
        "Fusible 12 V",
        "12 V fuse",
        Side::Front,
        740.0,
        96.0,
        34.0,
        16.0,
        "12v",
    ));
    parts.push(part(
        "DRV",
        PartKind::Mosfet,
        "DRV",
        "Driver MOSFET",
        "Driver MOSFET",
        Side::Front,
        150.0,
        150.0,
        40.0,
        26.0,
        "12v",
    ));
    parts.push(part(
        "AL00",
        PartKind::Mosfet,
        "AL00",
        "Driver MOSFET AL00",
        "Driver MOSFET AL00",
        Side::Front,
        198.0,
        150.0,
        40.0,
        26.0,
        "12v",
    ));
    parts.push(part(
        "GS9216",
        PartKind::Regulator,
        "GS9216",
        "Régulateur PEX GS9216",
        "PEX regulator GS9216",
        Side::Front,
        700.0,
        470.0,
        46.0,
        36.0,
        "pex",
    ));
    parts.push(part(
        "PMIC",
        PartKind::Pwm,
        "PMIC",
        "Puce de monitoring d'alimentation",
        "Power monitoring chip",
        Side::Front,
        760.0,
        150.0,
        40.0,
        32.0,
        "12v",
    ));
    parts.push(part(
        "RB0",
        PartKind::Resistor,
        "RB0",
        "Résistance près de la mémoire B0",
        "Resistor near memory B0",
        Side::Front,
        430.0,
        196.0,
        22.0,
        12.0,
        "vram",
    ));
    parts.push(part(
        "RN1",
        PartKind::Resistor,
        "RN1",
        "Résistance voisine de B0",
        "Neighbour resistor of B0",
        Side::Front,
        500.0,
        196.0,
        22.0,
        12.0,
        "vram",
    ));
    parts.push(part(
        "C075",
        PartKind::Capacitor,
        "C075",
        "Condensateur rail 0,75 V (dos)",
        "0.75 V rail capacitor (back)",
        Side::Back,
        300.0,
        300.0,
        22.0,
        22.0,
        "075",
    ));
    parts.push(part(
        "C075B",
        PartKind::Capacitor,
        "C75B",
        "Petit condensateur arraché (dos)",
        "Knocked-off tiny capacitor (back)",
        Side::Back,
        330.0,
        300.0,
        16.0,
        16.0,
        "075",
    ));
    parts.push(part(
        "C075C",
        PartKind::Capacitor,
        "C75C",
        "Petit condensateur arraché (dos)",
        "Knocked-off tiny capacitor (back)",
        Side::Back,
        352.0,
        300.0,
        16.0,
        16.0,
        "075",
    ));
    parts
}

pub fn catalog() -> Vec<GpuBoard> {
    vec![
        GpuBoard {
            id: "gtx1060".into(),
            vendor: "NVIDIA".into(),
            model: "GTX 1060 6GB".into(),
            year: 2016,
            tdp_w: 120,
            parts: layout(6, true),
        },
        GpuBoard {
            id: "gtx1080".into(),
            vendor: "NVIDIA".into(),
            model: "GTX 1080".into(),
            year: 2016,
            tdp_w: 180,
            parts: layout(8, true),
        },
        GpuBoard {
            id: "rtx2060".into(),
            vendor: "NVIDIA".into(),
            model: "RTX 2060".into(),
            year: 2019,
            tdp_w: 160,
            parts: layout(6, true),
        },
        GpuBoard {
            id: "rtx3070".into(),
            vendor: "NVIDIA".into(),
            model: "RTX 3070".into(),
            year: 2020,
            tdp_w: 220,
            parts: layout(8, true),
        },
        GpuBoard {
            id: "rtx3080".into(),
            vendor: "NVIDIA".into(),
            model: "RTX 3080".into(),
            year: 2020,
            tdp_w: 320,
            parts: layout(10, true),
        },
        GpuBoard {
            id: "rtx4090".into(),
            vendor: "NVIDIA".into(),
            model: "RTX 4090".into(),
            year: 2022,
            tdp_w: 450,
            parts: layout(12, true),
        },
        GpuBoard {
            id: "rx580".into(),
            vendor: "AMD".into(),
            model: "RX 580".into(),
            year: 2017,
            tdp_w: 185,
            parts: layout(8, true),
        },
        GpuBoard {
            id: "rx5700xt".into(),
            vendor: "AMD".into(),
            model: "RX 5700 XT".into(),
            year: 2019,
            tdp_w: 225,
            parts: layout(8, true),
        },
        GpuBoard {
            id: "rx6800".into(),
            vendor: "AMD".into(),
            model: "RX 6800".into(),
            year: 2020,
            tdp_w: 250,
            parts: layout(8, true),
        },
        GpuBoard {
            id: "rx7900xtx".into(),
            vendor: "AMD".into(),
            model: "RX 7900 XTX".into(),
            year: 2022,
            tdp_w: 355,
            parts: layout_for("rx7900xtx"),
        },
        GpuBoard {
            id: "zotac5090".into(),
            vendor: "Zotac".into(),
            model: "RTX 5090".into(),
            year: 2025,
            tdp_w: 575,
            parts: layout_for("zotac5090"),
        },
        GpuBoard {
            id: "strix3090".into(),
            vendor: "Asus".into(),
            model: "ROG Strix RTX 3090".into(),
            year: 2020,
            tdp_w: 350,
            parts: layout_for("strix3090"),
        },
        GpuBoard {
            id: "evga3090".into(),
            vendor: "EVGA".into(),
            model: "RTX 3090".into(),
            year: 2020,
            tdp_w: 350,
            parts: layout_for("evga3090"),
        },
        GpuBoard {
            id: "msi3080".into(),
            vendor: "MSI".into(),
            model: "RTX 3080".into(),
            year: 2020,
            tdp_w: 320,
            parts: layout_for("msi3080"),
        },
        GpuBoard {
            id: "sapphire7900".into(),
            vendor: "Sapphire".into(),
            model: "RX 7900 XTX Gaming OC".into(),
            year: 2022,
            tdp_w: 355,
            parts: layout_for("sapphire7900"),
        },
        GpuBoard {
            id: "msi4080".into(),
            vendor: "MSI".into(),
            model: "RTX 4080".into(),
            year: 2022,
            tdp_w: 320,
            parts: layout_for("msi4080"),
        },
        GpuBoard {
            id: "rtx5070ti".into(),
            vendor: "NVIDIA".into(),
            model: "RTX 5070 Ti".into(),
            year: 2025,
            tdp_w: 300,
            parts: with_crack(layout_for("rtx5070ti")),
        },
        GpuBoard {
            id: "msi4090".into(),
            vendor: "MSI".into(),
            model: "RTX 4090".into(),
            year: 2022,
            tdp_w: 450,
            parts: layout_for("msi4090"),
        },
        GpuBoard {
            id: "msi5090".into(),
            vendor: "MSI".into(),
            model: "RTX 5090 SUPRIM".into(),
            year: 2025,
            tdp_w: 575,
            parts: with_dp_resistor(layout_for("msi5090")),
        },
        GpuBoard {
            id: "gigabyte5090".into(),
            vendor: "Gigabyte".into(),
            model: "RTX 5090".into(),
            year: 2025,
            tdp_w: 575,
            parts: layout_for("gigabyte5090"),
        },
        GpuBoard {
            id: "gigabyte5090putty".into(),
            vendor: "Gigabyte".into(),
            model: "RTX 5090 mastic".into(),
            year: 2025,
            tdp_w: 575,
            parts: layout_for("gigabyte5090putty"),
        },
        GpuBoard {
            id: "amd7900".into(),
            vendor: "AMD".into(),
            model: "RX 7900 XTX".into(),
            year: 2022,
            tdp_w: 355,
            parts: layout_for("amd7900"),
        },
        GpuBoard {
            id: "zotac3080ti".into(),
            vendor: "Zotac".into(),
            model: "RTX 3080 Ti".into(),
            year: 2021,
            tdp_w: 350,
            parts: layout_for("zotac3080ti"),
        },
        GpuBoard {
            id: "xfx7900".into(),
            vendor: "XFX".into(),
            model: "RX 7900 XTX".into(),
            year: 2022,
            tdp_w: 355,
            parts: layout_for("xfx7900"),
        },
    ]
}

fn with_crack(mut parts: Vec<Part>) -> Vec<Part> {
    parts.push(part(
        "CRACK",
        PartKind::Resistor,
        "CRACK",
        "Fissure du PCB",
        "PCB crack",
        Side::Front,
        470.0,
        300.0,
        80.0,
        10.0,
        "1v8",
    ));
    parts
}

fn with_dp_resistor(mut parts: Vec<Part>) -> Vec<Part> {
    parts.push(part(
        "RDP",
        PartKind::Resistor,
        "RDP",
        "Résistance près du DisplayPort",
        "Resistor near the DisplayPort",
        Side::Back,
        820.0,
        180.0,
        22.0,
        12.0,
        "pex",
    ));
    parts
}

pub fn board_by_id(id: &str) -> Option<GpuBoard> {
    catalog().into_iter().find(|b| b.id == id)
}
