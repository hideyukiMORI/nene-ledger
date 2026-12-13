//! 式を字句に切る（ADR 0046 の決定 2）。
//!
//! 全角の数字・記号・英字は半角と同じに読む（日本語の入力のまま打てる）。文字列と列の名前の中身は打ったとおり。

use alloc::string::String;
use alloc::vec::Vec;

use crate::formula_error::FormulaError;
use crate::formula_fault::FormulaFault;
use crate::formula_token::FormulaToken;

/// 式の長さの上限（文字の数・ADR 0046 の決定 6）。
pub const MAX_FORMULA_CHARS: usize = 1_000;

/// 位置（0 始まりの文字の番号）つきの字句。
pub type Spanned = (usize, FormulaToken);

/// 式の字を頭から読む走査。
#[derive(Debug)]
pub struct FormulaScanner {
    characters: Vec<char>,
    position: usize,
}

/// 全角の ASCII・全角の空白・`×` `÷` `、` `−` を、半角の字として読む。
fn narrow(character: char) -> char {
    match character {
        '\u{FF01}'..='\u{FF5E}' => {
            char::from_u32(u32::from(character).saturating_sub(0xFEE0)).unwrap_or(character)
        }
        '\u{3000}' => ' ',
        '×' => '*',
        '÷' => '/',
        '、' => ',',
        '\u{2212}' => '-',
        other => other,
    }
}

/// 1 字の記号の字句。
fn symbol(character: char) -> Option<FormulaToken> {
    Some(match character {
        '(' => FormulaToken::Open,
        ')' => FormulaToken::Close,
        ',' => FormulaToken::Comma,
        '+' => FormulaToken::Plus,
        '-' => FormulaToken::Minus,
        '*' => FormulaToken::Star,
        '/' => FormulaToken::Slash,
        '&' => FormulaToken::Ampersand,
        '=' => FormulaToken::Equal,
        '^' => FormulaToken::Caret,
        '%' => FormulaToken::Percent,
        _ => return None,
    })
}

impl FormulaScanner {
    /// 式 `text` を字句に切る。
    ///
    /// # Errors
    ///
    /// 長すぎる・閉じていない文字列や列・置けない字があれば、その位置と理由。
    pub fn scan(text: &str) -> Result<Vec<Spanned>, FormulaError> {
        // 上限を超えたことが分かる 1 字だけ余分に読み、長い貼り付けを丸ごと複製しない。
        let characters: Vec<char> = text
            .chars()
            .take(MAX_FORMULA_CHARS.saturating_add(1))
            .collect();
        if characters.len() > MAX_FORMULA_CHARS {
            return Err(FormulaError::new(MAX_FORMULA_CHARS, FormulaFault::TooLong));
        }
        let mut scanner = Self {
            characters,
            position: 0,
        };
        let mut tokens = Vec::new();
        while let Some(character) = scanner.peek() {
            if character.is_whitespace() {
                scanner.position = scanner.position.saturating_add(1);
            } else {
                let at = scanner.position;
                tokens.push((at, scanner.token(character)?));
            }
        }
        Ok(tokens)
    }

    /// いまの位置の字（半角にしたもの）。
    fn peek(&self) -> Option<char> {
        self.characters.get(self.position).copied().map(narrow)
    }

    /// いまの位置の字を、打ったとおりに取って進む。
    fn take_raw(&mut self) -> Option<char> {
        let character = self.characters.get(self.position).copied()?;
        self.position = self.position.saturating_add(1);
        Some(character)
    }

    /// `first` で始まる字句を 1 つ読む。
    fn token(&mut self, first: char) -> Result<FormulaToken, FormulaError> {
        let at = self.position;
        match first {
            '"' => self
                .quoted('"', FormulaFault::UnclosedText)
                .map(FormulaToken::Text),
            '[' => self
                .quoted(']', FormulaFault::UnclosedColumn)
                .map(FormulaToken::Column),
            '<' | '>' => Ok(self.angle(first)),
            _ if first.is_ascii_digit() || first == '.' => Ok(self.number()),
            _ if first.is_ascii_alphabetic() => Ok(FormulaToken::Name(self.name())),
            _ => {
                self.position = at.saturating_add(1);
                symbol(first).ok_or(FormulaError::new(at, FormulaFault::Unexpected))
            }
        }
    }

    /// 閉じの字 `close` までの中身。`close` を 2 つ続けると、中身の 1 字になる。
    fn quoted(&mut self, close: char, fault: FormulaFault) -> Result<String, FormulaError> {
        let at = self.position;
        self.position = at.saturating_add(1);
        let mut content = String::new();
        loop {
            let unclosed = FormulaError::new(at, fault);
            let raw = self.take_raw().ok_or(unclosed)?;
            if narrow(raw) != close {
                content.push(raw);
            } else if self.peek() == Some(close) {
                content.push(self.take_raw().ok_or(unclosed)?);
            } else {
                return Ok(content);
            }
        }
    }

