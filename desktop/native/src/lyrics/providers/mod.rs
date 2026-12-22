pub(crate) mod lrclib;
pub(crate) mod netease;
pub(crate) mod ovh;

fn norm(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut skip = 0usize;
    for ch in value.chars() {
        match ch {
            '(' | '[' => skip += 1,
            ')' | ']' => skip = skip.saturating_sub(1),
            _ if skip > 0 => {}
            _ if ch.is_alphanumeric() => out.extend(ch.to_lowercase()),
            _ => {}
        }
    }
    if out.is_empty() {
        value.trim().to_lowercase()
    } else {
        out
    }
}
