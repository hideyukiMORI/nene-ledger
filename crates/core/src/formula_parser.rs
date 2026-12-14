//! 字句の並びを式の木にする（ADR 0046 の決定 2・3）。
//!
//! 強さの順は、頭の `-` ＞ `*` `/` ＞ `+` `-` ＞ `&` ＞ 比較。同じ強さは左から。値の種類の検査（真偽を数に使わない・
//! 比べられない組）はここで済ませ、打った時点で断る。

use alloc::boxed::Box;
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;

use crate::formula_comparison::FormulaComparison;
use crate::formula_error::FormulaError;
use crate::formula_expr::FormulaExpr;
use crate::formula_fault::FormulaFault;
use crate::formula_function::FormulaFunction;
use crate::formula_kind::FormulaKind;
use crate::formula_operator::FormulaOperator;
use crate::formula_scanner::Spanned;
use crate::formula_token::FormulaToken;
use crate::number_reading::read_number;
use crate::ratio::Ratio;

/// 括弧と関数と頭の `-` の入れ子の上限（ADR 0046 の決定 6）。
pub const MAX_FORMULA_DEPTH: usize = 32;

/// 読んだ式の部分と、その値の種類。
type Parsed = Result<(FormulaExpr, FormulaKind), FormulaError>;

/// 字句の並びを頭から読む。
#[derive(Debug)]
pub struct FormulaParser<'a> {
    tokens: &'a [Spanned],
    headers: &'a [String],
    added: Option<(&'a BTreeMap<String, usize>, usize)>,
    position: usize,
    depth: usize,
    end: usize,
}

/// 比較の字句の比べ方。
fn comparison_of(token: &FormulaToken) -> Option<FormulaComparison> {
    match token {
        FormulaToken::Equal => Some(FormulaComparison::Equal),
        FormulaToken::NotEqual => Some(FormulaComparison::NotEqual),
        FormulaToken::Less => Some(FormulaComparison::Less),
        FormulaToken::Greater => Some(FormulaComparison::Greater),
        FormulaToken::LessOrEqual => Some(FormulaComparison::LessOrEqual),
        FormulaToken::GreaterOrEqual => Some(FormulaComparison::GreaterOrEqual),
        FormulaToken::Number(..)
        | FormulaToken::Text(_)
        | FormulaToken::Column(_)
        | FormulaToken::Name(_)
        | FormulaToken::Open
        | FormulaToken::Close
        | FormulaToken::Comma
        | FormulaToken::Plus
        | FormulaToken::Minus
        | FormulaToken::Star
        | FormulaToken::Slash
        | FormulaToken::Ampersand
        | FormulaToken::Caret
        | FormulaToken::Percent => None,
    }
}

/// 関数 `function` に、種類が `kinds` の引数を渡したときの結果の種類。種類が合わなければ `None`。
fn call_kind(function: FormulaFunction, kinds: &[FormulaKind]) -> Option<FormulaKind> {
    let truths = kinds
        .iter()
        .filter(|kind| **kind == FormulaKind::Truth)
        .count();
    match function {
        FormulaFunction::If => match kinds {
            [FormulaKind::Truth, yes, no] => yes.merged(*no),
            _ => None,
        },
        FormulaFunction::And | FormulaFunction::Or | FormulaFunction::Not => {
            (truths == kinds.len()).then_some(FormulaKind::Truth)
        }
        FormulaFunction::Round | FormulaFunction::RoundDown | FormulaFunction::RoundUp => {
            (truths == 0).then_some(FormulaKind::Number)
        }
        FormulaFunction::Nz if truths > 0 => None,
        FormulaFunction::Nz => {
            let fallback = kinds.get(1).copied().unwrap_or(FormulaKind::Number);
            kinds.first()?.merged(fallback)
        }
        FormulaFunction::Left => (truths == 0).then_some(FormulaKind::Text),
    }
}

