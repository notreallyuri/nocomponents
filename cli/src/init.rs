//! `cargo nocli init` — the config, the stylesheet, and the dependency.

use crate::{config::Config, manifest, remote::Source};
use anyhow::{Context, Result};
use std::{
    fs,
    io::{IsTerminal, Write},
    path::Path,
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum InitMode {
    Auto,
    Trunk,
    CargoLeptos,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StyleConflict {
    Prompt,
    Merge,
    Force,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Target {
    Trunk,
    CargoLeptos,
}

pub async fn run(source: &Source, mode: InitMode, conflict: StyleConflict) -> Result<()> {
    manifest::require_cargo_project()?;
    source.announce("installing from").await?;

    let cargo_toml = fs::read_to_string("Cargo.toml").context("reading Cargo.toml")?;
    let target = resolve_target(mode, &cargo_toml)?;

    let config = if Path::new(crate::config::CONFIG_FILE).exists() {
        println!("{} is already here, keeping it", crate::config::CONFIG_FILE);
        Config::load()?
    } else {
        let mut config = Config::default();
        if target == Target::CargoLeptos
            && let Some(input) = leptos_tailwind_input(&cargo_toml)?
        {
            config.style.css = input;
        }
        config.save()?;
        println!("wrote {}", crate::config::CONFIG_FILE);
        config
    };

    install_styles(source, &config, conflict).await?;

    match target {
        Target::Trunk => {
            trunk_tailwind()?;
            index_html(&config)?;
        }
        Target::CargoLeptos => {
            configure_leptos_tailwind(&config.style.css)?;
        }
    }

    // `icons` is only for a release from before the glyphs were installed as source.
    let mut features: std::collections::BTreeSet<String> = ["primitives", "theme"]
        .into_iter()
        .map(String::from)
        .collect();
    if !crate::install::ships_icons(source).await? {
        features.insert("icons".to_string());
    }
    manifest::add_dependency(&features, source.checkout())?;

    if target == Target::CargoLeptos {
        configure_leptos_features()?;
    }

    println!("\nNow add components: cargo nocli components add button dialog");
    Ok(())
}

fn resolve_target(mode: InitMode, cargo_toml: &str) -> Result<Target> {
    match mode {
        InitMode::Trunk => Ok(Target::Trunk),
        InitMode::CargoLeptos => Ok(Target::CargoLeptos),
        InitMode::Auto => {
            toml::from_str::<toml::Table>(cargo_toml).context("parsing Cargo.toml")?;
            Ok(if manifest::is_cargo_leptos(cargo_toml) {
                Target::CargoLeptos
            } else {
                Target::Trunk
            })
        }
    }
}

fn leptos_tailwind_input(cargo_toml: &str) -> Result<Option<String>> {
    let doc: toml::Table = toml::from_str(cargo_toml).context("parsing Cargo.toml")?;
    Ok(doc
        .get("package")
        .and_then(|p| p.get("metadata"))
        .and_then(|m| m.get("leptos"))
        .and_then(|l| l.get("tailwind-input-file"))
        .and_then(|v| v.as_str())
        .map(str::to_string))
}

fn configure_leptos_tailwind(css: &str) -> Result<()> {
    let text = fs::read_to_string("Cargo.toml").context("reading Cargo.toml")?;
    let (updated, changed) = set_leptos_tailwind(&text, css)?;
    if changed {
        fs::write("Cargo.toml", updated).context("writing Cargo.toml")?;
        println!("added tailwind-input-file to [package.metadata.leptos] in Cargo.toml");
    } else {
        println!(
            "Cargo.toml [package.metadata.leptos] already sets tailwind-input-file, leaving it alone"
        );
    }
    Ok(())
}

fn set_leptos_tailwind(cargo_toml: &str, css: &str) -> Result<(String, bool)> {
    if leptos_tailwind_input(cargo_toml)?.is_some() {
        return Ok((cargo_toml.to_string(), false));
    }

    let line = format!("tailwind-input-file = \"{css}\"");
    if let Some(pos) = find_table_header(cargo_toml, "[package.metadata.leptos]") {
        let after_header = cargo_toml[pos..]
            .find('\n')
            .map(|offset| pos + offset + 1)
            .unwrap_or(cargo_toml.len());
        let mut out = String::with_capacity(cargo_toml.len() + line.len() + 2);
        out.push_str(&cargo_toml[..after_header]);
        if after_header == cargo_toml.len() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&line);
        out.push('\n');
        out.push_str(&cargo_toml[after_header..]);
        return Ok((out, true));
    }

    let mut out = cargo_toml.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&format!("\n[package.metadata.leptos]\n{line}\n"));
    Ok((out, true))
}

fn configure_leptos_features() -> Result<()> {
    let text = fs::read_to_string("Cargo.toml").context("reading Cargo.toml")?;
    let (updated, added) = wire_leptos_features(&text)?;
    if !added.is_empty() {
        fs::write("Cargo.toml", updated).context("writing Cargo.toml")?;
        println!("added {} to [features] in Cargo.toml", added.join(" and "));
    }
    Ok(())
}

fn wire_leptos_features(cargo_toml: &str) -> Result<(String, Vec<&'static str>)> {
    let doc: toml::Table = toml::from_str(cargo_toml).context("parsing Cargo.toml")?;
    let Some(features) = doc.get("features").and_then(|f| f.as_table()) else {
        return Ok((cargo_toml.to_string(), Vec::new()));
    };

    let mut out = cargo_toml.to_string();
    let mut added = Vec::new();
    for (feature, dep_feature) in [
        ("ssr", "nocomponents/ssr"),
        ("hydrate", "nocomponents/hydrate"),
    ] {
        let Some(items) = features.get(feature).and_then(|v| v.as_array()) else {
            continue;
        };
        if items.iter().any(|v| v.as_str() == Some(dep_feature)) {
            continue;
        }
        if let Some(next) = insert_feature_item(&out, feature, dep_feature) {
            out = next;
            added.push(dep_feature);
        }
    }

    Ok((out, added))
}

fn find_table_header(toml_text: &str, header: &str) -> Option<usize> {
    let mut offset = 0;
    for line in toml_text.split_inclusive('\n') {
        if line.trim() == header {
            return Some(offset);
        }
        offset += line.len();
    }
    None
}

fn insert_feature_item(cargo_toml: &str, feature: &str, item: &str) -> Option<String> {
    let features_start = find_table_header(cargo_toml, "[features]")?;
    let section_end = cargo_toml[features_start + "[features]".len()..]
        .find("\n[")
        .map(|i| features_start + "[features]".len() + i)
        .unwrap_or(cargo_toml.len());
    let section = &cargo_toml[features_start..section_end];

    let mut pos = 0;
    let mut key_offset = None;
    for line in section.split_inclusive('\n') {
        let trimmed = line.trim_start();
        if let Some(rest) = trimmed.strip_prefix(feature)
            && rest.trim_start().starts_with('=')
        {
            key_offset = Some(features_start + pos);
            break;
        }
        pos += line.len();
    }
    let key_offset = key_offset?;
    let open_bracket = key_offset + cargo_toml[key_offset..section_end].find('[')?;
    let close_bracket = open_bracket + cargo_toml[open_bracket..section_end].find(']')?;

    let inside = &cargo_toml[open_bracket + 1..close_bracket];
    let replacement = if inside.contains('\n') {
        let needs_comma = !inside.trim_end().ends_with(',') && !inside.trim().is_empty();
        let trimmed_end = inside.trim_end_matches([' ', '\t', '\r', '\n']);
        let trailing_ws = &inside[trimmed_end.len()..];
        let indent = inside
            .lines()
            .find(|l| !l.trim().is_empty())
            .map(|l| &l[..l.len() - l.trim_start().len()])
            .unwrap_or("    ");
        if needs_comma {
            format!("{trimmed_end},\n{indent}\"{item}\",{trailing_ws}")
        } else {
            format!("{trimmed_end}\n{indent}\"{item}\",{trailing_ws}")
        }
    } else if inside.trim().is_empty() {
        format!("\"{item}\"")
    } else {
        let trimmed = inside.trim_end();
        if trimmed.ends_with(',') {
            format!("{trimmed} \"{item}\"")
        } else {
            format!("{trimmed}, \"{item}\"")
        }
    };

    let mut out = String::with_capacity(cargo_toml.len() + item.len() + 8);
    out.push_str(&cargo_toml[..open_bracket + 1]);
    out.push_str(&replacement);
    out.push_str(&cargo_toml[close_bracket..]);
    Some(out)
}

async fn install_styles(source: &Source, config: &Config, conflict: StyleConflict) -> Result<()> {
    let css = Path::new(&config.style.css);
    if let Some(parent) = css.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }

    let sheet = project_stylesheet(&source.stylesheet("globals.css").await?);
    if !css.exists() {
        fs::write(css, &sheet).with_context(|| format!("writing {}", css.display()))?;
        println!("wrote {}", css.display());
    } else {
        let existing =
            fs::read_to_string(css).with_context(|| format!("reading {}", css.display()))?;
        if has_nocomponents_styles(&existing) && conflict != StyleConflict::Force {
            println!(
                "{} already has nocomponents styles, leaving it alone",
                css.display()
            );
        } else {
            let action = resolve_style_conflict(css, conflict)?;
            match action {
                StyleAction::Overwrite => {
                    fs::write(css, &sheet).with_context(|| format!("writing {}", css.display()))?;
                    println!("wrote {}", css.display());
                }
                StyleAction::Merge => {
                    let merged = merge_stylesheet(&existing, &sheet);
                    fs::write(css, merged).with_context(|| format!("writing {}", css.display()))?;
                    println!("merged nocomponents styles into {}", css.display());
                }
                StyleAction::Skip => {}
            }
        }
    }

    let animate = css.with_file_name("animate.css");
    if animate.exists() {
        println!("{} is already here, leaving it alone", animate.display());
    } else {
        fs::write(&animate, source.stylesheet("animate.css").await?)
            .with_context(|| format!("writing {}", animate.display()))?;
        println!("wrote {}", animate.display());
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum StyleAction {
    Merge,
    Overwrite,
    Skip,
}

fn has_nocomponents_styles(css: &str) -> bool {
    css.contains("--color-background:")
        && css.contains("@custom-variant dark")
        && css.contains("animate.css")
}

fn resolve_style_conflict(css: &Path, conflict: StyleConflict) -> Result<StyleAction> {
    match conflict {
        StyleConflict::Force => return Ok(StyleAction::Overwrite),
        StyleConflict::Merge => return Ok(StyleAction::Merge),
        StyleConflict::Prompt => {}
    }

    if !std::io::stdin().is_terminal() || !std::io::stdout().is_terminal() {
        eprintln!(
            "warning: {} already exists without nocomponents theme tokens (--background, @custom-variant dark, animate.css); components will render unstyled until you re-run with `cargo nocli init --merge` or `--force`",
            css.display()
        );
        return Ok(StyleAction::Skip);
    }

    eprintln!(
        "warning: {} already exists without nocomponents theme tokens (--background, @custom-variant dark, animate.css).",
        css.display()
    );
    eprintln!("Without them, components will render unstyled.");
    print!("  [m]erge tokens into it, [o]verwrite it, or [s]kip? [M/o/s]: ");
    std::io::stdout().flush().context("flushing stdout")?;

    let mut line = String::new();
    std::io::stdin()
        .read_line(&mut line)
        .context("reading prompt response")?;
    let answer = line.trim().to_ascii_lowercase();
    match answer.as_str() {
        "" | "m" | "merge" => Ok(StyleAction::Merge),
        "o" | "overwrite" => Ok(StyleAction::Overwrite),
        _ => {
            eprintln!(
                "warning: skipped {} — re-run with `cargo nocli init --merge` or `--force` so components are styled",
                css.display()
            );
            Ok(StyleAction::Skip)
        }
    }
}

fn merge_stylesheet(existing: &str, template: &str) -> String {
    let has_tailwind = existing.lines().any(|line| is_import(line, "tailwindcss"));
    let has_animate = existing
        .lines()
        .any(|line| is_import(line, "./animate.css") || is_import(line, "animate.css"));

    let mut body = Vec::new();
    for line in template.lines() {
        if is_import(line, "tailwindcss") || is_import(line, "./animate.css") {
            continue;
        }
        body.push(line);
    }
    let body_text = body.join("\n");
    let body_text = body_text.trim_start_matches('\n');

    let mut out = String::new();
    if has_tailwind {
        let mut inserted_animate = has_animate;
        for line in existing.lines() {
            out.push_str(line);
            out.push('\n');
            if !inserted_animate && is_import(line, "tailwindcss") {
                out.push_str("@import \"./animate.css\";\n");
                inserted_animate = true;
            }
        }
    } else {
        out.push_str("@import \"tailwindcss\";\n");
        if !has_animate {
            out.push_str("@import \"./animate.css\";\n");
        }
        if !existing.trim().is_empty() {
            out.push('\n');
            out.push_str(existing.trim_end());
            out.push('\n');
        }
    }

    let trimmed = out.trim_end();
    let mut final_out = String::with_capacity(trimmed.len() + body_text.len() + 32);
    final_out.push_str(trimmed);
    final_out.push_str("\n\n/* nocomponents */\n");
    final_out.push_str(body_text);
    if !final_out.ends_with('\n') {
        final_out.push('\n');
    }
    final_out
}

fn is_import(line: &str, target: &str) -> bool {
    let trimmed = line.trim();
    trimmed == format!("@import \"{target}\";") || trimmed == format!("@import '{target}';")
}

fn index_html(config: &Config) -> Result<()> {
    let path = Path::new("index.html");
    if path.exists() {
        println!("index.html is already here, leaving it alone");
        return Ok(());
    }
    fs::write(path, page(&config.style.css, &package_name())).context("writing index.html")?;
    println!("wrote index.html");
    Ok(())
}

fn package_name() -> String {
    fs::read_to_string("Cargo.toml")
        .ok()
        .and_then(|text| toml::from_str::<toml::Table>(&text).ok())
        .and_then(|doc| {
            doc.get("package")?
                .get("name")?
                .as_str()
                .map(str::to_string)
        })
        .unwrap_or_else(|| "app".to_string())
}

fn page(css: &str, title: &str) -> String {
    format!(
        "<!doctype html>\n<html lang=\"en\">\n  <head>\n    <meta charset=\"utf-8\" />\n    <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\" />\n    <link data-trunk rel=\"rust\" />\n    <link data-trunk rel=\"tailwind-css\" href=\"{css}\" />\n    <title>{title}</title>\n  </head>\n  <body></body>\n</html>\n"
    )
}

/// The docs stylesheet, minus its `@source` (a consumer's components are in their own `src`,
/// already scanned) and its font import — and with the import gone, the font token falls back to
/// the system stack rather than naming a face nothing loads.
fn project_stylesheet(source: &str) -> String {
    source
        .lines()
        .filter(|line| {
            let line = line.trim();
            !line.starts_with("@source") && !line.starts_with("@import url(")
        })
        .map(|line| {
            if line.trim_start().starts_with("--font-sans:") {
                let indent = &line[..line.len() - line.trim_start().len()];
                format!("{indent}--font-sans: ui-sans-serif, system-ui, sans-serif;")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Trunk needs telling which Tailwind to fetch, in `Trunk.toml`.
fn trunk_tailwind() -> Result<()> {
    let path = Path::new("Trunk.toml");
    let existing = fs::read_to_string(path).unwrap_or_default();

    if existing.contains("tailwindcss") {
        println!("Trunk.toml already names a tailwindcss, leaving it alone");
        return Ok(());
    }

    let updated = if existing.contains("[tools]") {
        existing.replace("[tools]", "[tools]\ntailwindcss = \"4.3.0\"")
    } else {
        let mut out = existing;
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str("\n[tools]\ntailwindcss = \"4.3.0\"\n");
        out
    };

    fs::write(path, updated).context("writing Trunk.toml")?;
    println!("added tailwindcss to Trunk.toml");
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_font_token_falls_back_to_the_system_stack() {
        let out = super::project_stylesheet(
            "@theme inline {\n  --font-sans: \"Figtree\", sans-serif;\n}",
        );
        assert!(out.contains("  --font-sans: ui-sans-serif, system-ui, sans-serif;"));
        assert!(!out.contains("Figtree"));
    }

    #[test]
    fn the_page_links_the_stylesheet_for_trunk() {
        let html = super::page("styles/globals.css", "demo");
        assert!(html.contains("<link data-trunk rel=\"rust\" />"));
        assert!(html.contains("rel=\"tailwind-css\" href=\"styles/globals.css\""));
        assert!(html.contains("<title>demo</title>"));
    }

    #[test]
    fn drops_the_docs_only_lines_and_keeps_the_rest() {
        let source = "@import url(\"https://fonts.googleapis.com/x\");\n@import \"tailwindcss\";\n@import \"./animate.css\";\n@source \"../../src\";\n\n@custom-variant dark (&:is(.dark *));\n";
        let out = super::project_stylesheet(source);
        assert!(!out.contains("fonts.googleapis"));
        assert!(!out.contains("@source"));
        assert!(out.contains("@import \"tailwindcss\";"));
        assert!(out.contains("@import \"./animate.css\";"));
        assert!(out.contains("@custom-variant dark"));
    }

    #[test]
    fn auto_detects_cargo_leptos_from_package_metadata() {
        let trunk = "[package]\nname = \"app\"\n";
        assert_eq!(
            super::resolve_target(super::InitMode::Auto, trunk).unwrap(),
            super::Target::Trunk
        );

        let leptos =
            "[package]\nname = \"app\"\n\n[package.metadata.leptos]\nsite-root = \"target/site\"\n";
        assert_eq!(
            super::resolve_target(super::InitMode::Auto, leptos).unwrap(),
            super::Target::CargoLeptos
        );
        assert_eq!(
            super::resolve_target(super::InitMode::Trunk, leptos).unwrap(),
            super::Target::Trunk
        );
    }

    #[test]
    fn adds_tailwind_input_file_to_leptos_metadata_without_clobbering_existing() {
        let existing =
            "[package]\nname = \"app\"\n\n[package.metadata.leptos]\nsite-root = \"target/site\"\n";
        let (out, changed) = super::set_leptos_tailwind(existing, "styles/globals.css").unwrap();
        assert!(changed);
        assert!(out.contains("tailwind-input-file = \"styles/globals.css\""));
        assert!(out.contains("site-root = \"target/site\""));

        let (_, changed_again) = super::set_leptos_tailwind(&out, "other.css").unwrap();
        assert!(!changed_again);
    }

    #[test]
    fn wires_nocomponents_ssr_and_hydrate_features() {
        let manifest = "[package]\nname = \"app\"\n\n[features]\nhydrate = [\"leptos/hydrate\"]\nssr = [\n    \"leptos/ssr\",\n]\n";
        let (out, added) = super::wire_leptos_features(manifest).unwrap();
        assert_eq!(added, vec!["nocomponents/ssr", "nocomponents/hydrate"]);
        assert!(out.contains("hydrate = [\"leptos/hydrate\", \"nocomponents/hydrate\"]"));
        assert!(out.contains("    \"nocomponents/ssr\","));

        let (_, added_again) = super::wire_leptos_features(&out).unwrap();
        assert!(added_again.is_empty());
    }

    #[test]
    fn merges_tokens_into_existing_tailwind_stylesheet() {
        let existing = "@import \"tailwindcss\";\n\nbody {\n  color: red;\n}\n";
        let template = "@import \"tailwindcss\";\n@import \"./animate.css\";\n\n@custom-variant dark (&:is(.dark *));\n:root { --background: white; }\n";
        let merged = super::merge_stylesheet(existing, template);
        let tw_pos = merged.find("@import \"tailwindcss\";").unwrap();
        let anim_pos = merged.find("@import \"./animate.css\";").unwrap();
        let body_pos = merged.find("body {").unwrap();
        let dark_pos = merged.find("@custom-variant dark").unwrap();
        assert!(tw_pos < anim_pos);
        assert!(anim_pos < body_pos);
        assert!(body_pos < dark_pos);
        assert_eq!(merged.matches("@import \"tailwindcss\";").count(), 1);
    }

    #[test]
    fn merges_imports_at_top_when_existing_lacks_tailwind() {
        let existing = "body {\n  margin: 0;\n}\n";
        let template = "@import \"tailwindcss\";\n@import \"./animate.css\";\n\n@custom-variant dark (&:is(.dark *));\n";
        let merged = super::merge_stylesheet(existing, template);
        assert!(merged.starts_with("@import \"tailwindcss\";\n@import \"./animate.css\";\n"));
        assert!(merged.contains("body {\n  margin: 0;\n}"));
        assert!(merged.contains("@custom-variant dark"));
    }

    #[test]
    fn detects_when_stylesheet_already_has_nocomponents_tokens() {
        assert!(!super::has_nocomponents_styles(
            "@import \"tailwindcss\";\nbody {}\n"
        ));
        assert!(super::has_nocomponents_styles(
            "@import \"./animate.css\";\n@custom-variant dark (&:is(.dark *));\n@theme inline { --color-background: var(--background); }\n"
        ));
    }
}
