//! 表の置換に渡す :s と :%s。区切りをエスケープでき、空の置換先は削除を表す。
use alloc::string::String;
use nene_ledger_core::{find_options::FindOptions, find_query::FindQuery};

/// 置換先と照合条件、表全体を対象にするか。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VimSubstitute {
    query: FindQuery,
    replacement: String,
    table: bool,
}

fn field(input: &str, delimiter: char) -> Option<(String, &str)> {
    let mut output = String::new();
    let mut chars = input.chars();
    while let Some(ch) = chars.next() {
        if ch == delimiter {
            return Some((output, chars.as_str()));
        }
        if ch == '\\' {
            let next = chars.next()?;
            if next != delimiter && next != '\\' {
                output.push(ch);
            }
            output.push(next);
        } else {
            output.push(ch);
        }
    }
    None
}

impl VimSubstitute {
    /// g はセル内全部、i は大小を区別しない、r は Ledger の正規表現。
    #[must_use]
    pub fn parse(input: &str, previous: Option<&FindQuery>) -> Option<Self> {
        let input = input.strip_prefix(':')?;
        let table = input.starts_with('%');
        let input = input.strip_prefix('%').unwrap_or(input).strip_prefix('s')?;
        let mut chars = input.chars();
        let delimiter = chars
            .next()
            .filter(|c| c.is_ascii_punctuation() && *c != '\\')?;
        let (pattern, tail) = field(chars.as_str(), delimiter)?;
        let (replacement, flags) = field(tail, delimiter)?;
        if !flags.chars().all(|c| matches!(c, 'g' | 'i' | 'I' | 'r')) {
            return None;
        }
        let mut options = FindOptions::standard().toggled_width();
        if !flags.contains('i') {
            options = options.matching_case();
        }
        if flags.contains('r') {
            options = options.toggled_regex();
        }
        let mut query = if pattern.is_empty() {
            previous?.clone()
        } else {
            FindQuery::new(&pattern, options)
        };
        if query.is_broken() || query.is_empty() {
            return None;
        }
        query = query.replacing_first(!flags.contains('g'));
        Some(Self {
            query,
            replacement,
            table,
        })
    }

    /// 照合条件、置換先、表全体の指定。
    #[must_use]
    pub fn into_parts(self) -> (FindQuery, String, bool) {
        (self.query, self.replacement, self.table)
    }
}

#[cfg(test)]
mod tests {
    use super::VimSubstitute;

    #[test]
    fn vim_flags_and_escaped_delimiter() {
        let command = VimSubstitute::parse(r":%s/a\/b/x/gi", None).unwrap();
        let (query, to, table) = command.into_parts();
        assert!(table);
        assert_eq!(query.replaced("A/B a/b", &to).as_deref(), Some("x x"));
        let repeat = VimSubstitute::parse(":s///", Some(&query)).unwrap();
        let (first, empty, whole) = repeat.into_parts();
        assert!(!whole);
        assert_eq!(first.replaced("a/b a/b", &empty).as_deref(), Some(" a/b"));
    }

    #[test]
    fn vim_regex_and_invalid_commands() {
        let command = VimSubstitute::parse(":s#[0-9]+#x#r", None).unwrap();
        let (query, to, _) = command.into_parts();
        assert_eq!(query.replaced("12 34", &to).as_deref(), Some("x 34"));
        for invalid in [":s//x/", ":s/a/b", ":s/a/b/c", ":%s/[/x/r"] {
            assert!(VimSubstitute::parse(invalid, None).is_none());
        }
    }
}
