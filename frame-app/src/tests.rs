use super::*;

/// Runs the application on a simulated 40x8 terminal. One tick is one frame.
/// `cargo test -- --nocapture` shows each painted screen and its hash.
/// Add `Screen.Assert(<hash>)` to the script once a screen looks right.
#[test]
fn moves_until_paused() {
    let script = "
        Screen.Paint('start')
        Timer.Tick(10)
        Screen.Paint('after 10 frames')
        Keyboard.Press(Space)
        Timer.Tick(10)
        Screen.Paint('paused, same position')
    ";
    App::frame_app(MyApp::default())
        .size(Size::new(40, 8))
        .debug_script(script)
        .run()
        .unwrap();
}
