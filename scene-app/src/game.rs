use appcui::prelude::*;

/// Everything the scenes share: score, settings, save data.
#[derive(SharedData, Default)]
pub struct GameData {
    pub steps: u32,
}
