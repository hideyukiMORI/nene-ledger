//! 式の木を 1 行で評価する（ADR 0046 の決定 3〜5）。
//!
//! 列の値はいつも文字列で、数として使われた所でだけ数として読む。読めない・0 で割った・桁あふれは、誤りの字を
//! 作らずに理由を返す（その行の結果は空になる）。`IF` は選んだ側だけ、`AND` / `OR` は決まる所までしか評価しない。

use alloc::borrow::ToOwned;
use alloc::string::String;

use crate::formula_blank::FormulaBlank;
use crate::formula_comparison::FormulaComparison;
use crate::formula_expr::FormulaExpr;
use crate::formula_function::FormulaFunction;
use crate::formula_number::{is_blank, read};
use crate::formula_operator::FormulaOperator;
use crate::formula_value::FormulaValue;
use crate::ratio::Ratio;
use crate::round_mode::RoundMode;

/// 評価の結果。値か、空にする理由。
type Evaluated = Result<FormulaValue, FormulaBlank>;

type CellLookup<'row, 'text> = &'row dyn Fn(usize) -> Option<&'text str>;

/// 式 `expr` を、行 `row`（「セルが無い」所は `None`）で評価する。列の値の `%` を読み替えたら `percent` を立てる。
///
/// # Errors
///
/// その行の結果を空にする理由。
pub fn evaluate(expr: &FormulaExpr, row: &[Option<&str>], percent: &mut bool) -> Evaluated {
    evaluate_with(expr, &|index| row.get(index).copied().flatten(), percent)
}

