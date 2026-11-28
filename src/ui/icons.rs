use std::path::Path;
use std::sync::OnceLock;

use iced::widget::svg::{Handle, Svg};

static FOLDER: OnceLock<Handle> = OnceLock::new();
static FOLDER_OPEN: OnceLock<Handle> = OnceLock::new();
static RUST: OnceLock<Handle> = OnceLock::new();
static PYTHON: OnceLock<Handle> = OnceLock::new();
static JAVASCRIPT: OnceLock<Handle> = OnceLock::new();
static TYPESCRIPT: OnceLock<Handle> = OnceLock::new();
static HTML: OnceLock<Handle> = OnceLock::new();
static CSS: OnceLock<Handle> = OnceLock::new();
static CONFIG: OnceLock<Handle> = OnceLock::new();
static FILE: OnceLock<Handle> = OnceLock::new();

fn icon(cache: &'static OnceLock<Handle>, color: &str, path: &str) -> Svg<'static> {
    let handle = cache.get_or_init(|| {
        let source = format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg"
                viewBox="0 0 24 24">
                <path d="{path}"
                    fill="none"
                    stroke="{color}"
                    stroke-width="1.6"
                    stroke-linecap="round"
                    stroke-linejoin="round"/>
            </svg>"#
        );

        Handle::from_memory(source.into_bytes())
    });

    Svg::new(handle.clone()).width(14).height(14)
}

pub fn folder(expanded: bool) -> Svg<'static> {
    if expanded {
        icon(
            &FOLDER_OPEN,
            "#a0a0a0",
            "M2 19V5H9L11 7H21V10
             M2 19L6 10H23L19 19Z",
        )
    } else {
        icon(&FOLDER, "#a0a0a0", "M2 5H9L11 7H22V20H2Z")
    }
}

pub fn file(path: &Path) -> Svg<'static> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    const CODE: &str = "M8 5L2 12L8 19 M16 5L22 12L16 19";

    const BRACES: &str = "M8 3H5V10L2 12L5 14V21H8
         M16 3H19V10L22 12L19 14V21H16";

    match extension.as_str() {
        "rs" => icon(
            &RUST,
            "#ce9178",
            "M8 5L2 12L8 19
             M16 5L22 12L16 19 M14 3L10 21",
        ),

        "py" | "pyw" => icon(&PYTHON, "#83a8d0", CODE),

        "js" | "jsx" | "mjs" | "cjs" => icon(&JAVASCRIPT, "#d5c17c", CODE),

        "ts" | "tsx" => icon(&TYPESCRIPT, "#669acb", CODE),

        "html" | "htm" => icon(&HTML, "#d28b70", CODE),

        "css" | "scss" => icon(&CSS, "#8ca4d5", CODE),

        "json" | "toml" | "yaml" | "yml" | "lock" => icon(&CONFIG, "#b5a58e", BRACES),

        _ => icon(
            &FILE,
            "#8b8b8b",
            "M5 2H15L20 7V22H5Z
             M15 2V7H20
             M8 12H17 M8 16H17",
        ),
    }
}
