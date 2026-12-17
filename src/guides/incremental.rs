use cpui::{Style, Ui};
#[derive(Default)]
pub struct Incremental {
    count: i32,
}

impl Incremental {
    pub fn incremental(&mut self, ui: &mut Ui<'_>) {
        ui.container(Style::column().p(24).gap(12)).children(|ui| {
            ui.heading(format_args!("Count: {}", self.count));
            if ui.button("Increase").clicked(){
                self.count += 1;
            }
            if ui.button("Decrease").clicked(){
                self.count -= 1;
            }
        });
    }
}
