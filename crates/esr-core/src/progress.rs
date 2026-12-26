use serde::{Deserialize, Serialize};

use crate::i18n::Lang;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Progress {
    pub lang: Lang,
    pub completed_lessons: Vec<String>,
    pub completed_cases: Vec<String>,
    pub achievements: Vec<String>,
    pub xp: u32,
    pub best_scores: Vec<(String, i32)>,
    pub tutor_enabled: bool,
    pub tutor_url: String,
    #[serde(default = "default_screens")]
    pub bench_screens: u8,
    #[serde(default)]
    pub qcm_awarded: Vec<String>,
    #[serde(default)]
    pub free_play: bool,
    #[serde(default)]
    pub sessions_done: Vec<String>,
    #[serde(default)]
    pub badge_queue: Vec<String>,
    #[serde(default)]
    pub badges_seen: Vec<String>,
}

fn default_screens() -> u8 {
    1
}

impl Progress {
    pub fn new() -> Self {
        Self {
            lang: Lang::Fr,
            tutor_url: "http://127.0.0.1:11434".into(),
            bench_screens: 1,
            free_play: false,
            ..Self::default()
        }
    }

    pub fn lesson_done(&self, id: &str) -> bool {
        self.completed_lessons.iter().any(|x| x == id)
    }

    pub fn case_done(&self, id: &str) -> bool {
        self.completed_cases.iter().any(|x| x == id)
    }

    pub fn award_qcm(&mut self, key: &str, xp: u32) -> bool {
        if self.qcm_awarded.iter().any(|item| item == key) {
            return false;
        }
        self.qcm_awarded.push(key.to_string());
        self.xp += xp;
        true
    }

    pub fn complete_lesson(&mut self, id: &str, xp: u32) {
        if !self.lesson_done(id) {
            self.completed_lessons.push(id.to_string());
            self.xp += xp;
        }
        self.unlock_achievements();
    }

    pub fn note_practice(&mut self, never_burned: bool, stopped_injection: bool, used_flux: bool) {
        if never_burned {
            self.grant_badge("cool-hands");
        }
        if stopped_injection {
            self.grant_badge("inject-stop");
        }
        if used_flux {
            self.grant_badge("flux-first");
        }
    }

    pub fn complete_session(&mut self, id: &str) {
        if !self.sessions_done.iter().any(|item| item == id) {
            self.sessions_done.push(id.to_string());
            self.xp += 40;
        }
        self.unlock_achievements();
    }

    /// Keep progress from the shell and from the native bench.
    pub fn merge(&mut self, other: &Progress) {
        fn union(dst: &mut Vec<String>, src: &[String]) {
            for item in src {
                if !dst.iter().any(|seen| seen == item) {
                    dst.push(item.clone());
                }
            }
        }
        union(&mut self.completed_lessons, &other.completed_lessons);
        union(&mut self.completed_cases, &other.completed_cases);
        union(&mut self.achievements, &other.achievements);
        union(&mut self.qcm_awarded, &other.qcm_awarded);
        union(&mut self.sessions_done, &other.sessions_done);
        union(&mut self.badges_seen, &other.badges_seen);
        for badge in &other.badge_queue {
            if !self.badges_seen.iter().any(|seen| seen == badge)
                && !self.badge_queue.iter().any(|queued| queued == badge)
            {
                self.badge_queue.push(badge.clone());
            }
        }
        self.xp = self.xp.max(other.xp);
        for (id, score) in &other.best_scores {
            if let Some(slot) = self.best_scores.iter_mut().find(|(case, _)| case == id) {
                slot.1 = slot.1.max(*score);
            } else {
                self.best_scores.push((id.clone(), *score));
            }
        }
        if other.free_play {
            self.free_play = true;
        }
        self.unlock_achievements();
    }

    pub fn take_badge_popup(&mut self) -> Option<String> {
        if self.badge_queue.is_empty() {
            None
        } else {
            let badge = self.badge_queue.remove(0);
            if !self.badges_seen.iter().any(|seen| seen == &badge) {
                self.badges_seen.push(badge.clone());
            }
            Some(badge)
        }
    }

    fn grant_badge(&mut self, id: &str) {
        if !self.achievements.iter().any(|item| item == id) {
            self.achievements.push(id.to_string());
            self.badge_queue.push(id.to_string());
        }
    }

    pub fn complete_case(&mut self, id: &str, score: i32, stars: u8) {
        if !self.case_done(id) {
            self.completed_cases.push(id.to_string());
        }
        if let Some(slot) = self.best_scores.iter_mut().find(|(c, _)| c == id) {
            if score > slot.1 {
                slot.1 = score;
            }
        } else {
            self.best_scores.push((id.to_string(), score));
        }
        self.xp += (score.max(0) as u32) / 10 + u32::from(stars) * 25;
        self.unlock_achievements();
    }

    pub fn level(&self) -> u32 {
        1 + self.xp / 200
    }

    fn unlock_achievements(&mut self) {
        let grant = |id: &str, cond: bool, list: &mut Vec<String>| {
            if cond && !list.iter().any(|x| x == id) {
                list.push(id.to_string());
            }
        };
        grant(
            "first-lesson",
            !self.completed_lessons.is_empty(),
            &mut self.achievements,
        );
        grant("day2", self.lesson_done("day-02"), &mut self.achievements);
        grant(
            "first-repair",
            !self.completed_cases.is_empty(),
            &mut self.achievements,
        );
        grant(
            "five-repairs",
            self.completed_cases.len() >= 5,
            &mut self.achievements,
        );
        grant("bench-tech", self.xp >= 800, &mut self.achievements);
    }
}

pub fn lesson_unlocked(progress: &Progress, lesson_id: &str, requires: &[String]) -> bool {
    requires.iter().all(|r| progress.lesson_done(r)) || lesson_id == "bases-01"
}

pub fn case_unlocked(
    progress: &Progress,
    requires_lessons: &[String],
    requires_cases: &[String],
) -> bool {
    if progress.free_play {
        return true;
    }
    requires_lessons.iter().all(|r| progress.lesson_done(r))
        && requires_cases.iter().all(|r| progress.case_done(r))
}

pub fn career_rank(progress: &Progress) -> &'static str {
    if progress.case_done("nwr-071")
        || (progress.lesson_done("day-07") && progress.completed_cases.len() >= 5)
    {
        "maitre-bga"
    } else if !progress.completed_cases.is_empty() {
        "reparateur"
    } else if progress.lesson_done("day-03") {
        "technicien"
    } else {
        "apprenti"
    }
}
