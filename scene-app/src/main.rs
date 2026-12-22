mod common;
mod scenes;
#[cfg(test)]
mod tests;

use appcui::prelude::*;
use common::{GameData, Screens};
use scenes::{Play, Title};

fn app() -> SceneAppBuilder<GameData, Screens> {
    App::scene_app(GameData::default())
        .title("{{project-name}}")
        .clear_char(Some(char!("' ',white,black")))
        .scene(Screens::Title, Title)
        .scene(Screens::Play, Play::new())
        .start_scene(Screens::Title)
}

fn main() -> Result<(), appcui::system::Error> {
    app().fps(30).run()
}