pub(crate) fn evaluate_with(
    expr: &FormulaExpr,
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Evaluated {
    match expr {
        FormulaExpr::Column(index) => {
            let cell = row(*index).unwrap_or("");
            Ok(FormulaValue::Text(cell.to_owned()))
        }
        FormulaExpr::Number(number) => Ok(FormulaValue::Number(*number)),
        FormulaExpr::Text(text) => Ok(FormulaValue::Text(text.clone())),
        FormulaExpr::Truth(truth) => Ok(FormulaValue::Truth(*truth)),
        FormulaExpr::Negate(inner) => number(inner, row, percent)?
            .checked_neg()
            .map(FormulaValue::Number)
            .ok_or(FormulaBlank::Overflow),
        FormulaExpr::Binary(operator, left, right) => {
            binary(*operator, (left, right), row, percent)
        }
        FormulaExpr::Compare(how, left, right) => compare(*how, (left, right), row, percent),
        FormulaExpr::Call(function, arguments) => call(*function, arguments, row, percent),
    }
}

/// 値を書く字にする。数は素の数（小数点以下 10 桁で四捨五入）、真偽は `TRUE` / `FALSE`。
///
/// # Errors
///
/// 数が書ける桁に収まらなければ [`FormulaBlank::Overflow`]。
pub fn written(value: FormulaValue) -> Result<String, FormulaBlank> {
    match value {
        FormulaValue::Text(text) => Ok(text),
        FormulaValue::Number(number) => number.to_plain().ok_or(FormulaBlank::Overflow),
        FormulaValue::Truth(true) => Ok("TRUE".to_owned()),
        FormulaValue::Truth(false) => Ok("FALSE".to_owned()),
    }
}

/// 式 `expr` の値を数として使う。
fn number(
    expr: &FormulaExpr,
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Result<Ratio, FormulaBlank> {
    match evaluate_with(expr, row, percent)? {
        FormulaValue::Number(number) => Ok(number),
        FormulaValue::Text(text) => {
            let (number, rate) = read(&text)?;
            *percent |= rate;
            Ok(number)
        }
        // 真偽を数に使う式は、読む時点で断っている。
        FormulaValue::Truth(_) => Err(FormulaBlank::Argument),
    }
}

/// 式 `expr` の値を文字列として使う。
fn text(
    expr: &FormulaExpr,
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Result<String, FormulaBlank> {
    written(evaluate_with(expr, row, percent)?)
}

/// 式 `expr` の値を条件として使う。
fn truth(
    expr: &FormulaExpr,
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Result<bool, FormulaBlank> {
    match evaluate_with(expr, row, percent)? {
        FormulaValue::Truth(truth) => Ok(truth),
        // 条件に真偽でない値を置く式は、読む時点で断っている。
        FormulaValue::Text(_) | FormulaValue::Number(_) => Err(FormulaBlank::Argument),
    }
}

/// 四則と連結。
fn binary(
    operator: FormulaOperator,
    (left, right): (&FormulaExpr, &FormulaExpr),
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Evaluated {
    if operator == FormulaOperator::Concat {
        let mut joined = text(left, row, percent)?;
        joined.push_str(&text(right, row, percent)?);
        return Ok(FormulaValue::Text(joined));
    }
    let first = number(left, row, percent)?;
    let second = number(right, row, percent)?;
    let result = match operator {
        FormulaOperator::Add => first.checked_add(second),
        FormulaOperator::Subtract => first.checked_sub(second),
        FormulaOperator::Multiply => first.checked_mul(second),
        FormulaOperator::Divide if second.is_zero() => return Err(FormulaBlank::DivideByZero),
        FormulaOperator::Divide => first.checked_div(second),
        // 連結は上で済ませている。
        FormulaOperator::Concat => None,
    };
    result
        .map(FormulaValue::Number)
        .ok_or(FormulaBlank::Overflow)
}

/// 比較。数で比べるか字で比べるかは、読む時点で決まっている。
fn compare(
    (comparison, numeric): (FormulaComparison, bool),
    (left, right): (&FormulaExpr, &FormulaExpr),
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Evaluated {
    let ordering = if numeric {
        let first = number(left, row, percent)?;
        let second = number(right, row, percent)?;
        first.checked_cmp(second).ok_or(FormulaBlank::Overflow)?
    } else {
        text(left, row, percent)?.cmp(&text(right, row, percent)?)
    };
    Ok(FormulaValue::Truth(comparison.holds(ordering)))
}

/// 関数の呼び出し。
fn call(
    function: FormulaFunction,
    arguments: &[FormulaExpr],
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Evaluated {
    match function {
        FormulaFunction::If => {
            let [condition, yes, no] = arguments else {
                return Err(FormulaBlank::Argument);
            };
            let chosen = if truth(condition, row, percent)? {
                yes
            } else {
                no
            };
            evaluate_with(chosen, row, percent)
        }
        FormulaFunction::And => every(arguments, false, row, percent),
        FormulaFunction::Or => every(arguments, true, row, percent),
        FormulaFunction::Not => {
            let condition = arguments.first().ok_or(FormulaBlank::Argument)?;
            Ok(FormulaValue::Truth(!truth(condition, row, percent)?))
        }
        FormulaFunction::Round => rounded(RoundMode::Half, arguments, row, percent),
        FormulaFunction::RoundDown => rounded(RoundMode::Down, arguments, row, percent),
        FormulaFunction::RoundUp => rounded(RoundMode::Up, arguments, row, percent),
        FormulaFunction::Nz => replaced(arguments, row, percent),
        FormulaFunction::Left => left_part(arguments, row, percent),
    }
}

/// `AND`（`stop` が偽）と `OR`（`stop` が真）。左から見て、`stop` と同じ値が出た所で止める。
fn every(
    arguments: &[FormulaExpr],
    stop: bool,
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Evaluated {
    for argument in arguments {
        if truth(argument, row, percent)? == stop {
            return Ok(FormulaValue::Truth(stop));
        }
    }
    Ok(FormulaValue::Truth(!stop))
}

/// `ROUND`・`ROUNDDOWN`・`ROUNDUP`。桁の小数部は 0 へ向けて捨てる。
fn rounded(
    mode: RoundMode,
    arguments: &[FormulaExpr],
    row: CellLookup<'_, '_>,
    percent: &mut bool,
) -> Evaluated {
    let [value, places] = arguments else {
        return Err(FormulaBlank::Argument);
    };
    let value = number(value, row, percent)?;
    let places = number(places, row, percent)?.truncated();
    value
        .rounded(places, mode)
        .map(FormulaValue::Number)
        .ok_or(FormulaBlank::Overflow)
}

/// `NZ`。値が空（空白だけを含む）なら代わり（省けば 0）、そうでなければ値をそのまま。
fn replaced(arguments: &[FormulaExpr], row: CellLookup<'_, '_>, percent: &mut bool) -> Evaluated {
    let first = arguments.first().ok_or(FormulaBlank::Argument)?;
    let value = evaluate_with(first, row, percent)?;
    let blank = match &value {
        FormulaValue::Text(text) => is_blank(text),
        FormulaValue::Number(_) | FormulaValue::Truth(_) => false,
    };
    match (blank, arguments.get(1)) {
        (false, _) => Ok(value),
        (true, Some(fallback)) => evaluate_with(fallback, row, percent),
        (true, None) => Ok(FormulaValue::Number(Ratio::ZERO)),
    }
}

/// `LEFT`。頭から数えた字（Unicode の 1 文字を 1 字と数える・分割の固定幅と同じ）。字の数を省けば 1。
fn left_part(arguments: &[FormulaExpr], row: CellLookup<'_, '_>, percent: &mut bool) -> Evaluated {
    let first = arguments.first().ok_or(FormulaBlank::Argument)?;
    let whole = text(first, row, percent)?;
    let count = match arguments.get(1) {
        Some(count) => number(count, row, percent)?.truncated(),
        None => 1,
    };
    if count < 0 {
        return Err(FormulaBlank::Argument);
    }
    let count = usize::try_from(count).unwrap_or(usize::MAX);
    Ok(FormulaValue::Text(whole.chars().take(count).collect()))
}
