//! Minimal section-aware INI reader / writer.
//!
//! Keys are addressed as `(section, key)` so identically named keys in
//! different sections (e.g. `[dpi] count` and `[macros] count`) never collide.
//! Only the subset needed by `settings.ini` is supported: `[section]` headers,
//! `key=value` pairs and `;` comments.

#[derive(Default, Clone)]
pub struct Ini {
    items: Vec<(String, String, String)>, // (section, key, value)
}

impl Ini {
    pub fn new() -> Ini {
        Ini::default()
    }

    /// Parses INI text. Keys before the first section header land in `""`.
    pub fn parse(text: &str) -> Ini {
        let mut ini = Ini::new();
        let mut section = String::new();
        for raw in text.lines() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
                continue;
            }
            if let Some(rest) = line.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
                section = rest.trim().to_lowercase();
                continue;
            }
            if let Some((key, value)) = line.split_once('=') {
                ini.items.push((
                    section.clone(),
                    key.trim().to_lowercase(),
                    value.trim().to_string(),
                ));
            }
        }
        ini
    }

    /// Inserts a value. Sections and keys are written in insertion order.
    pub fn set(&mut self, section: &str, key: &str, value: impl Into<String>) {
        let section = section.to_lowercase();
        let key = key.to_lowercase();
        if let Some(item) = self
            .items
            .iter_mut()
            .find(|(s, k, _)| *s == section && *k == key)
        {
            item.2 = value.into();
        } else {
            self.items.push((section, key, value.into()));
        }
    }

    /// Looks up a raw string value.
    pub fn get(&self, section: &str, key: &str) -> Option<&str> {
        let section = section.to_lowercase();
        let key = key.to_lowercase();
        self.items
            .iter()
            .rev()
            .find(|(s, k, _)| *s == section && *k == key)
            .map(|(_, _, v)| v.as_str())
    }

    /// Reads an integer, falling back to `default`.
    pub fn num(&self, section: &str, key: &str, default: i64) -> i64 {
        self.get(section, key)
            .and_then(|v| v.trim().parse::<i64>().ok())
            .unwrap_or(default)
    }

    /// Reads a `r,g,b` triple, falling back to `default`.
    pub fn color(&self, section: &str, key: &str, default: [u8; 3]) -> [u8; 3] {
        self.get(section, key)
            .and_then(parse_triple)
            .unwrap_or(default)
    }

    /// Serialises the entries, grouping consecutive keys by section.
    pub fn render(&self) -> String {
        let mut out = String::new();
        let mut current: Option<&str> = None;
        for (section, key, value) in &self.items {
            if current != Some(section.as_str()) {
                if current.is_some() {
                    out.push('\n');
                }
                if !section.is_empty() {
                    out.push('[');
                    out.push_str(section);
                    out.push_str("]\n");
                }
                current = Some(section.as_str());
            }
            out.push_str(&format!("{}={}\n", key, value));
        }
        out
    }
}

fn parse_triple(v: &str) -> Option<[u8; 3]> {
    let parts: Vec<u8> = v
        .split(',')
        .filter_map(|s| s.trim().parse::<u8>().ok())
        .collect();
    match parts.as_slice() {
        [r, g, b] => Some([*r, *g, *b]),
        _ => None,
    }
}

/// Parses a list of numbers separated by `,` (empty entries are ignored).
pub fn parse_u16_list(v: &str) -> Vec<u16> {
    v.split(',')
        .filter_map(|s| s.trim().parse::<u16>().ok())
        .collect()
}
