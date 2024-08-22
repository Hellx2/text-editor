use std::rc::Rc;

use gtk::{
    gdk::{Key, ModifierType},
    gio::{ApplicationFlags, Cancellable},
    prelude::{
        ApplicationExt, ApplicationExtManual, BoxExt, Cast, FileExt, FileExtManual, GtkWindowExt,
        ListModelExtManual, TextBufferExt, TextViewExt, WidgetExt,
    },
    Application, EventControllerKey, HeaderBar, Label, ListBox, ListBoxRow, TextBuffer, TextView,
    STYLE_PROVIDER_PRIORITY_APPLICATION,
};

const APP_ID: &str = "org.oreonproject.TextEditor";

fn main() -> gtk::glib::ExitCode {
    let app = Application::builder()
        .flags(ApplicationFlags::HANDLES_OPEN)
        .application_id(APP_ID)
        .build();

    app.connect_open(on_open);
    app.connect_activate(on_activate);
    app.connect_startup(on_startup);

    app.run()
}

fn on_activate(app: &Application) {
    create_window(app, "Unknown".to_owned(), "Hello, world!".to_owned());
}

fn on_startup(_: &Application) {
    let provider = gtk::CssProvider::new();

    provider.load_from_data(include_str!("style.css"));

    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("Failed to get default display."),
        &provider,
        STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn on_open(app: &Application, files: &[gtk::gio::File], _: &str) {
    create_window(
        app,
        match match match files.first() {
            Some(a) => a,
            None => return,
        }
        .path()
        {
            Some(a) => a,
            None => return,
        }
        .to_str()
        {
            Some(a) => a,
            None => return,
        }
        .to_string(),
        String::from_utf8(
            match files.first() {
                Some(a) => a,
                None => return,
            }
            .load_contents(<Option<&Cancellable>>::None)
            .expect("Failed to load contents.")
            .0
            .to_vec(),
        )
        .expect("Failed to convert to UTF-8"),
    );
}

fn create_window(app: &Application, filename: String, contents: String) {
    let window = gtk::ApplicationWindow::builder()
        .application(app)
        .default_width(640)
        .default_height(640)
        .build();

    let title = Rc::new(Label::new(Some(filename.as_str())));
    let header = HeaderBar::builder().title_widget(&(*title)).build();

    window.set_titlebar(Some(&header));

    let main_box = gtk::Box::builder()
        .css_classes(["main-box"])
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .vexpand(true)
        .build();

    let buffer = TextBuffer::builder()
        .text(contents)
        .enable_undo(true)
        .build();

    let view = TextView::builder()
        .buffer(&buffer)
        .css_classes(["text-view"])
        .hexpand(true)
        .vexpand(true)
        .editable(true)
        .build();

    let side = ListBox::builder()
        .css_classes(["side"])
        .selection_mode(gtk::SelectionMode::None)
        .build();

    view.set_gutter(gtk::TextWindowType::Left, Some(&side));

    for i in 0..buffer.line_count() {
        side.append(&Label::new(Some((i + 1).to_string().as_str())));
    }

    main_box.append(&view);

    {
        let filename = filename.clone();
        let title = Rc::clone(&title);

        buffer.connect_changed(move |x| {
            title.set_text((filename.to_owned() + "*").as_str());
            let mut vec = vec![];
            side.observe_children()
                .iter::<gtk::glib::Object>()
                .for_each(|a| {
                    vec.push(
                        a.expect("Failed to get child.")
                            .downcast::<ListBoxRow>()
                            .expect("Failed to downcast to ListBoxRow."),
                    )
                });

            for i in vec {
                side.remove(&i);
            }

            for i in 0..x.line_count() {
                side.append(&Label::new(Some((i + 1).to_string().as_str())));
            }
        });
    }

    let eck = EventControllerKey::new();
    eck.connect_key_pressed(move |_, key, _, mo| {
        if mo.contains(ModifierType::CONTROL_MASK) {
            match key {
                Key::s => {
                    title.set_text((filename.to_owned()).as_str());
                    std::fs::write(
                        filename.clone(),
                        buffer.text(&buffer.start_iter(), &buffer.end_iter(), false),
                    )
                    .expect("Failed to write to file!");
                    gtk::glib::Propagation::Stop
                }
                _ => gtk::glib::Propagation::Proceed,
            }
        } else {
            gtk::glib::Propagation::Proceed
        }
    });

    view.add_controller(eck);

    window.set_child(Some(&main_box));
    window.present();
}
