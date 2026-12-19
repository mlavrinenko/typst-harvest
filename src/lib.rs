//! Labelled-metadata-marker harvesting over an eval-only Typst World.
//!
//! A thin layer on the [`typst_world`] crate, which owns the eval-only
//! [`typst::World`] and the Typst-free [`HVal`] value tree. This crate adds the
//! harvesting step: it evaluates a `.typ` file with [`typst_eval::eval`] (never
//! layout or render) and collects the `metadata()` markers it emits, projected
//! to the [`HVal`] tree. [`Harvest::today_was_read`] lets callers skip storing
//! clock-dependent results in a persistent cache.
//!
//! ```no_run
//! use typst_harvest::{HarvestWorld, harvest};
//! # fn run() -> Result<(), typst_harvest::HarvestError> {
//! let world = HarvestWorld::new(std::path::Path::new("task.typ"))?;
//! let result = harvest(&world)?;
//! for marker in result.with_marker("mindtape.task") {
//!     println!("{:?}", marker.value);
//! }
//! # Ok(())
//! # }
//! ```
//!
//! The `batch` feature (default-on) adds [`batch_harvest`]: evaluate many
//! files in parallel across cores, optionally sharing a
//! [`typst_world::SourceSnapshot`] so a common imported prelude is parsed
//! once. See its docs for the full shape.

#[cfg(feature = "batch")]
mod batch;
mod harvest;

#[cfg(feature = "batch")]
pub use batch::batch_harvest;
pub use harvest::{Harvest, Marker, harvest};
pub use typst_world::{
    Diagnostic, EvalError, HVal, Hint, Location, Severity, SourceSnapshot, TracePoint,
    World as HarvestWorld, convert, find_project_root, format_date,
};

/// Errors raised while harvesting a Typst file.
#[derive(Debug, thiserror::Error)]
pub enum HarvestError {
    /// The source file could not be read.
    #[error("file error: {0}")]
    File(String),

    /// Typst evaluation failed. Displays as Typst's message alone; render
    /// severity, hints and locations from the [`EvalError`].
    #[error("{error}")]
    Eval {
        /// The errors that stopped evaluation, resolved to source locations.
        error: EvalError,
        /// Warnings Typst raised before it stopped, in the order it raised
        /// them.
        warnings: Vec<Diagnostic>,
    },

    /// The world could not be constructed or queried.
    #[error("{0}")]
    World(String),
}

impl From<typst_world::WorldError> for HarvestError {
    fn from(err: typst_world::WorldError) -> Self {
        match err {
            typst_world::WorldError::File(msg) => Self::File(msg),
            typst_world::WorldError::Eval(error) => Self::Eval {
                error,
                warnings: Vec::new(),
            },
            typst_world::WorldError::World(msg) => Self::World(msg),
        }
    }
}
