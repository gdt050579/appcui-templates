mod main_window;

use appcui::prelude::*;
use main_window::MainWin;

fn main() -> Result<(), appcui::system::Error> {
    App::main_window(MainWin::new)
        .title("{{project-name}}")
        .command_bar()
        .run()
}