/// 数の字句 `digits`（と後ろの `%`）の値。
fn literal(digits: &str, percent: bool) -> Option<Ratio> {
    let number = Ratio::from_decimal(read_number(digits)?)?;
    if percent {
        number.checked_div(Ratio::new(100, 1)?)
    } else {
        Some(number)
    }
}

impl<'a> FormulaParser<'a> {
    /// 字句 `tokens`（式の長さは `end` 文字）を、列の名前 `headers`（見出しが無ければ空の名前を列の数だけ）で読む。
    ///
    /// # Errors
    ///
    /// 読めなければ、その位置と理由。
    pub fn parse(
        tokens: &'a [Spanned],
        headers: &'a [String],
        end: usize,
    ) -> Result<(FormulaExpr, FormulaKind), FormulaError> {
        Self::parse_with_columns(tokens, headers, end, None)
    }

    pub(crate) fn parse_with_columns(
        tokens: &'a [Spanned],
        headers: &'a [String],
        end: usize,
        added: Option<(&'a BTreeMap<String, usize>, usize)>,
    ) -> Parsed {
        let mut parser = Self {
            added,
            tokens,
            headers,
            position: 0,
            depth: 0,
            end,
        };
        // 式の頭の `=` は、あっても無くてもよい。
        if parser.peek() == Some(&FormulaToken::Equal) {
            parser.position = 1;
        }
        if parser.peek().is_none() {
            return Err(FormulaError::new(parser.at(), FormulaFault::Empty));
        }
        let parsed = parser.comparison()?;
        match parser.peek() {
            None => Ok(parsed),
            Some(_) => Err(parser.unexpected()),
        }
    }

    /// いまの字句。
    fn peek(&self) -> Option<&'a FormulaToken> {
        self.tokens.get(self.position).map(|(_, token)| token)
    }

    /// いまの字句の位置（式の終わりなら、式の長さ）。
    fn at(&self) -> usize {
        self.tokens
            .get(self.position)
            .map_or(self.end, |(at, _)| *at)
    }

    /// 1 つ進む。
    fn advance(&mut self) {
        self.position = self.position.saturating_add(1);
    }

    /// いまの字句をここに置けない、という誤り。使えない記号は、その理由で言う。
    fn unexpected(&self) -> FormulaError {
        let fault = match self.peek() {
            Some(FormulaToken::Caret) => FormulaFault::Power,
            Some(FormulaToken::Percent) => FormulaFault::Percent,
            Some(_) | None => FormulaFault::Unexpected,
        };
        FormulaError::new(self.at(), fault)
    }

    /// いまの字句が `token` なら進む。違えば誤り。
    fn expect(&mut self, token: &FormulaToken) -> Result<(), FormulaError> {
        if self.peek() == Some(token) {
            self.advance();
            Ok(())
        } else {
            Err(self.unexpected())
        }
    }

    /// 入れ子を 1 段深くして `read` を呼ぶ。深すぎれば断る。
    fn nested(&mut self, read: fn(&mut Self) -> Parsed) -> Parsed {
        if self.depth >= MAX_FORMULA_DEPTH {
            return Err(FormulaError::new(self.at(), FormulaFault::TooDeep));
        }
        self.depth = self.depth.saturating_add(1);
        let parsed = read(self);
        self.depth = self.depth.saturating_sub(1);
        parsed
    }

    /// 比較（いちばん弱い）。続けては書けない。
    fn comparison(&mut self) -> Parsed {
        let (left, left_kind) = self.concat()?;
        let at = self.at();
        let Some(comparison) = self.peek().and_then(comparison_of) else {
            return Ok((left, left_kind));
        };
        self.advance();
        let (right, right_kind) = self.concat()?;
        if self.peek().and_then(comparison_of).is_some() {
            return Err(FormulaError::new(self.at(), FormulaFault::Chain));
        }
        let numeric = left_kind
            .compared(right_kind, comparison)
            .ok_or(FormulaError::new(at, FormulaFault::Compare))?;
        let expr = FormulaExpr::Compare((comparison, numeric), Box::new(left), Box::new(right));
        Ok((expr, FormulaKind::Truth))
    }

