mod game;
mod scenes;

use appcui::prelude::*;
use game::GameData;
use scenes::{play::Play, title::Title, Screens};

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

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the game on a simulated 40x12 terminal. One tick is one frame.
    /// `cargo test -- --nocapture` shows each painted screen and its hash.
    /// Add `Screen.Assert(<hash>)` to the script once a screen looks right.
    #[test]
    fn title_starts_the_game() {
        let script = "
            Screen.Paint('title')
            Keyboard.Press(Enter)
            Keyboard.Press(Right,3)
            Timer.Tick(1)
            Screen.Paint('playing')
        ";
        app()
            .size(Size::new(40, 12))
            .debug_script(script)
            .run()
            .unwrap();
    }
}
