//! UTF-8の文字を切らずに、長い値の処理と中止照会を区切る。

/// 最大16KiBの借用区間。どの区間もUTF-8文字境界で終わり、連結は元の値と同一。
pub fn chunks(mut text: &str) -> impl Iterator<Item = &str> {
    core::iter::from_fn(move || {
        if text.is_empty() {
            return None;
        }
        let end = text.floor_char_boundary(text.len().min(16 * 1024));
        let (part, rest) = text.split_at(end);
        text = rest;
        Some(part)
    })
}
