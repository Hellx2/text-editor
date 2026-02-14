use gtk::{
    gdk::Key,
    gio::Cancellable,
    glib::Propagation,
    prelude::{
        ApplicationExt, ApplicationExtManual, BoxExt, Cast, DialogExt, FileChooserExt, FileExt,
        FileExtManual, GtkWindowExt, ListModelExtManual, TextBufferExt, TextViewExt, WidgetExt,
    },
    Application, FileChooserDialog, Label, ResponseType, Window,
};
use std::{rc::Rc, sync::Mutex};

const APP_ID: &str = "org.oreonproject.TextEditor";

fn main() -> gtk::glib::ExitCode {
    let app = Application::builder()
        .flags(gtk::gio::ApplicationFlags::HANDLES_OPEN)
        .application_id(APP_ID)
        .build();

    app.connect_open(on_open);
    app.connect_activate(on_activate);
    app.connect_startup(on_startup);

    app.run()
}

fn on_activate(app: &Application) {
    create_window(
        Some(app),
        Rc::new(Mutex::new("Unknown".to_owned())),
        "".to_owned(),
    );
}

fn on_startup(_: &Application) {
    let provider = gtk::CssProvider::new();
    provider.load_from_data(include_str!("style.css"));

    gtk::style_context_add_provider_for_display(
        &gtk::gdk::Display::default().expect("Failed to get default display."),
        &provider,
        gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn on_open(app: &Application, files: &[gtk::gio::File], _: &str) {
    || -> Option<String> {
        for i in files {
            create_window(
                Some(app),
                Rc::new(Mutex::new(files.first()?.path()?.to_str()?.to_string())),
                String::from_utf8(
                    i.load_contents(None::<&Cancellable>)
                        .expect("Failed to load contents.")
                        .0
                        .to_vec(),
                )
                .expect("Failed to convert to UTF-8"),
            );
        }
        None
    }();
}

fn create_window(app: Option<&Application>, filename: Rc<Mutex<String>>, contents: String) {
    let window = Rc::new(match app {
        Some(x) => gtk::ApplicationWindow::builder()
            .application(x)
            .default_width(640)
            .default_height(640)
            .build()
            .upcast::<Window>(),

        None => Window::builder()
            .default_width(640)
            .default_height(640)
            .build(),
    });

    let filename_s = std::sync::Arc::new(filename.lock().unwrap().to_owned());
    let title = Rc::new(Label::new(Some(filename_s.as_str())));

    window.set_titlebar(Some(
        &gtk::HeaderBar::builder().title_widget(&(*title)).build(),
    ));

    let main_box = gtk::Box::builder()
        .css_classes(["main-box"])
        .orientation(gtk::Orientation::Vertical)
        .hexpand(true)
        .vexpand(true)
        .build();

    let buffer = gtk::TextBuffer::builder()
        .text(contents)
        .enable_undo(true)
        .build();

    let view = gtk::TextView::builder()
        .buffer(&buffer)
        .css_classes(["text-view"])
        .hexpand(true)
        .vexpand(true)
        .editable(true)
        .build();

    let side = gtk::ListBox::builder()
        .css_classes(["side"])
        .selection_mode(gtk::SelectionMode::None)
        .build();

    view.set_gutter(gtk::TextWindowType::Left, Some(&side));

    for i in 0..buffer.line_count() {
        side.append(&Label::new(Some((i + 1).to_string().as_str())));
    }

    main_box.append(&view);

    {
        let title = title.clone();
        let filename_s = filename_s.clone();

        buffer.connect_changed(move |x| {
            title.set_text(((**filename_s).to_owned() + "*").as_str());
            let mut vec = vec![];
            side.observe_children()
                .iter::<gtk::glib::Object>()
                .for_each(|a| {
                    vec.push(
                        a.expect("Failed to get child.")
                            .downcast::<gtk::ListBoxRow>()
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

    let eck = gtk::EventControllerKey::new();
    {
        let window = window.clone();
        let filename_s = filename_s.clone();
        let filename = filename.clone();
        let title = title.clone();

        eck.connect_key_pressed(move |_, key, _, mo| {
            if mo.contains(gtk::gdk::ModifierType::CONTROL_MASK) {
                match key {
                    Key::s => {
                        if *filename_s == "Unknown" {
                            let dialog = FileChooserDialog::new(
                                Some("Pick a File to Edit"),
                                Some(&(*window)),
                                gtk::FileChooserAction::Save,
                                &[
                                    ("Open", ResponseType::Accept),
                                    ("Cancel", ResponseType::Cancel),
                                ],
                            );

                            dialog.show();

                            let filename = filename.clone();
                            let title = title.clone();
                            let value = buffer.clone();

                            dialog.connect_response(move |x, response_type| {
                                if response_type == ResponseType::Accept {
                                    let file = x.file().expect("Failed to get file.");

                                    let mut filename_s = filename.lock().unwrap();

                                    *filename_s = file
                                        .path()
                                        .expect("Failed to get file path.")
                                        .to_str()
                                        .expect("Failed to convert to str.")
                                        .to_string();

                                    title.set_text((filename_s.to_owned()).as_str());
                                    std::fs::write(
                                        (*filename_s).clone(),
                                        value.text(&value.start_iter(), &value.end_iter(), false),
                                    )
                                    .expect("Failed to write to file!");

                                    x.close();
                                } else {
                                    x.close();
                                }
                            });
                        } else {
                            title.set_text((filename_s.to_owned()).as_str());
                            std::fs::write(
                                (*filename_s).clone(),
                                buffer.text(&buffer.start_iter(), &buffer.end_iter(), false),
                            )
                            .expect("Failed to write to file!");
                        }
                        Propagation::Stop
                    }
                    Key::o => {
                        let dialog = FileChooserDialog::new(
                            Some("Pick a File to Edit"),
                            Some(&(*window)),
                            gtk::FileChooserAction::Open,
                            &[
                                ("Open", ResponseType::Accept),
                                ("Cancel", ResponseType::Cancel),
                            ],
                        );

                        dialog.show();

                        dialog.connect_response(|x, response_type| {
                            if response_type == ResponseType::Accept {
                                let file = x.file().expect("Failed to get file.");

                                create_window(
                                    None,
                                    Rc::new(Mutex::new(
                                        file.path()
                                            .expect("Failed to get file path")
                                            .to_str()
                                            .expect("Failed to convert to str.")
                                            .to_string(),
                                    )),
                                    String::from_utf8(
                                        file.load_contents(None::<&Cancellable>)
                                            .expect("Failed to load contents.")
                                            .0
                                            .to_vec(),
                                    )
                                    .expect("Failed to convert to UTF-8"),
                                );
                            }
                            x.close();
                        });

                        Propagation::Stop
                    }
                    _ => Propagation::Proceed,
                }
            } else {
                Propagation::Proceed
            }
        });
    }

    view.add_controller(eck);

    window.set_child(Some(
        &gtk::ScrolledWindow::builder()
            .css_classes(["view-scrollable"])
            .child(&main_box)
            .build(),
    ));
    window.present();
}
