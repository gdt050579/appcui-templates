use crate::counter_window::CounterWindow;
use appcui::prelude::*;
use appcui::ui::appbar::*;

#[Desktop(events = [MenuEvents, DesktopEvents, AppBarEvents], commands = [New, About, Exit, Cascade, Grid])]
pub struct AppDesktop {
    menu_file: Handle<MenuButton>,
    menu_windows: Handle<MenuButton>,
    count: u32,
}

impl AppDesktop {
    pub fn new() -> Self {
        Self {
            base: Desktop::new(),
            menu_file: Handle::None,
            menu_windows: Handle::None,
            count: 0,
        }
    }

    fn open_window(&mut self) {
        self.count += 1;
        let title = format!("Counter {}", self.count);
        self.add_window(CounterWindow::new(&title));
    }
}

impl DesktopEvents for AppDesktop {
    fn on_start(&mut self) {
        self.menu_file = self.appbar().add(MenuButton::new(
            "&File",
            menu!(
                "class: AppDesktop, items:[
                {'&New window', cmd: New},
                {'&About', cmd: About},
                {---},
                {'E&xit', cmd: Exit}
            ]"
            ),
            0,
            Side::Left,
        ));
        self.menu_windows = self.appbar().add(MenuButton::new(
            "&Windows",
            menu!(
                "class: AppDesktop, items:[
                {'&Cascade', cmd: Cascade},
                {'&Grid', cmd: Grid}
            ]"
            ),
            0,
            Side::Left,
        ));
        self.open_window();
    }
}

impl AppBarEvents for AppDesktop {
    fn on_update(&self, appbar: &mut AppBar) {
        appbar.show(self.menu_file);
        appbar.show(self.menu_windows);
    }
}

impl MenuEvents for AppDesktop {
    fn on_command(
        &mut self,
        _: Handle<Menu>,
        _: Handle<menu::Command>,
        command: appdesktop::Commands,
    ) {
        match command {
            appdesktop::Commands::New => self.open_window(),
            appdesktop::Commands::About => dialogs::message("About", "{{project-name}}"),
            appdesktop::Commands::Exit => self.close(),
            appdesktop::Commands::Cascade => {
                self.arrange_windows(desktop::ArrangeWindowsMethod::Cascade)
            }
            appdesktop::Commands::Grid => self.arrange_windows(desktop::ArrangeWindowsMethod::Grid),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the real UI on a simulated 60x15 terminal.
    /// `cargo test -- --nocapture` shows each painted screen and its hash.
    /// Add `Screen.Assert(<hash>)` to the script once a screen looks right.
    #[test]
    fn counter_window_counts() {
        let script = "
            Screen.Paint('start')
            Keyboard.Press(Enter)
            Screen.Paint('incremented')
        ";
        App::new()
            .size(Size::new(60, 15))
            .desktop(AppDesktop::new())
            .app_bar()
            .debug_script(script)
            .run()
            .unwrap();
    }
}
