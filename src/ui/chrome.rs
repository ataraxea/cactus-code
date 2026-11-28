use iced::widget::svg::{Handle, Svg};
use std::sync::OnceLock;

#[derive(Clone, Copy)]
pub enum Glyph {
    Cactus,
    Minimize,
    Maximize,
    Close,
}

static CACTUS: OnceLock<Handle> = OnceLock::new();
static MINIMIZE: OnceLock<Handle> = OnceLock::new();
static MAXIMIZE: OnceLock<Handle> = OnceLock::new();
static CLOSE: OnceLock<Handle> = OnceLock::new();

pub fn glyph(kind: Glyph, size: u32) -> Svg<'static> {
    if matches!(kind, Glyph::Cactus) {
        let handle = CACTUS.get_or_init(|| {
            Handle::from_memory(include_bytes!("../../assets/icons/cactus.svg").as_slice())
        });

        return Svg::new(handle.clone()).width(size).height(size);
    }

    let (cache, path) = match kind {
        Glyph::Minimize => (&MINIMIZE, "M3 8H13"),
        Glyph::Maximize => (&MAXIMIZE, "M3 3H13V13H3Z"),
        Glyph::Close => (&CLOSE, "M3 3L13 13M13 3L3 13"),
        Glyph::Cactus => unreachable!(),
    };

    let handle = cache.get_or_init(|| {
        let source = format!(
            r##"<svg xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 16 16">
                <path d="{path}"
                    fill="none"
                    stroke="#b0b0b0"
                    stroke-width="1.2"
                    stroke-linecap="square"/>
            </svg>"##
        );

        Handle::from_memory(source.into_bytes())
    });

    Svg::new(handle.clone()).width(size).height(size)
}
