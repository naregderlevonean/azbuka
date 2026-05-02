use adw::prelude::*;

pub fn show_about(parent: &adw::ApplicationWindow) {
    let about = adw::AboutWindow::builder()
        .transient_for(parent)
        .modal(true)
        .application_name("Azbuka")
        .version("0.1.0")
        .developer_name("Nareg der Levonean")
        .license_type(gtk::License::Gpl30)
        .website("https://github.com/naregderlevonean/cranberry")
        .issue_url("https://github.com/naregderlevonean/cranberry/issues")
        .comments("A versatile Russian Cyrillic transliteration tool.")
        .application_icon("com.github.naregderlevonean.Azbuka")
        .build();

    about.present();
}
