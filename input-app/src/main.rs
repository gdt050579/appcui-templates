#[cfg(test)]
mod tests;

use appcui::prelude::*;

const ITEMS: [&str; 3] = ["First", "Second", "Third"];

#[derive(Default)]
struct MyApp {
    current: usize,
    chosen: Option<usize>,
}

impl InputApp for MyApp {
    // Return `Processed` to repaint the screen, or `Ignored` if nothing changed.
    fn on_key_event(&mut self, key: Key, _: char) -> EventProcessStatus {
        match key.value() {
            key!("Up") => self.current = self.current.saturating_sub(1),
            key!("Down") => self.current = (self.current + 1).min(ITEMS.len() - 1),
            key!("Enter") => self.chosen = Some(self.current),
            _ => return EventProcessStatus::Ignored,
        }
        EventProcessStatus::Processed
    }

    fn on_paint(&self, surface: &mut Surface) {
        surface.write_string(2, 1, "{{project-name}}", charattr!("yellow"), false);
        let help = "Up/Down: move   Enter: choose   Esc: quit";
        surface.write_string(2, 2, help, charattr!("gray"), false);

        for (index, item) in ITEMS.iter().enumerate() {
            let (text, attr) = if index == self.current {
                (format!("> {item}"), charattr!("black,white"))
            } else {
                (format!("  {item}"), charattr!("white"))
            };
            surface.write_string(2, 4 + index as i32, &text, attr, false);
        }

        if let Some(index) = self.chosen {
            let text = format!("You chose: {}", ITEMS[index]);
            surface.write_string(2, 8, &text, charattr!("green"), false);
        }
    }
}

fn main() -> Result<(), appcui::system::Error> {
    App::input_app(MyApp::default())
        .title("{{project-name}}")
        .run()
}
