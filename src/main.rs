use cpui::{App, Options, Ui};
mod guides;
use guides::counter::Counter;
use guides::incremental::Incremental;

#[derive(Default)]
struct MyApp{
    counter: Counter,
    incremental: Incremental,
}

impl App for MyApp {
    fn ui(&mut self, ui: &mut Ui<'_>){
        self.counter.counter(ui);
        self.incremental.incremental(ui);
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::default(), MyApp::default())
}
