use appcui::prelude::*;

#[Window(events = ButtonEvents)]
pub struct CounterWindow {
    value: u32,
    label: Handle<Label>,
}

impl CounterWindow {
    pub fn new(title: &str) -> Self {
        let mut win = Self {
            base: Window::new(title, layout!("a:c,w:32,h:8"), window::Flags::Sizeable),
            value: 0,
            label: Handle::None,
        };
        win.label = win.add(label!("'Count: 0',a:t,w:10,h:1"));
        win.add(button!("'&Increment',x:50%,y:100%,w:14,p:b"));
        win
    }
}

impl ButtonEvents for CounterWindow {
    fn on_pressed(&mut self, _: Handle<Button>) -> EventProcessStatus {
        self.value += 1;
        let text = format!("Count: {}", self.value);
        let h = self.label;
        if let Some(label) = self.control_mut(h) {
            label.set_caption(&text);
        }
        EventProcessStatus::Processed
    }
}
