//! VISN: views written in ISN's own syntax.
//!
//! A view is an ordinary ISN stream whose block keys are visual (README XI.B). VISN adds a
//! vocabulary, not syntax: it reads a view through `isn::api`, as any host reads any stream, and
//! turns the reading into a scene that a renderer draws without knowing ISN (docs/scene.md).

mod family;
pub mod fill;
pub mod scene;
mod span;
pub mod vocabulary;

pub use scene::{Member, Prop, Request, SCENE_VERSION, Scene, SceneMark, Spread, scene};
pub use vocabulary::{Dimension, Key, Mark};

/// Runs the Rust example of docs/scene.md as a doctest.
#[cfg(doctest)]
#[doc = include_str!("../docs/scene.md")]
pub struct SceneDoc;
