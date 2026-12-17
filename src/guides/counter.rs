use cpui::{Style, Ui};

#[derive(Default)]
pub struct Counter {
    count: u32,
}

impl Counter {
    pub fn counter(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(24).gap(12)).children(|ui| {
            ui.heading(format_args!("Count: {}", self.count));
            if ui.button("Click me").clicked() {
                self.count += 1;
            }
        });
    }
}
