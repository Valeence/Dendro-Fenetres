use super::{extensions::{Renderer, Slot}, *};

pub static WINDOWS: Renderer = Renderer::new(Slot::Windows, |ui, app, _| {
    match app.page {
        Page::Profiles => ui.windows(app),
        Page::Saved => ui.saved(app),
        Page::Editor(new) => ui.editor(app, new),
        Page::Pick => ui.pick(app),
        _ => {}
    }
});
