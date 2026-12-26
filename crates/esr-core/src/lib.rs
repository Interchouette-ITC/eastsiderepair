//! EastSideRepair core: content loading, lessons, progress, lab, and the repair game.

pub mod circuit;
pub mod content;
pub mod game;
pub mod i18n;
pub mod lesson;
pub mod progress;

pub use circuit::{MultimeterMode, MultimeterReading, OhmCircuit};
pub use content::{load_bundled, Catalog, LoadError};
pub use game::{Action, ActionResult, CaseOutcome, GameSession, ProbeMode, RepairCase, Tool};
pub use i18n::{L10n, Lang};
pub use lesson::{Exercise, ExerciseKind, Lesson, QcmQuestion, Section, Track};
pub use progress::{Achievement, Progress};

include!(concat!(env!("OUT_DIR"), "/bundled_content.rs"));
