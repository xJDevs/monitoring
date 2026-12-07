//! Numbers the way they are read in Spanish: «3,2 GB», «850 MB», «46 %».

const MIB: f64 = 1024.0 * 1024.0;
const GIB: f64 = MIB * 1024.0;

/// «26,4» or «32»: gigabytes with one decimal, without a trailing «,0».
pub fn format_gigabytes_number(bytes: u64) -> String {
    let gigabytes = bytes as f64 / GIB;
    let text = format!("{gigabytes:.1}");
    let text = text.strip_suffix(".0").unwrap_or(&text);
    text.replace('.', ",")
}

pub fn format_bytes(bytes: u64) -> String {
    if bytes as f64 >= GIB {
        format!("{} GB", format_gigabytes_number(bytes))
    } else {
        format!("{:.0} MB", bytes as f64 / MIB)
    }
}

pub fn format_percent(percent: f32) -> String {
    format!("{percent:.0} %")
}

/// «1 proceso», «9 procesos».
pub fn format_count(count: usize, singular: &str, plural: &str) -> String {
    if count == 1 {
        format!("1 {singular}")
    } else {
        format!("{count} {plural}")
    }
}
