use serde::{Deserialize, Serialize};

/// Simple series circuit for Ohm's law: one source, one resistor.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct OhmCircuit {
    pub voltage_v: f64,
    pub resistance_ohm: f64,
}

impl OhmCircuit {
    pub fn new(voltage_v: f64, resistance_ohm: f64) -> Self {
        Self {
            voltage_v,
            resistance_ohm,
        }
    }

    pub fn current_a(&self) -> f64 {
        if self.resistance_ohm.abs() < 1e-12 {
            f64::INFINITY
        } else {
            self.voltage_v / self.resistance_ohm
        }
    }

    pub fn power_w(&self) -> f64 {
        self.voltage_v * self.current_a()
    }

    pub fn is_short(&self) -> bool {
        self.resistance_ohm < 0.5
    }

    pub fn is_open(&self) -> bool {
        self.resistance_ohm > 1.0e7
    }
}

pub fn series_resistance(values: &[f64]) -> f64 {
    values.iter().sum()
}

pub fn parallel_resistance(values: &[f64]) -> f64 {
    let inv: f64 = values
        .iter()
        .map(|r| {
            if r.abs() < 1e-12 {
                f64::INFINITY
            } else {
                1.0 / r
            }
        })
        .sum();
    if inv.abs() < 1e-18 {
        f64::INFINITY
    } else {
        1.0 / inv
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MultimeterMode {
    VoltageDc,
    Resistance,
    Diode,
    Continuity,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MultimeterReading {
    pub mode: MultimeterMode,
    pub value: f64,
    pub unit: String,
    pub display: String,
    pub beep: bool,
}

impl MultimeterReading {
    pub fn voltage(volts: f64) -> Self {
        Self {
            mode: MultimeterMode::VoltageDc,
            value: volts,
            unit: "V".into(),
            display: format!("{volts:.3} V"),
            beep: false,
        }
    }

    pub fn resistance(ohm: f64) -> Self {
        let (display, beep) = if ohm < 1.0 {
            (format!("{ohm:.2} Ω  SHORT"), true)
        } else if ohm > 1.0e6 {
            ("OL".into(), false)
        } else if ohm >= 1000.0 {
            (format!("{:.2} kΩ", ohm / 1000.0), false)
        } else {
            (format!("{ohm:.1} Ω"), ohm < 30.0)
        };
        Self {
            mode: MultimeterMode::Resistance,
            value: ohm,
            unit: "Ω".into(),
            display,
            beep,
        }
    }

    pub fn diode(vf: f64) -> Self {
        let display = if vf < 0.05 {
            format!("{vf:.3} V  SHORT")
        } else if vf > 2.0 {
            "OL".into()
        } else {
            format!("{vf:.3} V")
        };
        Self {
            mode: MultimeterMode::Diode,
            value: vf,
            unit: "V".into(),
            display,
            beep: vf < 0.05,
        }
    }
}

/// Virtual trainer board used in lessons: a few labeled pads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrainerPad {
    BatPlus,
    BatMinus,
    R1,
    ShortPad,
    DiodeA,
    Gnd,
}

pub fn trainer_measure(
    mode: MultimeterMode,
    red: TrainerPad,
    black: TrainerPad,
) -> MultimeterReading {
    use MultimeterMode::*;
    use TrainerPad::*;
    match mode {
        VoltageDc => {
            let v = match (red, black) {
                (BatPlus, BatMinus | Gnd) => 9.0,
                (R1, BatMinus | Gnd) => 9.0,
                (BatMinus | Gnd, BatPlus) => -9.0,
                _ => 0.0,
            };
            MultimeterReading::voltage(v)
        }
        Resistance | Continuity => {
            let ohm = match (red, black) {
                (BatPlus, R1) | (R1, BatPlus) => 100.0,
                (ShortPad, Gnd | BatMinus) | (Gnd | BatMinus, ShortPad) => 0.2,
                (DiodeA, Gnd | BatMinus) | (Gnd | BatMinus, DiodeA) => 1.0e7,
                (a, b) if a == b => 0.1,
                _ => 1.0e7,
            };
            MultimeterReading::resistance(ohm)
        }
        Diode => {
            let vf = match (red, black) {
                (DiodeA, Gnd | BatMinus) => 0.612,
                (Gnd | BatMinus, DiodeA) => 2.5,
                (ShortPad, Gnd | BatMinus) | (Gnd | BatMinus, ShortPad) => 0.001,
                _ => 2.5,
            };
            MultimeterReading::diode(vf)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ohm_day1_examples() {
        let c = OhmCircuit::new(10.0, 5.0);
        assert!((c.current_a() - 2.0).abs() < 1e-9);
        let c = OhmCircuit::new(12.0, 4.0);
        assert!((c.current_a() - 3.0).abs() < 1e-9);
        assert!((c.power_w() - 36.0).abs() < 1e-9);
    }

    #[test]
    fn gpu_power_example() {
        let p: f64 = 12.0 * 25.0;
        assert!((p - 300.0).abs() < 1e-9);
    }

    #[test]
    fn series_and_parallel() {
        assert!((series_resistance(&[100.0, 220.0]) - 320.0).abs() < 1e-9);
        assert!((parallel_resistance(&[100.0, 100.0]) - 50.0).abs() < 1e-9);
    }

    #[test]
    fn trainer_detects_short() {
        let r = trainer_measure(
            MultimeterMode::Resistance,
            TrainerPad::ShortPad,
            TrainerPad::Gnd,
        );
        assert!(r.beep);
        assert!(r.value < 1.0);
    }
}
