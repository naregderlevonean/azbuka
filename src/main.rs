mod app;
mod schemes;
mod about;

use adw::prelude::*;
use adw::Application;

fn main() {
    let application = Application::builder()
        .application_id("com.github.naregderlevonean.Azbuka")
        .build();

    application.connect_activate(app::build_ui);
    application.run();
}
