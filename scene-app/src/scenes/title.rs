use crate::common::{Ctx, GameData, Screens};
use appcui::prelude::*;

pub struct Title;

impl Scene<GameData, Screens> for Title {
    fn on_update(&mut self, _ctx: &mut Ctx, _ticks: u64) {
        // Called once per frame, before `on_paint`. Use it for animations.
    }

    fn on_key_pressed(&mut self, ctx: &mut Ctx, key: Key, _: char) {
        if key.value() == key!("Enter") {
            ctx.goto_scene(Screens::Play);
        }
    }

    fn on_paint(&self, _: &Ctx, surface: &mut Surface) {
        surface.write_string(2, 1, "{{project-name}}", charattr!("yellow"), false);
        surface.write_string(2, 3, "Enter: play   Esc: quit", charattr!("white"), false);
    }
}
