use super::*;

/// Runs the application on a simulated 50x10 terminal.
/// `cargo test -- --nocapture` shows each painted screen and its hash.
/// Add `Screen.Assert(<hash>)` to the script once a screen looks right.
#[test]
fn chooses_an_item() {
    let script = "
        Screen.Paint('start')
        Keyboard.Press(Down)
        Keyboard.Press(Enter)
        Screen.Paint('second item chosen')
    ";
    App::input_app(MyApp::default())
        .size(Size::new(50, 10))
        .debug_script(script)
        .run()
        .unwrap();
}
