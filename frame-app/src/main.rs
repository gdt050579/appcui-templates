#[cfg(test)]
mod tests;

use appcui::prelude::*;

#[derive(Default)]
struct MyApp {
    frame: u32,
    paused: bool,
}

impl FrameApp for MyApp {
    fn on_update(&mut self, _ticks: u64) {
        // Called once per frame, before `on_paint`. Use it for animations.
        if !self.paused {
            self.frame += 1;
        }
    }

    fn on_key_event(&mut self, key: Key, _: char) {
        if key.value() == key!("Space") {
            self.paused = !self.paused;
        }
    }

    fn on_paint(&self, surface: &mut Surface) {
        surface.write_string(2, 1, "{{project-name}}", charattr!("yellow"), false);
        surface.write_string(2, 3, "Space: pause   Esc: quit", charattr!("white"), false);

        // A character that moves one cell per frame and wraps around.
        let x = self.frame % surface.size().width.max(1);
        surface.write_char(x as i32, 5, char!("@,green,black"));
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::frame_app(MyApp::default())
        .title("{{project-name}}")
        .fps(30)
        .run()
}
