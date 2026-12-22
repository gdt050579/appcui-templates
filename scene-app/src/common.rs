use appcui::prelude::*;

// The scenes of the application.
// Every variant must be registered with `.scene(...)` in `main.rs`.
#[derive(SceneType, Copy, Clone)]
pub enum Screens {
    Title,
    Play,
}

/// Everything the scenes share: score, settings, save data.
#[derive(SharedData, Default)]
pub struct GameData {
    pub steps: u32,
}

/// The context every scene callback receives.
pub type Ctx = Context<GameData, Screens>;
