use crate::about::show_about;
use crate::schemes::SCHEMES;
use adw::prelude::*;
use adw::{Application, ApplicationWindow, HeaderBar};
use glib::clone;
use gtk::{
    gio, Box as GtkBox, Button, DropDown, Label, MenuButton, Orientation, ScrolledWindow,
    StringList, TextView, WrapMode,
};
use std::cell::RefCell;
use std::rc::Rc;

pub fn build_ui(application: &Application) {
let provider = gtk::CssProvider::new();
    provider.load_from_data("
        textview, textview > text {
            background-color: transparent;
            background-image: none;
        }

        scrolledwindow {
            background-color: transparent;
            border: none;
            box-shadow: none;
        }

        .card textview {
            box-shadow: none;
            border: none;
        }
        
        textview:focus-within {
            outl;
        }
    ");

    if let Some(display) = gtk::gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let window = ApplicationWindow::builder()
        .application(application)
        .title("Azbuka")
        .default_width(900)
        .default_height(600)
        .icon_name("com.github.naregderlevonean.Azbuka")
        .build();

    let header_bar = HeaderBar::new();
    header_bar.add_css_class("flat");

    let menu_button = MenuButton::builder().icon_name("open-menu-symbolic").build();
    let menu_model = gio::Menu::new();
    menu_model.append(Some("About Azbuka"), Some("app.about"));
    menu_button.set_menu_model(Some(&menu_model));
    header_bar.pack_end(&menu_button);

    let action_about = gio::SimpleAction::new("about", None);
    action_about.connect_activate(clone!(@strong window => move |_, _| {
        show_about(&window);
    }));
    application.add_action(&action_about);

    let root_box = GtkBox::new(Orientation::Vertical, 0);
    root_box.append(&header_bar);

    let content_container = GtkBox::builder()
        .orientation(Orientation::Horizontal)
        .homogeneous(true)
        .spacing(12)
        .vexpand(true)
        .margin_top(12)
        .margin_bottom(12)
        .margin_start(12)
        .margin_end(12)
        .build();

    let left_card = GtkBox::new(Orientation::Vertical, 0);
    left_card.add_css_class("card");

    let input_scrolled = ScrolledWindow::builder()
        .vexpand(true)
        .build();
    let input_view = TextView::builder()
        .wrap_mode(WrapMode::WordChar)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(8)
        .margin_end(8)
        .build();
    input_scrolled.set_child(Some(&input_view));

    let input_controls = GtkBox::new(Orientation::Horizontal, 8);
    input_controls.set_margin_start(8);
    input_controls.set_margin_end(8);
    input_controls.set_margin_bottom(8);

    let paste_button = Button::builder().icon_name("edit-paste-symbolic").build();
    paste_button.add_css_class("flat");
    
    let char_count = Label::builder().label("0 ch.").build();
    char_count.add_css_class("dim-label"); 
    
    let input_spacer = GtkBox::builder().hexpand(true).build();
    
    input_controls.append(&paste_button);
    input_controls.append(&input_spacer);
    input_controls.append(&char_count);

    left_card.append(&input_scrolled);
    left_card.append(&input_controls);

    let right_card = GtkBox::new(Orientation::Vertical, 0);
    right_card.add_css_class("card");

    let output_scrolled = ScrolledWindow::builder()
        .vexpand(true)
        .build();
    let output_view = TextView::builder()
        .wrap_mode(WrapMode::WordChar)
        .editable(false)
        .margin_top(8)
        .margin_bottom(8)
        .margin_start(8)
        .margin_end(8)
        .build();
    output_scrolled.set_child(Some(&output_view));

    let output_controls = GtkBox::new(Orientation::Horizontal, 8);
    output_controls.set_margin_start(8);
    output_controls.set_margin_end(8);
    output_controls.set_margin_bottom(8);

    let scheme_names: Vec<&str> = SCHEMES.iter().map(|(name, _)| *name).collect();
    let scheme_list = StringList::new(&scheme_names);
    let scheme_dropdown = DropDown::builder()
        .model(&scheme_list)
        .hexpand(true)
        .build();
    scheme_dropdown.add_css_class("flat");

    let copy_button = Button::builder().icon_name("edit-copy-symbolic").build();
    copy_button.add_css_class("flat");

    output_controls.append(&scheme_dropdown);
    output_controls.append(&copy_button);

    right_card.append(&output_scrolled);
    right_card.append(&output_controls);

    content_container.append(&left_card);
    content_container.append(&right_card);
    root_box.append(&content_container);

    window.set_content(Some(&root_box));

    let active_engine = Rc::new(RefCell::new(SCHEMES[0].1.init()));

    let update_output = clone!(@strong input_view, @strong output_view, @strong char_count, @strong active_engine => move || {
        let buffer = input_view.buffer();
        let (start, end) = buffer.bounds();
        let text = buffer.text(&start, &end, false).to_string();
        let result = active_engine.borrow_mut().process(&text);
        char_count.set_text(&format!("{} ch.", text.chars().count()));
        output_view.buffer().set_text(&result);
    });

    scheme_dropdown.connect_selected_notify(clone!(@strong active_engine, @strong update_output => move |dropdown| {
        if let Some((_, scheme)) = SCHEMES.get(dropdown.selected() as usize) {
            *active_engine.borrow_mut() = scheme.init();
            update_output();
        }
    }));

    input_view.buffer().connect_changed(clone!(@strong update_output => move |_| update_output()));

    paste_button.connect_clicked(clone!(@strong window, @strong input_view => move |_| {
        window.clipboard().read_text_async(None::<&gio::Cancellable>, clone!(@strong input_view => move |res| {
            if let Ok(Some(text)) = res { input_view.buffer().set_text(&text); }
        }));
    }));

    copy_button.connect_clicked(clone!(@strong window, @strong output_view => move |_| {
        let buffer = output_view.buffer();
        let (start, end) = buffer.bounds();
        window.clipboard().set_text(&buffer.text(&start, &end, false));
    }));

    window.present();
}
