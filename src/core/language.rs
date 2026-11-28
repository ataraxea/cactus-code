use std::path::Path;

pub struct Language {
    pub name: &'static str,
    pub syntax: &'static str,
}

pub fn detect(path: &Path) -> Language {
    let filename = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase();

    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_lowercase();

    let (name, syntax) = match filename.as_str() {
        "dockerfile" => ("Dockerfile", "Dockerfile"),
        "makefile" => ("Makefile", "Makefile"),
        ".gitignore" => ("Git Ignore", "txt"),

        _ => match extension.as_str() {
            "rs" => ("Rust", "rs"),
            "py" | "pyw" => ("Python", "py"),
            "js" | "mjs" | "cjs" => ("JavaScript", "js"),
            "jsx" => ("JavaScript JSX", "jsx"),
            "ts" => ("TypeScript", "ts"),
            "tsx" => ("TypeScript JSX", "tsx"),
            "html" | "htm" => ("HTML", "html"),
            "css" => ("CSS", "css"),
            "scss" => ("SCSS", "scss"),
            "json" => ("JSON", "json"),
            "toml" => ("TOML", "toml"),
            "yaml" | "yml" => ("YAML", "yaml"),
            "xml" | "svg" => ("XML", "xml"),
            "md" => ("Markdown", "md"),
            "c" | "h" => ("C", "c"),
            "cpp" | "hpp" | "cc" => ("C++", "cpp"),
            "cs" => ("C#", "cs"),
            "java" => ("Java", "java"),
            "go" => ("Go", "go"),
            "php" => ("PHP", "php"),
            "rb" => ("Ruby", "rb"),
            "lua" => ("Lua", "lua"),
            "sql" => ("SQL", "sql"),
            "sh" | "bash" => ("Shell", "sh"),
            "ps1" => ("PowerShell", "ps1"),
            _ => ("Plain Text", "txt"),
        },
    };

    Language { name, syntax }
}
