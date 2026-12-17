use cpui::{App, Options, Ui};
mod guides;
use guides::counter::Counter;

#[derive(Default)]
struct MyApp{
    counter: Counter,
}

impl App for MyApp {
    fn ui(&mut self, ui: &mut Ui<'_>){
        self.counter.counter(ui);
    }
}

fn main() -> Result<(), cpui::Error> {
    cpui::run(Options::default(), MyApp::default())
}
