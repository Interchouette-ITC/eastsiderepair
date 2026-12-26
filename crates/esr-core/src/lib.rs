//! EastSideRepair core: pure game logic and course content.

pub mod board;
pub mod content;
pub mod game;
pub mod i18n;
pub mod nwr;
pub mod ohm;
pub mod progress;

pub use board::{board_by_id, catalog as gpu_catalog, GpuBoard, Part, PartKind, Side};
pub use content::{lesson_by_id, lessons, Lesson, QcmItem, TdItem};
pub use game::{case_by_id, cases, Fault, MeterMode, RepairCase, Session, Tool};
pub use i18n::{t, Lang, Text};
pub use nwr::{catalog as nwr_catalog, NwrCase, PLAYABLE_IDS};
pub use ohm::{parallel, series, solve_ohm, OhmError, OhmSolution, OhmTriple};
pub use progress::{case_unlocked, lesson_unlocked, Progress};

pub const APP_NAME: &str = "EastSideRepair";
pub const BRAND: &str = "Interchouette";
pub const BRAND_SHORT: &str = "ITC";
