use serde::{Deserialize, Serialize};

use crate::circuit::MultimeterReading;
use crate::i18n::L10n;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Side {
    Front,
    Back,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Inspect,
    Microscope,
    Ohm,
    Diode,
    Voltage,
    BenchPsu,
    Thermal,
    Flux,
    Iron,
    HotAir,
    Reflow,
    Reball,
    Replace,
    BiosFlash,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProbeMode {
    Ohm,
    Diode,
    Voltage,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BoardPart {
    pub id: String,
    pub label: String,
    pub name: L10n,
    pub side: Side,
    pub x: f32,
    pub y: f32,
    pub kind: String,
    #[serde(default)]
    pub failed: bool,
    #[serde(default)]
    pub visual_fault: String,
    #[serde(default)]
    pub visual_ok: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Probe {
    pub target: String,
    pub mode: ProbeMode,
    pub faulty: f64,
    pub healthy: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairStep {
    pub id: String,
    pub action: Tool,
    #[serde(default)]
    pub target: String,
    pub hint: L10n,
    #[serde(default)]
    pub need_flux: bool,
    #[serde(default)]
    pub temp_min: Option<u16>,
    #[serde(default)]
    pub temp_max: Option<u16>,
    #[serde(default)]
    pub flow_min: Option<u8>,
    #[serde(default)]
    pub flow_max: Option<u8>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RepairCase {
    pub id: String,
    pub gpu_id: String,
    pub title: L10n,
    pub brief: L10n,
    pub symptoms: L10n,
    pub difficulty: u8,
    #[serde(default)]
    pub unlock_after: Vec<String>,
    pub parts: Vec<BoardPart>,
    pub probes: Vec<Probe>,
    #[serde(default)]
    pub thermal_hot: Vec<String>,
    pub steps: Vec<RepairStep>,
    pub tips: Vec<L10n>,
    pub why: L10n,
    pub practices: Vec<L10n>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Action {
    pub tool: Tool,
    #[serde(default)]
    pub target: String,
    #[serde(default)]
    pub temp_c: Option<u16>,
    #[serde(default)]
    pub airflow: Option<u8>,
    #[serde(default)]
    pub inject_v: Option<f64>,
    #[serde(default)]
    pub current_limit_a: Option<f64>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ActionResult {
    pub ok: bool,
    pub message: L10n,
    pub reading: Option<String>,
    pub burned: bool,
    pub advanced: bool,
    pub won: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CaseOutcome {
    InProgress,
    Won,
    Burned,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GameSession {
    pub case_id: String,
    pub step_index: usize,
    pub score: i32,
    pub hints_used: u32,
    pub mistakes: u32,
    pub flux_on: Vec<String>,
    pub repaired: bool,
    pub psu_on: bool,
    pub inject_v: f64,
    pub outcome: CaseOutcome,
    pub log: Vec<L10n>,
    pub evidence: Vec<String>,
}

impl GameSession {
    pub fn start(case: &RepairCase) -> Self {
        Self {
            case_id: case.id.clone(),
            step_index: 0,
            score: 1000,
            hints_used: 0,
            mistakes: 0,
            flux_on: Vec::new(),
            repaired: false,
            psu_on: false,
            inject_v: 0.0,
            outcome: CaseOutcome::InProgress,
            log: vec![case.brief.clone()],
            evidence: Vec::new(),
        }
    }

    pub fn current_step<'a>(&self, case: &'a RepairCase) -> Option<&'a RepairStep> {
        case.steps.get(self.step_index)
    }

    pub fn use_hint(&mut self, case: &RepairCase) -> Option<L10n> {
        let tip = case
            .tips
            .get(self.hints_used as usize)
            .cloned()
            .or_else(|| self.current_step(case).map(|s| s.hint.clone()))?;
        self.hints_used += 1;
        self.score = (self.score - 40).max(0);
        self.log.push(tip.clone());
        Some(tip)
    }

    pub fn apply(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        if self.outcome != CaseOutcome::InProgress {
            return ActionResult {
                ok: false,
                message: L10n::new("La session est terminée.", "This session is over."),
                reading: None,
                burned: self.outcome == CaseOutcome::Burned,
                advanced: false,
                won: self.outcome == CaseOutcome::Won,
            };
        }

        let mut result = match action.tool {
            Tool::Inspect | Tool::Microscope => self.inspect(case, action),
            Tool::Ohm | Tool::Diode | Tool::Voltage => self.measure(case, action),
            Tool::Thermal => self.thermal(case, action),
            Tool::BenchPsu => self.psu(case, action),
            Tool::Flux
            | Tool::Iron
            | Tool::HotAir
            | Tool::Reflow
            | Tool::Reball
            | Tool::Replace
            | Tool::BiosFlash => return self.repair(case, action),
        };
        if result.ok {
            if let Some(step) = self.current_step(case).cloned() {
                if step.action == action.tool && target_ok(&step, action) {
                    let adv = self.advance(
                        case,
                        &format!("Étape OK : {}", step.id),
                        &format!("Step OK: {}", step.id),
                    );
                    result.advanced = true;
                    result.message = adv.message;
                }
            } else if self.repaired {
                return self.try_finish(case, action);
            }
        }
        result
    }

    fn inspect(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        let Some(part) = case.parts.iter().find(|p| p.id == action.target) else {
            return miss(self, "Clique un composant.", "Click a component.");
        };
        let visual = if !self.repaired && part.failed && !part.visual_fault.is_empty() {
            &part.visual_fault
        } else if !part.visual_ok.is_empty() {
            &part.visual_ok
        } else {
            "RAS / nothing obvious"
        };
        let micro = action.tool == Tool::Microscope;
        let detail = if micro {
            format!("{} [{}] — {visual}", part.label, part.kind)
        } else {
            format!("{} — {visual}", part.label)
        };
        self.evidence.push(format!("see:{}", part.id));
        ActionResult {
            ok: true,
            message: L10n::new(detail.clone(), detail),
            reading: None,
            burned: false,
            advanced: false,
            won: false,
        }
    }

    fn measure(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        if action.tool == Tool::Voltage && !self.psu_on {
            return miss(
                self,
                "Allume d'abord l'alim de labo (ou le slot) pour mesurer une tension.",
                "Power the board first (bench PSU) before measuring voltage.",
            );
        }
        let mode = match action.tool {
            Tool::Ohm => ProbeMode::Ohm,
            Tool::Diode => ProbeMode::Diode,
            _ => ProbeMode::Voltage,
        };
        let healthy_board = self.repaired;
        let probe = case
            .probes
            .iter()
            .find(|p| p.target == action.target && p.mode == mode);
        let value = match probe {
            Some(p) if healthy_board => p.healthy,
            Some(p) => p.faulty,
            None => match mode {
                ProbeMode::Ohm => 12_000.0,
                ProbeMode::Diode => 0.55,
                ProbeMode::Voltage => 0.0,
            },
        };
        let reading = match mode {
            ProbeMode::Ohm => MultimeterReading::resistance(value),
            ProbeMode::Diode => MultimeterReading::diode(value),
            ProbeMode::Voltage => MultimeterReading::voltage(value),
        };
        self.evidence
            .push(format!("meas:{}:{mode:?}", action.target));
        ActionResult {
            ok: true,
            message: L10n::new(
                format!("{} → {}", action.target, reading.display),
                format!("{} → {}", action.target, reading.display),
            ),
            reading: Some(reading.display),
            burned: false,
            advanced: false,
            won: false,
        }
    }

    fn thermal(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        if !self.psu_on {
            return miss(
                self,
                "La caméra thermique ne voit rien si la carte n'est pas alimentée (injection limitée).",
                "The thermal camera sees nothing unless the board is powered (limited injection).",
            );
        }
        if self.repaired {
            return ActionResult {
                ok: true,
                message: L10n::new(
                    "Plus de point chaud anormal.",
                    "No abnormal hot spot anymore.",
                ),
                reading: Some("32 °C".into()),
                burned: false,
                advanced: false,
                won: false,
            };
        }
        let hot = case.thermal_hot.iter().any(|id| id == &action.target)
            || (action.target.is_empty() && !case.thermal_hot.is_empty());
        if hot {
            let who = if action.target.is_empty() {
                case.thermal_hot.join(", ")
            } else {
                action.target.clone()
            };
            self.evidence.push(format!("hot:{who}"));
            ActionResult {
                ok: true,
                message: L10n::new(
                    format!("Point chaud sur {who} !"),
                    format!("Hot spot on {who}!"),
                ),
                reading: Some("96 °C".into()),
                burned: false,
                advanced: false,
                won: false,
            }
        } else {
            ActionResult {
                ok: true,
                message: L10n::new("Température normale ici.", "Normal temperature here."),
                reading: Some("34 °C".into()),
                burned: false,
                advanced: false,
                won: false,
            }
        }
    }

    fn psu(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        let v = action.inject_v.unwrap_or(12.0);
        let limit = action.current_limit_a.unwrap_or(1.0);
        if v > 12.6 {
            return self.burn(
                "Tension trop haute : tu as cramé l'étage d'entrée.",
                "Voltage too high: the input stage is cooked.",
            );
        }
        self.psu_on = v > 0.1;
        self.inject_v = v;
        if !self.repaired
            && limit > 2.5
            && case
                .probes
                .iter()
                .any(|p| p.mode == ProbeMode::Ohm && p.faulty < 1.0)
        {
            return self.burn(
                "Limite de courant trop haute sur un court-circuit : les pistes chauffent et ça brûle.",
                "Current limit too high on a short: traces heat up and burn.",
            );
        }
        let msg = if self.repaired {
            L10n::new(
                format!("Injection {v:.1} V, limite {limit:.1} A : consommation normale."),
                format!("Injecting {v:.1} V, limit {limit:.1} A: normal draw."),
            )
        } else {
            L10n::new(
                format!("Injection {v:.1} V, limite {limit:.1} A : la carte tire le courant de limite (défaut encore présent)."),
                format!("Injecting {v:.1} V, limit {limit:.1} A: the board hits the current limit (fault still present)."),
            )
        };
        ActionResult {
            ok: true,
            message: msg,
            reading: Some(format!("{v:.1} V")),
            burned: false,
            advanced: false,
            won: false,
        }
    }

    fn repair(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        let Some(step) = self.current_step(case).cloned() else {
            return self.try_finish(case, action);
        };

        if action.tool == Tool::Flux {
            if action.target.is_empty() {
                return miss(self, "Choisis où poser le flux.", "Pick where to put flux.");
            }
            if !self.flux_on.contains(&action.target) {
                self.flux_on.push(action.target.clone());
            }
            if step.action == Tool::Flux && target_ok(&step, action) {
                return self.advance(case, "Flux posé.", "Flux applied.");
            }
            return ActionResult {
                ok: true,
                message: L10n::new("Flux posé.", "Flux applied."),
                reading: None,
                burned: false,
                advanced: false,
                won: false,
            };
        }

        if action.tool == Tool::HotAir || action.tool == Tool::Reflow || action.tool == Tool::Reball
        {
            let temp = action.temp_c.unwrap_or(0);
            let flow = action.airflow.unwrap_or(0);
            if temp >= 430 || (temp >= 400 && flow >= 80) {
                return self.burn(
                    "Trop chaud / trop d'air : un composant voisin a cloqué. Carte perdue pour cette tentative.",
                    "Too hot / too much air: a nearby part blistered. Board lost for this attempt.",
                );
            }
        }

        if step.action != action.tool || !target_ok(&step, action) {
            self.mistakes += 1;
            self.score = (self.score - 25).max(0);
            return ActionResult {
                ok: false,
                message: L10n::new(
                    format!("Pas encore. Étape attendue : {:?}.", step.action),
                    format!("Not yet. Expected step: {:?}.", step.action),
                ),
                reading: None,
                burned: false,
                advanced: false,
                won: false,
            };
        }

        if step.need_flux
            && !self
                .flux_on
                .iter()
                .any(|t| t == &step.target || step.target.is_empty())
        {
            self.mistakes += 1;
            self.score = (self.score - 15).max(0);
            return miss(
                self,
                "Sans flux, la soudure ne mouille pas. Pose du flux d'abord.",
                "Without flux the solder will not wet. Apply flux first.",
            );
        }

        if let (Some(min), Some(max)) = (step.temp_min, step.temp_max) {
            let temp = action.temp_c.unwrap_or(0);
            if temp < min {
                return miss(
                    self,
                    "Température trop basse : la soudure ne fond pas.",
                    "Temperature too low: the solder will not melt.",
                );
            }
            if temp > max {
                return self.burn(
                    "Trop chaud pour cette puce : pads arrachés.",
                    "Too hot for this chip: pads lifted.",
                );
            }
        }
        if let (Some(min), Some(max)) = (step.flow_min, step.flow_max) {
            let flow = action.airflow.unwrap_or(0);
            if flow < min || flow > max {
                self.mistakes += 1;
                self.score = (self.score - 20).max(0);
                return miss(
                    self,
                    "Débit d'air inadapté : trop faible = froid, trop fort = tu souffles les petits CMS.",
                    "Airflow is wrong: too low stays cold, too high blows small SMD parts away.",
                );
            }
        }

        let fr = format!("Étape OK : {}", step.id);
        let en = format!("Step OK: {}", step.id);
        self.advance(case, &fr, &en)
    }

    fn try_finish(&mut self, case: &RepairCase, action: &Action) -> ActionResult {
        if action.tool == Tool::Voltage || action.tool == Tool::BenchPsu {
            if action.tool == Tool::BenchPsu {
                self.psu_on = true;
            }
            if !self.psu_on {
                return miss(
                    self,
                    "Alimente la carte pour vérifier.",
                    "Power the board to verify.",
                );
            }
            self.repaired = true;
            self.outcome = CaseOutcome::Won;
            self.score = (self.score + 150).min(1200);
            self.log.push(case.why.clone());
            return ActionResult {
                ok: true,
                message: L10n::new(
                    "Vérification OK : les rails sont bons. Carte réparée !",
                    "Verify OK: rails look good. Board repaired!",
                ),
                reading: Some("OK".into()),
                burned: false,
                advanced: true,
                won: true,
            };
        }
        miss(
            self,
            "Réparation faite. Vérifie avec l'alim puis une mesure de tension.",
            "Repair done. Verify with the PSU, then a voltage measurement.",
        )
    }

    fn advance(&mut self, case: &RepairCase, fr: &str, en: &str) -> ActionResult {
        self.step_index += 1;
        self.score = (self.score + 30).min(1200);
        if self.step_index >= case.steps.len() {
            self.repaired = true;
        }
        self.log.push(L10n::new(fr, en));
        ActionResult {
            ok: true,
            message: L10n::new(fr, en),
            reading: None,
            burned: false,
            advanced: true,
            won: false,
        }
    }

    fn burn(&mut self, fr: &str, en: &str) -> ActionResult {
        self.outcome = CaseOutcome::Burned;
        self.score = (self.score - 300).max(0);
        self.log.push(L10n::new(fr, en));
        ActionResult {
            ok: false,
            message: L10n::new(fr, en),
            reading: None,
            burned: true,
            advanced: false,
            won: false,
        }
    }
}

fn target_ok(step: &RepairStep, action: &Action) -> bool {
    step.target.is_empty() || step.target == action.target
}

fn miss(session: &mut GameSession, fr: &str, en: &str) -> ActionResult {
    session.mistakes += 1;
    session.score = (session.score - 10).max(0);
    ActionResult {
        ok: false,
        message: L10n::new(fr, en),
        reading: None,
        burned: false,
        advanced: false,
        won: false,
    }
}

pub fn play_script(case: &RepairCase, actions: &[Action]) -> GameSession {
    let mut session = GameSession::start(case);
    for action in actions {
        session.apply(case, action);
        if session.outcome != CaseOutcome::InProgress {
            break;
        }
    }
    session
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::load_bundled;

    fn act(tool: Tool, target: &str) -> Action {
        Action {
            tool,
            target: target.into(),
            temp_c: None,
            airflow: None,
            inject_v: None,
            current_limit_a: None,
        }
    }

    #[test]
    fn five_cases_are_completable() {
        let cat = load_bundled().unwrap();
        assert!(cat.cases.len() >= 5);
        for case in cat.cases.iter().take(5) {
            let mut session = GameSession::start(case);
            for step in &case.steps {
                if step.need_flux {
                    session.apply(
                        case,
                        &Action {
                            tool: Tool::Flux,
                            target: step.target.clone(),
                            temp_c: None,
                            airflow: None,
                            inject_v: None,
                            current_limit_a: None,
                        },
                    );
                }
                let mut action = act(step.action, &step.target);
                action.temp_c = step.temp_min.map(|t| t + 10);
                action.airflow = step.flow_min.map(|f| f + 5);
                action.inject_v = Some(1.0);
                action.current_limit_a = Some(1.0);
                if step.action == Tool::Voltage {
                    session.psu_on = true;
                }
                let result = session.apply(case, &action);
                assert!(
                    result.ok,
                    "case {} step {} failed: {}",
                    case.id, step.id, result.message.en
                );
            }
            session.apply(
                case,
                &Action {
                    tool: Tool::BenchPsu,
                    target: "12V".into(),
                    temp_c: None,
                    airflow: None,
                    inject_v: Some(12.0),
                    current_limit_a: Some(1.0),
                },
            );
            let verify = session.apply(case, &act(Tool::Voltage, "VCORE"));
            assert!(
                session.outcome == CaseOutcome::Won || verify.won,
                "case {} not won, outcome {:?}",
                case.id,
                session.outcome
            );
        }
    }

    #[test]
    fn overheating_burns_board() {
        let cat = load_bundled().unwrap();
        let case = &cat.cases[0];
        let mut session = GameSession::start(case);
        let result = session.apply(
            case,
            &Action {
                tool: Tool::HotAir,
                target: case
                    .steps
                    .first()
                    .map(|s| s.target.clone())
                    .unwrap_or_default(),
                temp_c: Some(450),
                airflow: Some(90),
                inject_v: None,
                current_limit_a: None,
            },
        );
        assert!(result.burned);
        assert_eq!(session.outcome, CaseOutcome::Burned);
    }
}
