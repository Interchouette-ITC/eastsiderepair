use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::game::RepairCase;
use crate::lesson::Lesson;
use crate::progress::Achievement;

#[derive(Debug, Error)]
pub enum LoadError {
    #[error("json: {0}")]
    Json(#[from] serde_json::Error),
    #[error("missing catalog piece: {0}")]
    Missing(String),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GpuModel {
    pub id: String,
    pub name: String,
    pub vendor: String,
    pub year: u16,
    pub tdp_w: u16,
    pub memory: String,
    pub notes_fr: String,
    pub notes_en: String,
    pub accent: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Catalog {
    pub lessons: Vec<Lesson>,
    pub cases: Vec<RepairCase>,
    pub gpus: Vec<GpuModel>,
    pub achievements: Vec<Achievement>,
}

impl Catalog {
    pub fn lesson(&self, id: &str) -> Option<&Lesson> {
        self.lessons.iter().find(|l| l.id == id)
    }

    pub fn case(&self, id: &str) -> Option<&RepairCase> {
        self.cases.iter().find(|c| c.id == id)
    }

    pub fn gpu(&self, id: &str) -> Option<&GpuModel> {
        self.gpus.iter().find(|g| g.id == id)
    }

    pub fn next_lesson(&self, id: &str) -> Option<&Lesson> {
        let current = self.lesson(id)?;
        self.lessons
            .iter()
            .filter(|l| l.track == current.track)
            .find(|l| l.order == current.order + 1)
    }

    pub fn previous_lesson(&self, id: &str) -> Option<&Lesson> {
        let current = self.lesson(id)?;
        if current.order == 0 {
            return None;
        }
        self.lessons
            .iter()
            .filter(|l| l.track == current.track)
            .find(|l| l.order + 1 == current.order)
    }
}

pub fn load_from_pairs(pairs: &[(&str, &str)]) -> Result<Catalog, LoadError> {
    let mut catalog = Catalog::default();
    for (path, text) in pairs {
        if path.starts_with("lessons/") {
            catalog.lessons.push(serde_json::from_str(text)?);
        } else if path.starts_with("cases/") {
            catalog.cases.push(serde_json::from_str(text)?);
        } else if *path == "gpus.json" {
            catalog.gpus = serde_json::from_str(text)?;
        } else if *path == "achievements.json" {
            catalog.achievements = serde_json::from_str(text)?;
        }
    }
    catalog
        .lessons
        .sort_by_key(|l| (track_ord(l.track), l.order));
    catalog.cases.sort_by(|a, b| a.id.cmp(&b.id));
    if catalog.lessons.is_empty() {
        return Err(LoadError::Missing("lessons".into()));
    }
    Ok(catalog)
}

fn track_ord(t: crate::lesson::Track) -> u8 {
    match t {
        crate::lesson::Track::Remedial => 0,
        crate::lesson::Track::Main => 1,
    }
}

pub fn load_bundled() -> Result<Catalog, LoadError> {
    load_from_pairs(crate::BUNDLED_JSON)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lesson::Track;

    #[test]
    fn bundled_catalog_loads() {
        let cat = load_bundled().expect("catalog");
        assert!(cat.lessons.iter().any(|l| l.id == "day-01" && !l.stub));
        assert!(cat
            .lessons
            .iter()
            .any(|l| l.id == "day-02" && !l.qcm.is_empty()));
        assert!(
            cat.lessons
                .iter()
                .filter(|l| l.track == Track::Remedial && !l.stub)
                .count()
                >= 4
        );
        assert!(
            cat.lessons
                .iter()
                .filter(|l| l.track == Track::Main && !l.stub)
                .count()
                >= 10
        );
        assert!(cat.cases.len() >= 5);
        assert!(cat.gpus.len() >= 8);
    }
}