    /// `<` `>` と、続く `=` `>`。
    fn angle(&mut self, first: char) -> FormulaToken {
        self.position = self.position.saturating_add(1);
        let token = match (first, self.peek()) {
            ('<', Some('>')) => FormulaToken::NotEqual,
            ('<', Some('=')) => FormulaToken::LessOrEqual,
            ('>', Some('=')) => FormulaToken::GreaterOrEqual,
            ('<', _) => return FormulaToken::Less,
            _ => return FormulaToken::Greater,
        };
        self.position = self.position.saturating_add(1);
        token
    }

    /// 数字と小数点の並びと、直後の `%`。
    fn number(&mut self) -> FormulaToken {
        let mut digits = String::new();
        while let Some(character) = self.peek().filter(|c| c.is_ascii_digit() || *c == '.') {
            digits.push(character);
            self.position = self.position.saturating_add(1);
        }
        let percent = self.peek() == Some('%');
        if percent {
            self.position = self.position.saturating_add(1);
        }
        FormulaToken::Number(digits, percent)
    }

    /// 英字で始まる名前（大文字にする）。
    fn name(&mut self) -> String {
        let mut name = String::new();
        while let Some(character) = self.peek().filter(char::is_ascii_alphanumeric) {
            name.push(character.to_ascii_uppercase());
            self.position = self.position.saturating_add(1);
        }
        name
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::borrow::ToOwned;

    fn tokens(text: &str) -> Vec<FormulaToken> {
        FormulaScanner::scan(text)
            .unwrap()
            .into_iter()
            .map(|(_, token)| token)
            .collect()
    }

    fn fault(text: &str) -> (usize, FormulaFault) {
        let error = FormulaScanner::scan(text).unwrap_err();
        (error.at(), error.fault())
    }

    #[test]
    fn full_width_input_reads_like_half_width() {
        let half = tokens(r#"=ROUND([単価]*1.1, 0)&"円"<>IF(1<=2,3>=4,5<6>7)"#);
        let full = tokens(
            "＝ｒｏｕｎｄ（［単価］×１．１、　０）＆＂円＂＜＞ＩＦ（１＜＝２，３＞＝４，５＜６＞７）",
        );
        assert_eq!(half, full);
        assert_eq!(half.first(), Some(&FormulaToken::Equal));
        assert!(half.contains(&FormulaToken::Name("ROUND".to_owned())));
        assert!(half.contains(&FormulaToken::Column("単価".to_owned())));
        assert!(half.contains(&FormulaToken::Number("1.1".to_owned(), false)));
        assert!(half.contains(&FormulaToken::NotEqual));
    }

    #[test]
    fn quoted_content_is_kept_as_typed() {
        assert_eq!(
            tokens(r#""a ""b"" ＋１" [税]]率] [ Ａ ]"#),
            [
                FormulaToken::Text("a \"b\" ＋１".to_owned()),
                FormulaToken::Column("税]率".to_owned()),
                FormulaToken::Column(" Ａ ".to_owned()),
            ]
        );
        assert_eq!(
            tokens("110% 8％ 5 % ÷ ^"),
            [
                FormulaToken::Number("110".to_owned(), true),
                FormulaToken::Number("8".to_owned(), true),
                FormulaToken::Number("5".to_owned(), false),
                FormulaToken::Percent,
                FormulaToken::Slash,
                FormulaToken::Caret,
            ]
        );
    }

    #[test]
    fn length_limit_counts_characters_before_reporting_syntax() {
        let mut text = "　".repeat(MAX_FORMULA_CHARS);
        assert!(tokens(&text).is_empty());
        text.push('１');
        assert_eq!(fault(&text), (MAX_FORMULA_CHARS, FormulaFault::TooLong));
        text.insert(0, '#');
        assert_eq!(fault(&text), (MAX_FORMULA_CHARS, FormulaFault::TooLong));
    }

    #[test]
    fn broken_input_names_the_place() {
        assert_eq!(fault(r#"1+"abc"#), (2, FormulaFault::UnclosedText));
        assert_eq!(fault("[金額"), (0, FormulaFault::UnclosedColumn));
        assert_eq!(fault("1 # 2"), (2, FormulaFault::Unexpected));
        assert_eq!(fault("1+金額"), (2, FormulaFault::Unexpected));
        let long = "1".repeat(MAX_FORMULA_CHARS.saturating_add(1));
        assert_eq!(fault(&long), (MAX_FORMULA_CHARS, FormulaFault::TooLong));
        assert!(tokens("  ").is_empty());
    }
}
