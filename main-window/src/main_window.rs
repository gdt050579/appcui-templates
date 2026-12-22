use appcui::prelude::*;

#[MainWindow(events = ButtonEvents + CommandBarEvents, commands = [About, Quit])]
pub struct MainWin {
    name: Handle<TextField>,
    greeting: Handle<Label>,
}

impl MainWin {
    pub fn new() -> Self {
        let mut win = Self {
            base: MainWindow::new(),
            name: Handle::None,
            greeting: Handle::None,
        };
        win.add(label!("'Your name:',l:2,t:1,w:10,h:1"));
        win.add(button!("'&Greet',l:13,t:3,w:12"));
        win.greeting = win.add(label!("'',l:2,t:6,r:2,h:1"));
        // Added last, so it has the focus when the application starts.
        win.name = win.add(textfield!("l:13,t:1,r:2,h:1"));
        win
    }
}

impl ButtonEvents for MainWin {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        let name = self
            .control(self.name)
            .map(|c| c.text().to_string())
            .unwrap_or_default();
        let text = greeting(&name);
        let h = self.greeting;
        if let Some(label) = self.control_mut(h) {
            label.set_caption(&text);
        }
        EventProcessStatus::Processed
    }
}

impl CommandBarEvents for MainWin {
    fn on_update_commandbar(&self, commandbar: &mut CommandBar) {
        commandbar.set(key!("F1"), "About", mainwin::Commands::About);
        commandbar.set(key!("F10"), "Quit", mainwin::Commands::Quit);
    }

    fn on_event(&mut self, command: mainwin::Commands) {
        match command {
            mainwin::Commands::About => dialogs::message("About", "{{project-name}}"),
            mainwin::Commands::Quit => App::close(),
        }
    }
}

/// Logic kept out of the event handlers can be tested without a terminal.
fn greeting(name: &str) -> String {
    match name.trim() {
        "" => "Hello, stranger!".to_string(),
        name => format!("Hello, {name}!"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_by_name() {
        assert_eq!(greeting(" Ana "), "Hello, Ana!");
        assert_eq!(greeting(""), "Hello, stranger!");
    }

    /// Runs the real UI on a simulated 60x12 terminal.
    /// `cargo test -- --nocapture` shows each painted screen and its hash.
    /// Add `Screen.Assert(<hash>)` to the script once a screen looks right.
    #[test]
    fn ui_greets_on_button_press() {
        let script = "
            Screen.Paint('start')
            Keyboard.TypeText('Ana')
            Mouse.Click(15,3,left)
            Screen.Paint('greeted')
        ";
        App::main_window(MainWin::new)
            .size(Size::new(60, 12))
            .command_bar()
            .debug_script(script)
            .run()
            .unwrap();
    }
}
