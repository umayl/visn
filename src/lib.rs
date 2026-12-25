//! VISN: views written in ISN's own syntax.
//!
//! A view is an ordinary ISN stream whose block keys are visual (README XI.B). VISN adds a
//! vocabulary, not syntax: it reads a view through `isn::api`, as any host reads any stream, and
//! turns the reading into a scene that a renderer draws without knowing ISN (docs/scene.md).

pub mod vocabulary;
