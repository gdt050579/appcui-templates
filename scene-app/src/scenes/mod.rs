pub mod play;
pub mod title;

use appcui::prelude::*;

/// Every variant must be registered with `.scene(...)` in `main.rs`.
#[derive(SceneType, Copy, Clone)]
pub enum Screens {
    Title,
    Play,
}