    /// 連結 `&`。
    fn concat(&mut self) -> Parsed {
        let mut left = self.additive()?;
        while self.peek() == Some(&FormulaToken::Ampersand) {
            left = self.binary(left, FormulaOperator::Concat, Self::additive)?;
        }
        Ok(left)
    }

    /// `+` と `-`。
    fn additive(&mut self) -> Parsed {
        let mut left = self.term()?;
        loop {
            let operator = match self.peek() {
                Some(FormulaToken::Plus) => FormulaOperator::Add,
                Some(FormulaToken::Minus) => FormulaOperator::Subtract,
                Some(_) | None => return Ok(left),
            };
            left = self.binary(left, operator, Self::term)?;
        }
    }

    /// `*` と `/`。
    fn term(&mut self) -> Parsed {
        let mut left = self.unary()?;
        loop {
            let operator = match self.peek() {
                Some(FormulaToken::Star) => FormulaOperator::Multiply,
                Some(FormulaToken::Slash) => FormulaOperator::Divide,
                Some(_) | None => return Ok(left),
            };
            left = self.binary(left, operator, Self::unary)?;
        }
    }

    /// いまの演算の字句を読み、`read` で右を読んで、左 `left` とつなぐ。真偽は四則にも連結にも使えない。
    fn binary(
        &mut self,
        left: (FormulaExpr, FormulaKind),
        operator: FormulaOperator,
        read: fn(&mut Self) -> Parsed,
    ) -> Parsed {
        let at = self.at();
        self.advance();
        let (right, right_kind) = read(self)?;
        if left.1 == FormulaKind::Truth || right_kind == FormulaKind::Truth {
            return Err(FormulaError::new(at, FormulaFault::Truth));
        }
        let kind = match operator {
            FormulaOperator::Concat => FormulaKind::Text,
            FormulaOperator::Add
            | FormulaOperator::Subtract
            | FormulaOperator::Multiply
            | FormulaOperator::Divide => FormulaKind::Number,
        };
        let expr = FormulaExpr::Binary(operator, Box::new(left.0), Box::new(right));
        Ok((expr, kind))
    }

    /// 頭の `-`（四則より強い）。
    fn unary(&mut self) -> Parsed {
        if self.peek() != Some(&FormulaToken::Minus) {
            return self.postfix();
        }
        let at = self.at();
        self.advance();
        let (inner, kind) = self.nested(Self::unary)?;
        if kind == FormulaKind::Truth {
            return Err(FormulaError::new(at, FormulaFault::Truth));
        }
        Ok((FormulaExpr::Negate(Box::new(inner)), FormulaKind::Number))
    }

    /// 値と、その後ろに置けない記号（`%` は数の字句にだけ付く・`^` は使えない）。
    fn postfix(&mut self) -> Parsed {
        let parsed = self.primary()?;
        match self.peek() {
            Some(FormulaToken::Percent | FormulaToken::Caret) => Err(self.unexpected()),
            Some(_) | None => Ok(parsed),
        }
    }

    /// 列・数・文字列・真偽・関数・括弧。
    fn primary(&mut self) -> Parsed {
        let at = self.at();
        let Some(token) = self.peek() else {
            return Err(self.unexpected());
        };
        match token {
            FormulaToken::Number(digits, percent) => {
                self.advance();
                let number = literal(digits, *percent)
                    .ok_or(FormulaError::new(at, FormulaFault::BadNumber))?;
                Ok((FormulaExpr::Number(number), FormulaKind::Number))
            }
            FormulaToken::Text(text) => {
                self.advance();
                Ok((FormulaExpr::Text(text.clone()), FormulaKind::Text))
            }
            FormulaToken::Column(name) => {
                self.advance();
                let column = self
                    .column(name)
                    .map_err(|fault| FormulaError::new(at, fault))?;
                Ok((FormulaExpr::Column(column), FormulaKind::Cell))
            }
            FormulaToken::Name(name) => {
                self.advance();
                self.named(name, at)
            }
            FormulaToken::Open => {
                self.advance();
                let parsed = self.nested(Self::comparison)?;
                self.expect(&FormulaToken::Close)?;
                Ok(parsed)
            }
            FormulaToken::Close
            | FormulaToken::Comma
            | FormulaToken::Plus
            | FormulaToken::Minus
            | FormulaToken::Star
            | FormulaToken::Slash
            | FormulaToken::Ampersand
            | FormulaToken::Equal
            | FormulaToken::NotEqual
            | FormulaToken::Less
            | FormulaToken::Greater
            | FormulaToken::LessOrEqual
            | FormulaToken::GreaterOrEqual
            | FormulaToken::Caret
            | FormulaToken::Percent => Err(self.unexpected()),
        }
    }

