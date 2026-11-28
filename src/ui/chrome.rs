use iced::widget::svg::{Handle, Svg};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub enum Glyph {
    Minimize,
    Maximize,
    Close,
}

static MINIMIZE: OnceLock<Handle> = OnceLock::new();
static MAXIMIZE: OnceLock<Handle> = OnceLock::new();
static CLOSE: OnceLock<Handle> = OnceLock::new();

pub fn glyph(kind: Glyph, size: u32) -> Svg<'static> {
    let (cache, path) = match kind {
        Glyph::Minimize => (&MINIMIZE, "M3 8H13"),

        Glyph::Maximize => (&MAXIMIZE, "M3 3H13V13H3Z"),

        Glyph::Close => (&CLOSE, "M3 3L13 13M13 3L3 13"),
    };

    let handle = cache.get_or_init(|| {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 16 16">
                <path d="{path}"
                    fill="none"
                    stroke="#b0b0b0"
                    stroke-width="1.2"/>
            </svg>"##
        );

        Handle::from_memory(source.into_bytes())
    });

    Svg::new(handle.clone()).width(size).height(size)
}
