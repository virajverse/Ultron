//! ULTRON Pure Cognitive Kernel (`#![no_std]`, zero external dependencies).
//!
//! Fixed cognitive laws ("dhancha") implementing `E:\ULTRON\docs\00..05`.
//! All learned beliefs, memories, causal principles, goals, and identity live
//! strictly as plastic event-sourced state inside the kernel.

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod analogy;
pub mod attention;
pub mod autolearn;
pub mod bootstrap;
pub mod concepts;
pub mod consciousness;
pub mod decision;
pub mod dialogue;
pub mod experiments;
pub mod goals;
pub mod kernel;
pub mod knowledge;
pub mod language;
pub mod learning;
pub mod lexicon;
pub mod maintenance;
pub mod math_depth;
pub mod meaning;
pub mod memory;
pub mod metacognition;
pub mod mind;
pub mod prediction;
pub mod scm;
pub mod self_evolve;
pub mod self_identity;
pub mod skills;
pub mod spatial;
pub mod tom;
pub mod value;
pub mod vision_track;
pub mod world;

pub use bootstrap::InnatePriors;
pub use kernel::{BrainKernel, StepOutput};
pub use world::{SingleWorld, WorldEntity, WorldRelation, WorldSnapshot};
