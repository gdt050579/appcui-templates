mod counter_window;
mod desktop;

use appcui::prelude::*;
use desktop::AppDesktop;

fn main() -> Result<(), appcui::system::Error> {
    App::new()
        .title("{{project-name}}")
        .desktop(AppDesktop::new())
        .app_bar()
        .run()
}
