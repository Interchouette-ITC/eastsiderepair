use serde::{Deserialize, Serialize};

use crate::i18n::L10n;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Track {
    Remedial,
    Main,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub track: Track,
    pub order: u32,
    pub month: u32,
    pub day: u32,
    #[serde(default)]
    pub stub: bool,
    pub title: L10n,
    pub summary: L10n,
    #[serde(default = "default_minutes")]
    pub minutes: u32,
    #[serde(default)]
    pub qcm: Vec<QcmQuestion>,
    #[serde(default)]
    pub sections: Vec<Section>,
    #[serde(default)]
    pub unlocks_cases: Vec<String>,
}

fn default_minutes() -> u32 {
    60
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct QcmQuestion {
    pub id: String,
    pub prompt: L10n,
    pub choices: Vec<L10n>,
    pub answer_index: usize,
    pub explain: L10n,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Section {
    Theory {
        title: L10n,
        body: L10n,
    },
    Exercise {
        title: L10n,
        items: Vec<Exercise>,
    },
    Recap {
        title: L10n,
        body: L10n,
    },
    Interactive {
        widget: InteractiveWidget,
        title: L10n,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum InteractiveWidget {
    OhmSim,
    Multimeter,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Exercise {
    pub id: String,
    pub prompt: L10n,
    #[serde(flatten)]
    pub kind: ExerciseKind,
    pub explain: L10n,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "answer_kind", rename_all = "snake_case")]
pub enum ExerciseKind {
    Numeric {
        answer: f64,
        #[serde(default)]
        unit: String,
        #[serde(default = "default_tol")]
        tolerance: f64,
    },
    Choice {
        choices: Vec<L10n>,
        answer_index: usize,
    },
    Text {
        answers: Vec<String>,
    },
}

fn default_tol() -> f64 {
    0.05
}

impl Exercise {
    pub fn check_numeric(&self, value: f64) -> bool {
        match &self.kind {
            ExerciseKind::Numeric {
                answer, tolerance, ..
            } => (value - answer).abs() <= *tolerance * answer.abs().max(1.0),
            _ => false,
        }
    }

    pub fn check_choice(&self, index: usize) -> bool {
        match &self.kind {
            ExerciseKind::Choice { answer_index, .. } => index == *answer_index,
            _ => false,
        }
    }

    pub fn check_text(&self, value: &str) -> bool {
        match &self.kind {
            ExerciseKind::Text { answers } => {
                let norm = normalize(value);
                answers.iter().any(|a| normalize(a) == norm)
            }
            _ => false,
        }
    }
}

fn normalize(s: &str) -> String {
    s.trim().to_lowercase().replace(',', ".").replace(' ', "")
}

pub fn qcm_score(questions: &[QcmQuestion], answers: &[Option<usize>]) -> (usize, usize) {
    let total = questions.len();
    let mut ok = 0;
    for (q, a) in questions.iter().zip(answers.iter()) {
        if *a == Some(q.answer_index) {
            ok += 1;
        }
    }
    (ok, total)
}