    /// 名前 `name`（位置 `at`）の値：`TRUE`・`FALSE` か、関数の呼び出し。
    fn named(&mut self, name: &str, at: usize) -> Parsed {
        match name {
            "TRUE" => return Ok((FormulaExpr::Truth(true), FormulaKind::Truth)),
            "FALSE" => return Ok((FormulaExpr::Truth(false), FormulaKind::Truth)),
            _ => {}
        }
        let function = FormulaFunction::named(name)
            .ok_or(FormulaError::new(at, FormulaFault::UnknownFunction))?;
        self.expect(&FormulaToken::Open)?;
        let mut arguments = Vec::new();
        let mut kinds = Vec::new();
        while self.peek() != Some(&FormulaToken::Close) {
            if !arguments.is_empty() {
                self.expect(&FormulaToken::Comma)?;
            }
            let (argument, kind) = self.nested(Self::comparison)?;
            arguments.push(argument);
            kinds.push(kind);
        }
        self.advance();
        let (least, most) = function.arity();
        if arguments.len() < least || arguments.len() > most {
            return Err(FormulaError::new(at, FormulaFault::Arguments));
        }
        let kind = call_kind(function, &kinds).ok_or(FormulaError::new(at, FormulaFault::Truth))?;
        Ok((FormulaExpr::Call(function, arguments), kind))
    }

    /// `[…]` の中身 `name` が指す列（0 始まり）。名前が先で、無ければ `@名前`（Excel のテーブルの書き方）と
    /// `#番号`（左から数えた番号）として読む。
    fn column(&self, name: &str) -> Result<usize, FormulaFault> {
        // 従来のファイルで既に解決できた [#2] や [@単価] を後続の同名列で隠さない。
        let visible = self.added.map_or(self.headers.len(), |(_, before)| before);
        if let Some(column) = self.resolve(name, visible)? {
            return Ok(column);
        }
        let (added, _) = self.added.ok_or(FormulaFault::UnknownColumn)?;
        self.resolve(name, self.headers.len().saturating_add(added.len()))?
            .ok_or(FormulaFault::UnknownColumn)
    }

    fn resolve(&self, name: &str, limit: usize) -> Result<Option<usize>, FormulaFault> {
        if let Some(found) = self.column_named(name, limit)? {
            return Ok(Some(found));
        }
        if let Some(rest) = name.strip_prefix('@') {
            return self.column_named(rest, limit);
        }
        Ok(name
            .strip_prefix('#')
            .and_then(|digits| digits.parse::<usize>().ok())
            .and_then(|number| number.checked_sub(1))
            .filter(|index| *index < limit))
    }

    /// 名前がちょうど `name` の列。無ければ `None`、2 つ以上あれば誤り。空の名前は指せない。
    fn column_named(&self, name: &str, limit: usize) -> Result<Option<usize>, FormulaFault> {
        if name.is_empty() {
            return Ok(None);
        }
        if let Some((added, _)) = self.added
            && let Some(&index) = added.get(name)
        {
            return Ok((index < limit).then_some(index));
        }
        let mut found = self
            .headers
            .iter()
            .enumerate()
            .filter(|(_, header)| header.as_str() == name)
            .map(|(index, _)| index);
        let first = found.next();
        if found.next().is_some() {
            return Err(FormulaFault::AmbiguousColumn);
        }
        Ok(first)
    }
}
