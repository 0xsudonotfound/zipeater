use anyhow::{bail, Result};

pub fn parse_size(input: &str) -> Result<u64> {
    let s = input.trim();
    if s.is_empty() {
        bail!("Empty size string");
    }

    let (num_part, mult) = match s.chars().last() {
        Some('K' | 'k') => (&s[..s.len() - 1], 1024u64),
        Some('M' | 'm') => (&s[..s.len() - 1], 1024u64 * 1024),
        Some('G' | 'g') => (&s[..s.len() - 1], 1024u64 * 1024 * 1024),
        Some('T' | 't') => (&s[..s.len() - 1], 1024u64 * 1024 * 1024 * 1024),
        Some('B' | 'b') => (&s[..s.len() - 1], 1u64),
        _ => (s, 1u64),
    };

    let val: u64 = num_part
        .trim()
        .parse()
        .map_err(|_| anyhow::anyhow!("Invalid size: '{input}'"))?;

    val.checked_mul(mult)
        .ok_or_else(|| anyhow::anyhow!("Size overflow: '{input}'"))
}

pub fn format_size(bytes: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let b = bytes as f64;
    if b >= GB {
        format!("{:.2} GB", b / GB)
    } else if b >= MB {
        format!("{:.2} MB", b / MB)
    } else if b >= KB {
        format!("{:.2} KB", b / KB)
    } else {
        format!("{bytes} B")
    }
}
