# AppCUI templates

Starter projects for [AppCUI-rs](https://github.com/gdt050579/AppCUI-rs), for use with
[cargo-generate](https://github.com/cargo-generate/cargo-generate).

```bash
cargo install cargo-generate
cargo generate gdt050579/appcui-templates              # pick from a list
cargo generate gdt050579/appcui-templates main-window  # or name one
```

| Template       | Starts with             | Good for                                  |
| -------------- | ----------------------- | ----------------------------------------- |
| `main-window`  | `App::main_window(...)` | One full-screen tool, with a command bar  |
| `multi-window` | `App::new()`            | A desktop with menus and several windows  |
| `frame-app`    | `App::frame_app(...)`   | Animations and simple one-screen games    |
| `input-app`    | `App::input_app(...)`   | Editors and menus that redraw on input    |
| `scene-app`    | `App::scene_app(...)`   | Games and tools with several screens      |
