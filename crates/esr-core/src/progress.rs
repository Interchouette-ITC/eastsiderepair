use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::content::Catalog;
use crate::i18n::L10n;
use crate::lesson::Track;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Achievement {
    pub id: String,
    pub title: L10n,
    pub description: L10n,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Progress {
    #[serde(default)]
    pub completed_lessons: BTreeSet<String>,
    #[serde(default)]
    pub qcm_scores: BTreeMap<String, u32>,
    #[serde(default)]
    pub exercise_scores: BTreeMap<String, u32>,
    #[serde(default)]
    pub completed_cases: BTreeMap<String, u32>,
    #[serde(default)]
    pub achievements: BTreeSet<String>,
    #[serde(default)]
    pub xp: u32,
}

impl Progress {
    pub fn lesson_unlocked(&self, catalog: &Catalog, lesson_id: &str) -> bool {
        let Some(lesson) = catalog.lesson(lesson_id) else {
            return false;
        };
        if lesson.track == Track::Remedial && lesson.order <= 1 {
            return true;
        }
        if lesson.track == Track::Main && lesson.order <= 1 {
            return true;
        }
        catalog
            .previous_lesson(lesson_id)
            .map(|prev| self.completed_lessons.contains(&prev.id) || prev.stub)
            .unwrap_or(true)
    }

    pub fn case_unlocked(&self, catalog: &Catalog, case_id: &str) -> bool {
        let Some(case) = catalog.case(case_id) else {
            return false;
        };
        if case.unlock_after.is_empty() {
            return true;
        }
        case.unlock_after
            .iter()
            .all(|id| self.completed_lessons.contains(id))
    }

    pub fn complete_lesson(
        &mut self,
        catalog: &Catalog,
        lesson_id: &str,
        qcm: u32,
        exercises: u32,
    ) {
        self.completed_lessons.insert(lesson_id.to_string());
        self.qcm_scores.insert(lesson_id.to_string(), qcm);
        self.exercise_scores
            .insert(lesson_id.to_string(), exercises);
        self.xp = self.xp.saturating_add(50 + qcm * 10 + exercises * 5);
        self.refresh_achievements(catalog);
    }

    pub fn complete_case(&mut self, catalog: &Catalog, case_id: &str, score: u32) {
        let entry = self.completed_cases.entry(case_id.to_string()).or_insert(0);
        if score > *entry {
            *entry = score;
        }
        self.xp = self.xp.saturating_add(score / 10);
        self.refresh_achievements(catalog);
    }

    pub fn refresh_achievements(&mut self, catalog: &Catalog) {
        if self.completed_lessons.contains("r01") {
            self.achievements.insert("first_atom".into());
        }
        if self.completed_lessons.contains("day-01") {
            self.achievements.insert("ohm_rookie".into());
        }
        if !self.completed_cases.is_empty() {
            self.achievements.insert("first_fix".into());
        }
        if self.completed_cases.len() >= 5 {
            self.achievements.insert("bench_regular".into());
        }
        if catalog
            .lessons
            .iter()
            .filter(|l| l.track == Track::Remedial && !l.stub)
            .all(|l| self.completed_lessons.contains(&l.id))
        {
            self.achievements.insert("bases_ok".into());
        }
        if self.completed_cases.values().any(|s| *s >= 900) {
            self.achievements.insert("clean_hands".into());
        }
    }

    pub fn level(&self) -> u32 {
        1 + self.xp / 200
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::content::load_bundled;

    #[test]
    fn day1_open_day2_locked_until_complete() {
        let cat = load_bundled().unwrap();
        let mut p = Progress::default();
        assert!(p.lesson_unlocked(&cat, "day-01"));
        assert!(!p.lesson_unlocked(&cat, "day-02"));
        p.complete_lesson(&cat, "day-01", 0, 80);
        assert!(p.lesson_unlocked(&cat, "day-02"));
        assert!(p.achievements.contains("ohm_rookie"));
    }
}
