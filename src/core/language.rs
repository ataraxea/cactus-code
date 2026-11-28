use std::path::Path;
use std::sync::LazyLock;

use two_face::re_exports::syntect::parsing::SyntaxSet;

static SYNTAXES: LazyLock<SyntaxSet> = LazyLock::new(two_face::syntax::extra_no_newlines);

pub struct Language {
    pub name: String,
    pub syntax: String,
}

pub fn detect(path: &Path) -> Language {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default();

    let alias = match filename.to_ascii_lowercase().as_str() {
        ".gitignore" | ".gitattributes" => "gitignore",
        ".editorconfig" => "ini",
        "cargo.lock" => "toml",
        "dockerfile" => "Dockerfile",
        "makefile" => "Makefile",

        _ => match extension {
            "csproj" | "fsproj" | "vbproj" | "slnx" | "xaml" | "props" | "targets" | "config" => {
                "xml"
            }

            "jsonc" => "json",
            "pyi" => "py",
            "mjs" | "cjs" => "js",
            "mts" | "cts" => "ts",
            "psm1" | "psd1" => "ps1",

            _ => extension,
        },
    };

    let syntax = SYNTAXES
        .find_syntax_by_extension(filename)
        .or_else(|| SYNTAXES.find_syntax_by_token(alias))
        .unwrap_or_else(|| SYNTAXES.find_syntax_plain_text());

    Language {
        name: syntax.name.clone(),
        syntax: syntax.name.clone(),
    }
}
