//! Arranger's document, command, persistence and rendering kernel.
//! Frontends share `Service`; no window dependency is required here.
pub mod cdr;
pub mod clip;
pub mod command;
pub mod engine;
pub mod error;
mod marking;
pub mod model;
pub mod native;
pub mod paint;
pub mod path;
mod pdf;
pub mod render;
pub mod resource;
pub mod save_check;
pub mod schema;
pub mod text;

pub use clip::Clip;
pub use command::{Command, Operation, Request, Response};
pub use engine::{Service, Snapshot};
pub use error::{Error, Result};
pub use model::{
    Document, FixedStrokeNib, Geometry, ImageFit, LineCap, LineJoin, Object, Page, Resource, Style, WORKSPACE_PAGE,
};
pub use path::{BooleanOp, FillRule, PathElement};
pub use text::{TextAlign, TextAnchor, TextLayoutOptions, TextMode, TextOnPath};
