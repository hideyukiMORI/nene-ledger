//! Ex の行アドレスは表示順の 1 始まり。範囲だけなら末尾のアドレスへ移る。
pub(crate) fn destination(
    input: &str,
    here: u64,
    last: u64,
    mark: impl Fn(char) -> Option<u64>,
) -> Option<u64> {
    let text = input.strip_prefix(':')?.trim();
    if text == "%" {
        return Some(last);
    }
    let mut base = here;
    let mut end = here;
    for part in text.split_inclusive([',', ';']) {
        let item = part.trim_end_matches([',', ';']).trim();
        end = address(item, base, last, &mark)?;
        if part.ends_with(';') {
            base = end;
        }
    }
    (!text.is_empty() && !text.ends_with([',', ';'])).then_some(end)
}
fn address(text: &str, base: u64, last: u64, mark: &impl Fn(char) -> Option<u64>) -> Option<u64> {
    let split = text.find(['+', '-']).unwrap_or(text.len());
    let (start, mut tail) = text.split_at(split);
    let mut row = match start.trim() {
        "." => base,
        m if m.starts_with('\'') && m.len() == 2 => mark(m.chars().nth(1)?)?,
        "$" => last,
        "" if !tail.is_empty() => base,
        number => number.parse::<u64>().ok()?.saturating_sub(1),
    };
    while let Some(sign) = tail.chars().next() {
        let rest = tail.get(1..)?.trim_start();
        let (value, next) = rest.split_at(rest.find(['+', '-']).unwrap_or(rest.len()));
        let n = if value.trim().is_empty() {
            1
        } else {
            value.trim().parse::<u64>().ok()?
        };
        row = if sign == '+' {
            row.saturating_add(n)
        } else {
            row.saturating_sub(n)
        };
        tail = next;
    }
    Some(row.min(last))
}
