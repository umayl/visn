//! VISN: views written in ISN's own syntax.
//!
//! A view is an ordinary ISN stream whose block keys are visual (README XI.B). VISN adds a
//! vocabulary, not syntax: it reads a view through `isn::api`, as any host reads any stream, and
//! turns the reading into a scene that a renderer draws without knowing ISN (docs/scene.md).

mod family;
pub mod fill;
pub mod scene;
mod span;
mod streams;
pub mod vocabulary;

pub use scene::{
    Member, Prop, Reason, Request, SCENE_VERSION, Scene, SceneMark, SceneStream, Spread, scene,
};
pub use vocabulary::{Dimension, Key, Mark};

/// The built-in views, as ISN source: a request sends one as its `view`, and every other view
/// starts as a copy of one of them.
pub mod views {
    /// Lanes: each stream on its own row along the axis, read as `lane(f, row, at)`.
    pub const LANES: &str = include_str!("../views/lanes.isn");
    /// Orbit: the axis bent into a circle, read as `orbit(f, at)`.
    pub const ORBIT: &str = include_str!("../views/orbit.isn");
}

/// Runs the Rust example of docs/scene.md as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../docs/scene.md")]
pub struct SceneDoc;
