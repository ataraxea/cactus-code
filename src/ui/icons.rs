use std::collections::HashMap;
use std::path::Path;
use std::sync::LazyLock;

use iced::widget::svg::{Handle, Svg};

static ICONS: LazyLock<HashMap<&'static str, Handle>> = LazyLock::new(|| {
    let mut icons = HashMap::new();

    macro_rules! load {
            ($($name:literal),* $(,)?) => {
                $(
                    icons.insert(
                        $name,
                        Handle::from_memory(
                            include_bytes!(
                                concat!(
                                    "../../assets/icons/files/",
                                    $name,
                                    ".svg"
                                )
                            ).as_slice()
                        ),
                    );
                )*
            };
        }

    load!(
        "file",
        "folder",
        "folder-open",
        "rust",
        "python",
        "javascript",
        "typescript",
        "react",
        "html",
        "css",
        "sass",
        "json",
        "toml",
        "yaml",
        "xml",
        "markdown",
        "c",
        "cpp",
        "csharp",
        "java",
        "go",
        "php",
        "ruby",
        "lua",
        "database",
        "console",
        "powershell",
        "git",
        "github",
        "docker",
        "license",
        "settings",
        "image",
        "svg",
        "pdf",
        "zip",
        "text",
        "editorconfig",
        "visualstudio",
        "dotnet",
        "lock",
    );

    icons
});

fn get(name: &str) -> Svg<'static> {
    let handle = ICONS
        .get(name)
        .or_else(|| ICONS.get("file"))
        .expect("Default file icon is missing");

    Svg::new(handle.clone()).width(16).height(16)
}

pub fn folder(expanded: bool) -> Svg<'static> {
    get(if expanded { "folder-open" } else { "folder" })
}

pub fn file(path: &Path) -> Svg<'static> {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();

    let icon = match filename.as_str() {
        ".gitignore" | ".gitattributes" | ".gitmodules" => "git",

        ".editorconfig" => "editorconfig",

        "dockerfile" | "docker-compose.yml" | "docker-compose.yaml" => "docker",

        "license" | "license.md" | "license.txt" => "license",

        "cargo.lock" | "package-lock.json" | "yarn.lock" => "lock",

        "global.json" | "dotnet.config" => "dotnet",

        _ => match extension.as_str() {
            "rs" => "rust",
            "py" | "pyw" | "pyi" => "python",
            "js" | "mjs" | "cjs" => "javascript",
            "ts" | "mts" | "cts" => "typescript",
            "jsx" | "tsx" => "react",

            "html" | "htm" => "html",
            "css" => "css",
            "scss" | "sass" => "sass",

            "json" | "jsonc" => "json",
            "toml" => "toml",
            "yaml" | "yml" => "yaml",

            "xml" | "xaml" | "csproj" | "props" | "targets" => "xml",

            "md" | "markdown" => "markdown",

            "c" => "c",
            "cpp" | "cc" | "cxx" | "h" | "hpp" => "cpp",

            "cs" => "csharp",
            "java" => "java",
            "go" => "go",
            "php" => "php",
            "rb" => "ruby",
            "lua" => "lua",

            "sql" | "db" | "sqlite" => "database",

            "sh" | "bash" | "bat" | "cmd" => "console",

            "ps1" | "psm1" => "powershell",

            "sln" | "slnx" => "visualstudio",

            "ini" | "conf" | "config" | "env" => "settings",

            "png" | "jpg" | "jpeg" | "webp" | "gif" | "ico" => "image",

            "svg" => "svg",
            "pdf" => "pdf",

            "zip" | "rar" | "7z" | "gz" | "tar" => "zip",

            "txt" | "log" => "text",
            "lock" => "lock",

            _ => "file",
        },
    };

    get(icon)
}
