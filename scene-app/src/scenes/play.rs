use super::Screens;
use crate::game::GameData;
use appcui::prelude::*;

pub struct Play {
    x: i32,
    y: i32,
}

impl Play {
    pub fn new() -> Self {
        Self { x: 5, y: 5 }
    }
}

impl Scene<GameData, Screens> for Play {
    fn on_key_pressed(&mut self, ctx: &mut Context<GameData, Screens>, key: Key, _: char) {
        let (dx, dy) = match key.value() {
            key!("Left") => (-1, 0),
            key!("Right") => (1, 0),
            key!("Up") => (0, -1),
            key!("Down") => (0, 1),
            key!("Backspace") => return ctx.goto_scene(Screens::Title),
            _ => return,
        };
        let size = ctx.scene_size();
        self.x = (self.x + dx).clamp(0, size.width as i32 - 1);
        self.y = (self.y + dy).clamp(1, size.height as i32 - 1);
        ctx.data_mut().steps += 1;
    }

    fn on_paint(&self, ctx: &Context<GameData, Screens>, surface: &mut Surface) {
        let status = format!("Steps: {}  Arrows: move  Bksp: title", ctx.data().steps);
        surface.write_string(0, 0, &status, charattr!("gray"), false);
        surface.write_char(self.x, self.y, char!("@,yellow,black"));
    }
}
