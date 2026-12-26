//! NorthWestRepair research catalog. Null source fields stay absent.

use serde::Deserialize;

const CATALOG_JSON: &str = include_str!("../../../content/research/nwr/cases.json");

#[derive(Clone, Debug, Deserialize)]
pub struct NwrCase {
    pub case_id: String,
    pub video_id: String,
    pub video_part: Option<u32>,
    pub video_title: String,
    pub video_url: String,
    pub card_model: String,
    pub card_family: Option<String>,
    pub reported_symptom: String,
    pub key_measurements: Option<Vec<String>>,
    pub root_cause: String,
    pub fix: String,
    pub outcome: String,
    pub difficulty_1_5: u8,
    pub difficulty_note: String,
    pub tips: Option<Vec<String>>,
    pub safety_burn_risks: Option<Vec<String>>,
}

pub fn catalog() -> Vec<NwrCase> {
    serde_json::from_str(CATALOG_JSON).expect("NWR catalog JSON")
}

pub fn case_by_id(id: &str) -> Option<NwrCase> {
    catalog().into_iter().find(|c| c.case_id == id)
}

pub const PLAYABLE_IDS: [&str; 15] = [
    "NWR-001", "NWR-048", "NWR-002", "NWR-019", "NWR-013", "NWR-042", "NWR-071", "NWR-025",
    "NWR-033", "NWR-044", "NWR-035", "NWR-015", "NWR-038", "NWR-050", "NWR-040",
];
