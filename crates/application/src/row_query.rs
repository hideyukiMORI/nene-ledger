//! 操作欄の並べ替えと絞り込み。表の列番号は 1 始まりで受け取る（ADR 0040）。
use crate::check_tally::CheckTally;
use crate::matching_rows::MatchingRows;
use crate::query_results::QueryResults;
use alloc::collections::BTreeSet;
use alloc::string::String;
use alloc::vec::Vec;
use nene_ledger_core::column_id::ColumnId;
use nene_ledger_core::comparison::Comparison;
use nene_ledger_core::date_order::DateOrder;
use nene_ledger_core::filter::Filter;
use nene_ledger_core::filter_condition::FilterCondition;
use nene_ledger_core::filter_test::FilterTest;
use nene_ledger_core::find_options::FindOptions;
use nene_ledger_core::find_query::FindQuery;
use nene_ledger_core::run_entry::RunEntry;
use nene_ledger_core::sort_column::SortColumn;
use nene_ledger_core::sort_direction::SortDirection;
use nene_ledger_core::sort_spec::SortSpec;

/// 結果の各行には表の行番号だけを残す。
#[derive(Debug)]
pub struct RowQuery {
    duplicates: Option<alloc::boxed::Box<crate::duplicate_rows::DuplicateRows>>,
    distinct: Option<(usize, crate::column_values::ColumnValues)>,
    input: String,
    filter: Filter,
    sort: Option<SortSpec>,
    rows: BTreeSet<RunEntry>,
    /// 並べ替えがなければ空の鍵を持たず、保存順のまま結果に渡す。
    positions: Vec<u64>,
    checks: Vec<crate::column_check::ColumnCheck>,
    unique_slot: Option<usize>,
    /// 検査の規則をまとめた条件の位置と、ほかの条件を満たして検査した行数（GitHub #1406）。
    check_slot: Option<usize>,
    examined: u64,
    /// 検査のときに渡された行の数（対象外を含む）。
    visited: u64,
    /// 検査のときに違反のあった行の数。
    flagged: u64,
    ordered_limit: Option<u64>,
    matches: Option<MatchingRows>,
    out_of_order: bool,
    /// 渡された順のまま残す（組の明細。表示の並べ替えを保つ）。
    as_given: bool,
    remaining: usize,
    unreadable: u64,
}

pub(crate) fn method(word: &str) -> Option<Comparison> {
    match word {
        "text" => Some(Comparison::Text),
        "num" => Some(Comparison::Number),
        "date" => Some(Comparison::Date(DateOrder::YearFirst)),
        "len" => Some(Comparison::Length),
        "natural" => Some(Comparison::Natural),
        _ => None,
    }
}

pub(crate) fn column_view(input: &str, width: usize) -> Option<(usize, Comparison)> {
    let (column, style) = input.strip_prefix(":as ")?.split_once(' ')?;
    let (ColumnId::Source(index), comparison) = query_column(column, Some(style), width)? else {
        return None;
    };
    matches!(
        comparison,
        Comparison::Text | Comparison::Number | Comparison::Date(_)
    )
    .then_some((index, comparison))
}

pub(crate) fn resolve_methods(input: &str, view: impl Fn(usize) -> Comparison) -> String {
    let Some(body) = input.strip_prefix(':') else {
        return String::from(input);
    };
    let mut result = String::from(":");
    for (pos, part) in body.split(';').enumerate() {
        if pos > 0 {
            result.push(';');
        }
        let clause = part.trim_start();
        let Some((prefix, tail, index)) = omitted_method(clause) else {
            result.push_str(part);
            continue;
        };
        result.push_str(part.strip_suffix(clause).unwrap_or(""));
        result.push_str(prefix);
        result.push(' ');
        result.push_str(method_name(view(index)));
        result.push_str(tail);
    }
    result
}

/// 比較方法の入力名。省略時の展開と設定の確認で共用。
#[must_use]
pub const fn method_name(method: Comparison) -> &'static str {
    match method {
        Comparison::Text => "text",
        Comparison::Number => "num",
        Comparison::Date(_) => "date",
        Comparison::Length => "len",
        Comparison::Natural => "natural",
    }
}

fn omitted_method(clause: &str) -> Option<(&str, &str, usize)> {
    let (operation, args) = clause.split_once(' ')?;
    if !matches!(operation, "sort" | "filter" | "any")
        && crate::filter_expression::letter(operation).is_none()
    {
        return None;
    }
    let number = args.split(' ').next()?;
    let index = number.parse::<usize>().ok()?.checked_sub(1)?;
    let tail = args.strip_prefix(number)?;
    if tail
        .strip_prefix(' ')
        .and_then(|s| s.split(' ').next())
        .and_then(method)
        .is_some()
    {
        return None;
    }
    Some((clause.strip_suffix(tail)?, tail, index))
}

fn condition(input: &str) -> Option<FilterTest> {
    let (op, value) = input.split_once(' ').unwrap_or((input, ""));
    match op {
        "=" => Some(FilterTest::Equal(String::from(value))),
        ">=" => Some(FilterTest::AtLeast(String::from(value))),
        "<=" => Some(FilterTest::AtMost(String::from(value))),
        "empty" if value.is_empty() => Some(FilterTest::Empty),
        "filled" if value.is_empty() => Some(FilterTest::NotEmpty),
        "contains" if !value.is_empty() => Some(FilterTest::Find(FindQuery::new(
            value,
            FindOptions::standard(),
        ))),
        _ => None,
    }
}

fn cell(row: &[Option<String>], column: ColumnId) -> Option<&str> {
    match column {
        ColumnId::Source(index) => row.get(index).and_then(Option::as_deref),
        ColumnId::Added(_) => None,
    }
}

fn column_filter(column: ColumnId, comparison: Comparison, arg: &str) -> Option<Filter> {
    if let Some(test) = arg.strip_prefix("not ") {
        let inner = positive_filter(column, comparison, test)?;
        return Some(Filter::Not(alloc::boxed::Box::new(inner)));
    }
    positive_filter(column, comparison, arg)
}

fn positive_filter(column: ColumnId, comparison: Comparison, arg: &str) -> Option<Filter> {
    let wrap = |test| {
        Filter::Condition(FilterCondition {
            column,
            comparison,
            test,
        })
    };
    if comparison == Comparison::Text && (arg == "in" || arg.starts_with("in ")) {
        let values = crate::column_values::decode(arg.strip_prefix("in")?)?;
        return Some(wrap(FilterTest::TextIn(values)));
    }
    if let Some(pattern) = arg.strip_prefix("regex ") {
        (comparison == Comparison::Text && !pattern.is_empty()).then_some(())?;
        let options = FindOptions::standard().toggled_regex();
        return Some(wrap(FilterTest::Find(FindQuery::new(pattern, options))));
    }
    if let Some(bounds) = arg.strip_prefix("between ") {
        let (low, high) = bounds.split_once("..")?;
        if low.is_empty() || high.is_empty() || high.starts_with('.') || high.contains("..") {
            return None;
        }
        let range = FilterCondition {
            column,
            comparison,
            test: FilterTest::Between(String::from(low), String::from(high)),
        };
        return (!range.is_reversed()).then_some(Filter::Condition(range));
    }
    if matches!(comparison, Comparison::Number | Comparison::Date(_)) {
        match arg {
            "readable" => return Some(wrap(FilterTest::Readable)),
            "unreadable" => return Some(wrap(FilterTest::Unreadable)),
            _ => {}
        }
    }
    Some(wrap(condition(arg)?))
}

pub(crate) fn query_column(
    number: &str,
    style: Option<&str>,
    width: usize,
) -> Option<(ColumnId, Comparison)> {
    let index = number.parse::<usize>().ok()?.checked_sub(1)?;
    let column = (index < width).then_some(ColumnId::Source(index))?;
    Some((column, method(style.unwrap_or("text"))?))
}

fn sort_column(
    column: ColumnId,
    comparison: Comparison,
    order: Option<&str>,
) -> Option<SortColumn> {
    let direction = match order.unwrap_or("asc") {
        "asc" => SortDirection::Ascending,
        "desc" => SortDirection::Descending,
        _ => return None,
    };
    Some(SortColumn {
        column,
        comparison,
        direction,
    })
}

fn comparison_clause(
    clause: &str,
    width: usize,
) -> Option<(&str, ColumnId, Comparison, Option<&str>)> {
    let mut parts = clause.splitn(4, ' ');
    let operation = parts.next()?;
    let (column, comparison) = query_column(parts.next()?, parts.next(), width)?;
    Some((operation, column, comparison, parts.next()))
}

fn assemble(
    mut conditions: Vec<Filter>,
    alternatives: Vec<Filter>,
    expression: crate::filter_expression::FilterExpression<'_>,
) -> Option<Filter> {
    expression.append(&mut conditions)?;
    if !alternatives.is_empty() {
        conditions.push(Filter::Any(alternatives));
    }
    let filter = Filter::All(conditions);
    (filter.is_shallow() && !filter.is_broken()).then_some(filter)
}

impl RowQuery {
    pub(crate) const WHERE_EXAMPLE: &'static str = ":where a|b; a 1 text = A; b 1 text = B";
    pub(crate) const ANY_EXAMPLE: &'static str = ":any 1 text = Tokyo; any 2 num not >= 100";

    /// 無効な規則を黙って無視せず入力例を示す。
    #[must_use]
    pub fn syntax_hint(input: &str, width: usize) -> String {
        let example = if input.starts_with(":duplicates") {
            ":duplicates first 1   ·   :duplicates last 1"
        } else if input.starts_with(":transform") {
            crate::transform_preview::TransformPreview::HELP
        } else if input.starts_with(":where")
            || input
                .split(';')
                .any(|part| part.trim_start().starts_with("where "))
        {
            Self::WHERE_EXAMPLE
        } else if input.starts_with(":check ") && input.contains(" one-of") {
            ":check 1 required one-of=001,002,003"
        } else if input.contains(" regex=") {
            ":check 1 regex=^A[0-9]+$"
        } else if input.contains(" regex") {
            ":filter 1 text regex ^A[0-9]+$"
        } else if input.contains(" between") {
            ":filter 1 num between 10..20"
        } else if input.starts_with(":any") || input.contains(" not ") {
            Self::ANY_EXAMPLE
        } else if input.starts_with(":check") || input == ":recheck" {
            ":check 1 required digits=3 trim"
        } else {
            ":sort 2 num desc; filter 1 text = Tokyo"
        };
        alloc::format!("⚠  1…{width}   {example}")
    }

    /// 例: `:sort 2 num desc; filter 1 text = Tokyo`。filter は全て、check は1列以上の違反、any は一つ以上を満たす。
    #[must_use]
    pub fn parse(input: &str, width: usize) -> Option<Self> {
        Self::parse_with_cp932(input, width, None)
    }

    /// 保存側から与えた判定で CP932 の規則も読める。判定がなければその規則は拒否。
    #[must_use]
    pub fn parse_with_cp932(
        input: &str,
        width: usize,
        encoder: Option<&crate::cp932::Cp932>,
    ) -> Option<Self> {
        if input.starts_with(":duplicates ") {
            let rows = crate::duplicate_rows::DuplicateRows::parse(input, width)?;
            return Some(Self {
                duplicates: Some(alloc::boxed::Box::new(rows)),
                ..Self::empty(input)
            });
        }
        Self::clauses(input, width, encoder)
    }

    fn clauses(input: &str, width: usize, encoder: Option<&crate::cp932::Cp932>) -> Option<Self> {
        let mut columns = Vec::new();
        let mut conditions = Vec::new();
        let mut alternatives = Vec::new();
        let mut expression = crate::filter_expression::FilterExpression::empty(encoder);
        for (index_in_query, clause) in input.strip_prefix(':')?.split(';').enumerate() {
            let clause = clause.trim_start();
            (index_in_query < 32).then_some(())?;
            if expression.special(clause, width, &mut conditions)? {
                continue;
            }
            let (operation, column, comparison, argument) = comparison_clause(clause, width)?;
            if operation == "sort" {
                columns.push(sort_column(column, comparison, argument)?);
                continue;
            }
            let condition = column_filter(column, comparison, argument?)?;
            match operation {
                "any" => alternatives.push(condition),
                "filter" => conditions.push(condition),
                name => expression.define(name, condition)?,
            }
        }
        let checks = expression.take_checks();
        let check_slot = expression.check_slot();
        let unique_slot =
            check_slot.filter(|_| checks.iter().any(|check| check.rules.repeated.is_some()));
        let filter = assemble(conditions, alternatives, expression)?;
        Some(Self {
            checks,
            unique_slot,
            check_slot,
            filter,
            sort: SortSpec::new(columns),
            ..Self::empty(input)
        })
    }

    fn empty(input: &str) -> Self {
        Self {
            duplicates: None,
            distinct: None,
            input: String::from(input),
            filter: Filter::All(Vec::new()),
            sort: None,
            rows: BTreeSet::new(),
            positions: Vec::new(),
            unique_slot: None,
            check_slot: None,
            examined: 0,
            visited: 0,
            flagged: 0,
            ordered_limit: None,
            matches: None,
            out_of_order: false,
            as_given: false,
            checks: Vec::new(),
            remaining: 128 * 1024 * 1024,
            unreadable: 0,
        }
    }

    pub(crate) fn header_mismatch(
        &self,
        doc: &crate::document::Document,
    ) -> Option<(usize, String, String)> {
        self.checks.iter().find_map(|check| {
            let expected = check.name.as_deref()?;
            let actual = doc.checked_column_name(check.column).unwrap_or_default();
            (actual != expected).then(|| {
                let (first, second) =
                    crate::transform_preview::difference_samples(expected, &actual);
                (check.column.saturating_add(1), first, second)
            })
        })
    }

    pub(crate) fn accepts(&self, value: &str) -> bool {
        self.filter.matches(&|_| Some(value))
    }

    /// グループ集計の明細の問い（ADR 0055 の決定 2 の 6）。組の絞り込み `filter`（[`crate::group_tally::GroupTally::detail_filter`]）
    /// だけを持ち、並べ替えずに渡された順のまま残す。
    #[must_use]
    pub fn group(filter: Filter) -> Self {
        Self {
            filter,
            as_given: true,
            ..Self::empty("")
        }
    }

    /// 変換の確認用。絞り込み・並べ替えには組み込まない。
    #[must_use]
    pub fn transform(input: &str, width: usize) -> Option<Self> {
        let (column, preview) = crate::transform_preview::TransformPreview::parse(input, width)?;
        let mut query = Self::distinct(column);
        query.distinct.as_mut()?.1.transform = Some(alloc::boxed::Box::new(preview));
        Some(query)
    }

    /// 列の値選択用。同じ走査で保存順の全データ行から候補を集める。
    #[must_use]
    pub fn distinct(column: usize) -> Self {
        Self {
            distinct: Some((
                column.saturating_sub(1),
                crate::column_values::ColumnValues::new(),
            )),
            remaining: 0,
            ..Self::empty("")
        }
    }

    /// 値の一覧と同じ頻度を使い、上限を超えても件数・文字数の走査を続ける。
    #[must_use]
    pub fn summary(column: usize) -> Self {
        let mut query = Self::distinct(column);
        if let Some((_, values)) = &mut query.distinct {
            values.summary = Some(alloc::boxed::Box::new(
                crate::column_summary::ColumnSummary::empty(),
            ));
        }
        query
    }

    pub(crate) fn readings(column: usize) -> Self {
        let mut query = Self::summary(column);
        if let Some((_, values)) = &mut query.distinct
            && let Some(stats) = &mut values.summary
        {
            stats.readable = Some((0, 0));
        }
        query
    }

    /// 年から始まる日付として要約する。列番号は1始まり。
    #[must_use]
    pub fn dates(column: usize) -> Self {
        let mut query = Self::summary(column);
        if let Some((_, values)) = &mut query.distinct
            && let Some(stats) = &mut values.summary
        {
            stats.dates = Some(crate::date_summary::DateSummary::empty());
        }
        query
    }

    pub(crate) fn numbers(column: usize) -> Self {
        let mut query = Self::summary(column);
        if let Some((_, values)) = &mut query.distinct
            && let Some(stats) = &mut values.summary
        {
            stats.numeric = Some(crate::selection_stats::SelectionStats::empty());
        }
        query
    }

    /// 値の一覧が上限を超え、候補を破棄した。残りの行を読まず条件入力へ戻せる。
    #[must_use]
    pub fn values_limited(&self) -> bool {
        self.distinct
            .as_ref()
            .is_some_and(|(_, values)| values.overflow && values.summary.is_none())
    }

    /// 一意性の先行調査が必要な列だけを、保存順の全データ行で調べる。
    #[must_use]
    pub fn unique_columns(&self) -> Vec<usize> {
        let mut columns: Vec<_> = self
            .checks
            .iter()
            .filter(|check| check.rules.repeated.is_some())
            .map(|check| check.column)
            .collect();
        columns.sort_unstable();
        columns
    }

    /// 調査結果全体を棄却する必要があるときは false。
    #[must_use]
    pub fn observe_unique(&mut self, row: &[Option<String>]) -> bool {
        self.unique_slot.is_some()
            && self.checks.iter_mut().all(|check| {
                let value = row.get(check.column).and_then(Option::as_deref);
                check.rules.repeated.as_mut().is_none_or(|index| {
                    alloc::sync::Arc::make_mut(index).observe(value, &mut self.remaining)
                })
            })
    }

    /// 最初に出た値も判定できるよう、全行を見た後に条件の木と表示用の規則で記録を共有。
    #[must_use]
    pub fn finish_unique(&mut self) -> bool {
        let (Some(slot), Filter::All(clauses)) = (self.unique_slot, &mut self.filter) else {
            return false;
        };
        let Some(Filter::Any(group)) = clauses.get_mut(slot) else {
            return false;
        };
        *group = self
            .checks
            .iter()
            .cloned()
            .map(crate::column_check::ColumnCheck::filter)
            .collect();
        self.unique_slot = None;
        true
    }

    /// 表の行を調べるのに必要な列位置だけを昇順・重複なしで返す。
    #[must_use]
    pub fn required_columns(&self) -> Vec<usize> {
        if let Some((index, _)) = &self.distinct {
            return alloc::vec![*index];
        }
        if let Some(rows) = &self.duplicates {
            return rows.columns().to_vec();
        }
        let mut ids = self.filter.columns();
        if let Some(sort) = &self.sort {
            ids.extend(sort.columns().iter().map(|key| key.column));
        }
        let mut indices: Vec<_> = ids
            .into_iter()
            .filter_map(|id| match id {
                ColumnId::Source(index) => Some(index),
                ColumnId::Added(_) => None,
            })
            .collect();
        indices.sort_unstable();
        indices.dedup();
        indices
    }

    /// 位置を最後の鍵にして同値の順を保つ。上限を超えたら結果全体を破棄する。
    #[must_use]
    pub fn push(&mut self, position: u64, row: &[Option<String>]) -> bool {
        if self.unique_slot.is_some() {
            return false;
        }
        if let Some((column, values)) = &mut self.distinct {
            let cell = row.get(*column).and_then(Option::as_deref);
            values.visit_cell(cell);
            return true;
        }
        if let Some(rows) = &mut self.duplicates {
            return match rows.visit(position, row, &mut self.remaining) {
                Ok(Some(extra)) => self.push_position(extra),
                Ok(None) => true,
                Err(()) => false,
            };
        }
        if !self.passes(row) {
            return true;
        }
        let Some(sort) = &self.sort else {
            return self.push_position(position);
        };
        let mut key = Vec::new();
        let cells: Vec<_> = sort
            .columns()
            .iter()
            .map(|spec| cell(row, spec.column))
            .collect();
        // 自然順は数字 1 字に最大 6 バイト。鍵と作業域を確保する前に余裕を調べる。
        let scratch = cells.iter().fold(4096_usize, |total, value| {
            total.saturating_add(value.map_or(0, str::len).saturating_mul(32))
        });
        if scratch > self.remaining {
            return false;
        }
        if sort.encode(&cells, &mut key) {
            self.unreadable = self.unreadable.saturating_add(1);
        }
        let cost = key.capacity().saturating_add(128);
        let Some(left) = self.remaining.checked_sub(cost) else {
            return false;
        };
        self.remaining = left;
        self.rows.insert(RunEntry { key, position });
        true
    }

    /// 検査では、ほかの条件を先に調べて検査した行を数え、規則の条件はその後に調べる（同じ結果・追加の評価なし）。
    fn passes(&mut self, row: &[Option<String>]) -> bool {
        let get = |id| cell(row, id);
        let (Some(slot), Filter::All(clauses)) = (self.check_slot, &self.filter) else {
            return self.filter.matches(&get);
        };
        self.visited = self.visited.saturating_add(1);
        let scoped = clauses
            .iter()
            .enumerate()
            .all(|(index, clause)| index == slot || clause.matches(&get));
        if !scoped {
            return false;
        }
        self.examined = self.examined.saturating_add(1);
        let flagged = clauses.get(slot).is_none_or(|clause| clause.matches(&get));
        self.flagged = self.flagged.saturating_add(u64::from(flagged));
        flagged
    }

    /// 検査のほかに絞り込みの条件があるか（対象の範囲が「絞った中」か・実行の記録の `scope`・ADR 0054）。
    #[must_use]
    pub fn filtered(&self) -> bool {
        match (&self.filter, self.check_slot) {
            (Filter::All(clauses), Some(_)) => clauses.len() > 1,
            (Filter::All(clauses), None) => !clauses.is_empty(),
            (Filter::Condition(_) | Filter::Any(_) | Filter::Not(_), Some(_) | None) => true,
        }
    }

    /// 検査の 1 行 `row`（表の列の位置で並ぶ・`None` はセルが無い）の判定（ADR 0053）。`passes` と同じ順で、
    /// ほかの条件に当たらなければ対象外、当たれば規則ごとの違反を集める。検査でないか、一意の先行調査を終えていなければ `None`。
    #[must_use]
    pub fn verdict(&self, row: &[Option<String>]) -> Option<crate::check_verdict::CheckVerdict> {
        use crate::check_verdict::CheckVerdict;
        if self.unique_slot.is_some() {
            return None;
        }
        let (Some(slot), Filter::All(clauses)) = (self.check_slot, &self.filter) else {
            return None;
        };
        let get = |id| cell(row, id);
        let scoped = clauses
            .iter()
            .enumerate()
            .all(|(index, clause)| index == slot || clause.matches(&get));
        if !scoped {
            return Some(CheckVerdict::Outside);
        }
        let faults: Vec<_> = self
            .checks
            .iter()
            .filter_map(|check| {
                let value = cell(row, ColumnId::Source(check.column));
                check.rules.fault(value).map(|fault| (check.column, fault))
            })
            .collect();
        Some(if faults.is_empty() {
            CheckVerdict::Passed
        } else {
            CheckVerdict::Flagged(faults)
        })
    }

    /// 検査した件数の内訳。検査でなければ `None`。
    fn tally(&self) -> Option<CheckTally> {
        let slot = self.check_slot?;
        let narrowed = match &self.filter {
            Filter::All(clauses) => clauses.len() > 1 || slot != 0,
            Filter::Any(_) | Filter::Not(_) | Filter::Condition(_) => true,
        };
        Some(CheckTally::new(
            (self.visited, self.examined, self.flagged),
            narrowed,
        ))
    }

    /// 保存順で1行ずつ渡す走査に限り、密な一致をビット列で保持できるようにする。
    /// 行数は見出しと追加行を含む。並べ替えや列の要約には適用しない。
    pub fn use_save_order(&mut self, records: u64) {
        if self.sort.is_none()
            && self.distinct.is_none()
            && self.duplicates.is_none()
            && self.positions.is_empty()
        {
            self.ordered_limit = Some(records);
        }
    }

    // 次の拡張の前に、一覧の半分以下で済み両方を一時保持できる場合だけ移す。
    fn compact_matches(&mut self) {
        let Some(limit) = self.ordered_limit else {
            return;
        };
        let Some(bytes) = MatchingRows::storage(limit) else {
            return;
        };
        let used = core::mem::size_of_val(self.positions.as_slice());
        if self.out_of_order || used < 32768 || bytes > used / 2 || bytes > self.remaining {
            return;
        }
        self.ordered_limit = None;
        let Some(mut rows) = MatchingRows::new(limit) else {
            return;
        };
        if self.positions.iter().all(|&line| rows.push(line)) {
            self.matches = Some(rows);
            self.positions = Vec::new();
        }
    }

    fn push_position(&mut self, position: u64) -> bool {
        if self.matches.is_none() && self.positions.len() == self.positions.capacity() {
            self.compact_matches();
        }
        if let Some(rows) = &mut self.matches {
            return rows.push(position);
        }
        let size = core::mem::size_of::<u64>();
        let Some(left) = self.remaining.checked_sub(size) else {
            return false;
        };
        if self.positions.len() == self.positions.capacity() {
            let extra = self.positions.len().max(4).min(self.remaining / size);
            if self.positions.try_reserve_exact(extra).is_err() {
                return false;
            }
        }
        self.out_of_order |= self.positions.last().is_some_and(|&last| last >= position);
        self.positions.push(position);
        self.remaining = left;
        true
    }

    fn into_positions(mut self) -> Vec<u64> {
        if self.sort.is_some() {
            return self.rows.into_iter().map(|entry| entry.position).collect();
        }
        // visit_rows は保存順。別の順で渡された場合も空の鍵の集合と同じ順・重複除去にする。
        if self.out_of_order && !self.as_given {
            self.positions.sort_unstable();
            self.positions.dedup();
        }
        self.positions
    }

    /// 一覧の行と、並べ替えの鍵を読めなかった行数。
    #[must_use]
    pub fn finish(mut self) -> QueryResults {
        let checks = core::mem::take(&mut self.checks);
        let tally = self.tally();
        if let Some(rows) = self.matches.take() {
            return QueryResults::matches(self.input, rows)
                .with_checks(checks)
                .with_tally(tally);
        }
        let distinct = self.distinct.take();
        let unreadable = self.unreadable;
        QueryResults::new(
            core::mem::take(&mut self.input),
            self.into_positions(),
            unreadable,
            distinct.map(|(_, values)| values.finish()),
        )
        .with_checks(checks)
        .with_tally(tally)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use alloc::vec;

    fn records(input: &str, rows: &[&[Option<&str>]]) -> Vec<u64> {
        let mut query = RowQuery::parse(input, 2).unwrap();
        for (line, row) in (0..).zip(rows) {
            let values: Vec<_> = row.iter().map(|value| value.map(String::from)).collect();
            assert!(query.push(line, &values));
        }
        query.into_positions()
    }

    #[test]
    fn row_query_duplicates_exact_tuple_in_save_order() {
        let rows: &[&[Option<&str>]] = &[
            &[Some("ab"), Some("c")],
            &[Some("a"), Some("bc")],
            &[Some("a"), None],
            &[Some("a"), Some("")],
            &[Some("a"), Some("bc")],
            &[Some("ab"), Some("c")],
            &[Some("a"), Some("bc")],
        ];
        assert_eq!(records(":duplicates first 1 2", rows), [4, 5, 6]);
        assert_eq!(records(":duplicates last 2 1", rows), [0, 1, 4]);
        assert_eq!(records(":duplicates last 1", rows), [0, 1, 2, 3, 4]);
    }

    #[test]
    fn row_query_duplicates_refuses_bad_keys_and_over_budget() {
        for input in [
            "first",
            "last 0",
            "last 3",
            "last 2 2",
            "all 1",
            "first 1; sort 2 num",
        ] {
            assert!(RowQuery::parse(&alloc::format!(":duplicates {input}"), 2).is_none());
        }
        let mut query = RowQuery::parse(":duplicates last 3 1", 3).unwrap();
        assert_eq!(query.required_columns(), [0, 2]);
        query.use_save_order(100_000);
        assert!(query.ordered_limit.is_none());
        query.remaining = 150;
        assert!(query.push(0, &[]));
        assert!(!query.push(1, &[]));
    }

    #[test]
    fn row_query_where_matches_every_boolean_combination() {
        for (formula, table) in [
            ("(a|b)&!c", 0b0000_1110_u8),
            ("a|b&!c", 0b1010_1110),
            ("!(a|b)&c", 0b0001_0000),
            ("!(!a & !(b|c))", 0b1111_1110),
        ] {
            let input =
                alloc::format!(":where {formula}; a 1 text = y; b 3 text = y; c 5 text = y");
            let mut query = RowQuery::parse(&input, 5).unwrap();
            assert_eq!(query.required_columns(), vec![0, 2, 4]);
            let yes_no = |bit: bool| if bit { "y" } else { "n" };
            for bits in 0..8_u64 {
                let row = [1, 0, 2, 0, 4].map(|mask| Some(String::from(yes_no(bits & mask != 0))));
                assert!(query.push(bits, &row));
            }
            let expected: Vec<u64> = (0..8).filter(|i| table & (1_u8 << i) != 0).collect();
            assert_eq!(query.into_positions(), expected);
        }
    }

    #[test]
    fn row_query_where_rejects_missing_duplicate_unused_invalid_and_deep_input() {
        let term = "a 1 text filled";
        for bad in [
            "a|",
            "()",
            "!",
            "(a",
            "a)",
            "a b",
            "a||a",
            "a&a",
            "b",
            "a?",
            "猫",
            "a; where a",
            "a; a 2 text filled",
            "a; b 2 text filled",
            "a; b 2 text regex (",
        ] {
            assert!(
                RowQuery::parse(&alloc::format!(":where {bad}; {term}"), 2).is_none(),
                "{bad}"
            );
        }
        assert!(RowQuery::parse(":a 1 text filled", 1).is_none());
        assert!(RowQuery::parse(":where !a; a 1 text regex (", 1).is_none());
        for n in [32, 33, 100_000] {
            let deep = alloc::format!(":where {}a{}; {term}", "(".repeat(n), ")".repeat(n));
            assert_eq!(RowQuery::parse(&deep, 1).is_some(), n == 32);
        }
    }

    #[test]
    fn row_query_where_keeps_regex_symbols_and_intersects_with_normal_clauses() {
        let rows: &[&[Option<&str>]] = &[
            &[Some("x"), Some("001")],
            &[Some("z"), Some("2")],
            &[Some("y"), None],
            &[Some("z"), Some("4")],
            &[Some("y"), Some("3")],
        ];
        let command = ":where (a | b) & !c; a 1 text regex ^(x|y)$; b 2 num between 1..2; c 2 text empty; filter 2 num <= 3; sort 2 num desc";
        assert_eq!(records(command, rows), vec![4, 1, 0]);
    }

    #[test]
    fn date_summary_separates_unreadable_blank_missing_and_calendar_boundaries() {
        let mut query = RowQuery::dates(1);
        for (i, text) in (0..).zip([
            Some("2024/2/29"),
            Some("2024年2月29日 0:01"),
            Some("20240229T23:59:59"),
            Some("2023-02-29"),
            Some("2024-02-29 24:00"),
            Some(""),
            None,
        ]) {
            assert!(query.push(i, &[text.map(String::from)]));
        }
        let result = query.finish();
        let summary = result.column_summary().unwrap();
        assert_eq!((summary.rows, summary.blank, summary.missing), (7, 1, 1));
        let dates = summary.dates.unwrap();
        assert_eq!(dates.count, 3);
        let (first, last) = dates.range.unwrap();
        assert_eq!((first.date(), first.time()), ((2024, 2, 29), (0, 0, 0)));
        assert_eq!((last.date(), last.time()), ((2024, 2, 29), (23, 59, 59)));
        assert_eq!(summary.frequencies, None);
    }

    #[test]
    fn date_summary_skips_value_limits_and_keeps_empty_range() {
        let mut query = RowQuery::dates(1);
        for i in 0..10_001 {
            assert!(query.push(i, &[Some(alloc::format!("bad{i}"))]));
        }
        assert!(query.push(10_001, &[Some("x".repeat(4097))]));
        assert!(!query.values_limited());
        let result = query.finish();
        let summary = result.column_summary().unwrap();
        assert_eq!(summary.rows, 10_002);
        assert_eq!(summary.dates.unwrap().range, None);
        assert!(result.into_values().unwrap().counts.values().is_empty());
    }

    #[test]
    fn row_query_regex_and_between_share_find_and_comparison_rules() {
        let rows: &[&[Option<&str>]] = &[
            &[Some("Ａ０１"), Some("1.00")],
            &[Some("a2"), Some("３")],
            &[Some("a;3"), Some("2")],
            &[Some("A4"), Some("4")],
            &[Some(""), Some("1")],
            &[None, Some("2")],
        ];
        assert_eq!(
            records(
                ":filter 1 text regex ^A[0-9]+$; filter 2 num between 1..3",
                rows
            ),
            vec![0, 1]
        );
        assert_eq!(
            records(r":any 1 text regex a\x3b3; any 2 num between 3..3", rows),
            vec![1, 2]
        );
        assert_eq!(
            records(
                ":filter 1 text not regex ^a; filter 2 num not between 2..3",
                rows
            ),
            vec![4]
        );
        assert!(records(":filter 1 text regex ^$", rows).is_empty());
        assert_eq!(records(":filter 1 len between 2..2", rows), vec![1, 3]);
        let dates: &[&[Option<&str>]] = &[&[Some("2024/2/29")], &[Some("2024-03-01 01:00")]];
        assert_eq!(
            records(":filter 1 date between 2024-02-28..2024-03-01", dates),
            vec![0]
        );
    }

    #[test]
    fn row_query_malformed_regex_or_range_cannot_invert_into_all_rows() {
        for input in [
            ":filter 1 text regex ",
            ":filter 1 num regex .",
            ":filter 1 text not regex [",
            ":any 1 text regex (; any 1 text filled",
            ":filter 1 num not between 4..1",
            ":any 1 date between 2023-02-29..2024-01-01",
            ":filter 1 text between a..",
            ":filter 1 num between 1...5",
            ":filter 1 num between 1..2..3",
        ] {
            assert!(RowQuery::parse(input, 1).is_none(), "{input}");
        }
    }

    #[test]
    fn row_query_readability_excludes_missing_and_empty_even_for_bad_values() {
        let rows: &[&[Option<&str>]] = &[
            &[],
            &[None],
            &[Some("")],
            &[Some("３")],
            &[Some("001")],
            &[Some("bad")],
            &[Some("2024-02-29")],
            &[Some("2023-02-29")],
        ];
        assert_eq!(records(":filter 1 num readable", rows), vec![3, 4]);
        assert_eq!(records(":filter 1 num unreadable", rows), vec![5, 6, 7]);
        assert_eq!(records(":filter 1 date readable", rows), vec![6]);
        assert_eq!(records(":filter 1 date unreadable", rows), vec![3, 4, 5, 7]);
        assert_eq!(
            records(":filter 1 num unreadable; filter 1 date readable", rows),
            vec![6]
        );
        for bad in [
            ":filter 1 text unreadable",
            ":filter 1 len readable",
            ":filter 1 num readable 1",
        ] {
            assert!(RowQuery::parse(bad, 1).is_none());
        }
    }

    #[test]
    fn row_query_value_set_matches_any_equal_text_and_other_columns() {
        let rows: &[&[Option<&str>]] = &[
            &[None, Some("a")],
            &[Some(""), Some("a")],
            &[Some("001"), Some("a")],
            &[Some("1"), Some("a")],
            &[Some("001"), Some("b")],
        ];
        assert!(records(":filter 1 text in", rows).is_empty());
        assert_eq!(
            records(":filter 1 text in + +303031; filter 2 text = a", rows),
            vec![1, 2]
        );
    }

    #[test]
    fn row_query_value_set_matches_the_previous_or_for_all_subsets() {
        use core::fmt::Write;
        let options = [
            ("", "+"),
            ("0", "+30"),
            ("00", "+3030"),
            ("a", "+61"),
            ("A", "+41"),
            ("a ", "+6120"),
        ];
        for mask in 0_u32..64 {
            let mut input = String::from(":filter 1 text in");
            let mut expected = Vec::new();
            for (_, (text, encoded)) in options
                .iter()
                .enumerate()
                .filter(|(bit, _)| mask & (1_u32 << bit) != 0)
            {
                write!(input, " {encoded}").unwrap();
                expected.push(
                    column_filter(
                        ColumnId::Source(0),
                        Comparison::Text,
                        &alloc::format!("= {text}"),
                    )
                    .unwrap(),
                );
            }
            let query = RowQuery::parse(&input, 1).unwrap();
            let reference = Filter::Any(expected);
            for cell in options
                .iter()
                .map(|(text, _)| Some(*text))
                .chain([None, Some("x")])
            {
                assert_eq!(
                    query.filter.matches(&|_| cell),
                    reference.matches(&|_| cell),
                    "{input} {cell:?}"
                );
            }
        }
    }

    #[test]
    fn row_query_preserves_spaces_and_missing_cells() {
        let rows: &[&[Option<&str>]] = &[
            &[None, Some("tail")],
            &[Some(""), None],
            &[Some("Tokyo "), None],
            &[Some("Tokyo"), None],
        ];
        assert_eq!(records(":sort 1", rows), vec![1, 3, 2, 0]);
        assert_eq!(records(":filter 1 text =", rows), vec![1]);
        assert_eq!(records(":filter 1 text = Tokyo ", rows), vec![2]);
        assert_eq!(records(":filter 1 text empty", rows), vec![0, 1]);
    }

    #[test]
    fn row_query_sort_preserves_source_ties_across_every_split_and_direction() {
        let methods = ["text", "len", "natural", "num", "date"];
        let specs: Vec<_> = methods
            .iter()
            .flat_map(|method| ["asc", "desc"].map(|dir| alloc::format!("{method} {dir}")))
            .collect();
        let values = [
            None,
            Some(""),
            Some("\0"),
            Some("a２"),
            Some("a10"),
            Some("a02"),
            Some("0.1"),
            Some("1e-38"),
            Some("１"),
            Some("-01"),
            Some("-1.0"),
            Some("bad"),
            Some("20240229"),
            Some("2024/2/29"),
            Some("2023-02-29"),
            Some("2023-02-28 12:56"),
        ];
        let rows: Vec<_> = (0..values.len() * 2)
            .map(|i| vec![values[i % values.len()], values[(i * 7) % values.len()]])
            .collect();
        for left in &specs {
            for right in &specs {
                let cmd = alloc::format!(":sort 1 {left}; sort 2 {right}");
                compare_splits(&cmd, &rows);
            }
        }
    }

    fn compare_splits(cmd: &str, rows: &[Vec<Option<&str>>]) {
        let query = RowQuery::parse(cmd, 2).unwrap();
        let spec = query.sort.as_ref().unwrap();
        let reference = spec.reference_order(rows);
        let bad = rows
            .iter()
            .filter(|row| {
                spec.columns()
                    .iter()
                    .zip(*row)
                    .any(|(key, value)| key.comparison.key(*value).is_unreadable())
            })
            .count();
        let owned: Vec<Vec<_>> = rows
            .iter()
            .map(|row| row.iter().map(|v| v.map(String::from)).collect())
            .collect();
        let n = rows.len();
        for cut in 0..=n {
            let mut candidate = RowQuery::parse(cmd, 2).unwrap();
            for pos in (cut..n).chain((0..cut).rev()) {
                assert!(candidate.push(u64::try_from(pos).unwrap(), &owned[pos]));
            }
            let result = candidate.finish();
            assert_eq!(result.unreadable(), u64::try_from(bad).unwrap(), "{cmd}");
            let actual: Vec<_> = (0..result.len())
                .map(|i| usize::try_from(result.original(i).unwrap()).unwrap())
                .collect();
            assert_eq!(actual, reference, "{cmd} split {cut}");
        }
    }

    #[test]
    fn row_query_combines_keys_and_filters_with_stable_ties() {
        let rows: &[&[Option<&str>]] = &[
            &[Some("a2"), Some("2")],
            &[Some("a10"), Some("10")],
            &[Some("a2"), Some("2.0")],
            &[Some("a2"), Some("12")],
            &[Some("a2"), Some("bad")],
        ];
        assert_eq!(
            records(":sort 1 natural; sort 2 num desc", rows),
            vec![3, 0, 2, 4, 1]
        );
        assert_eq!(
            records(
                ":filter 2 num >= 2; filter 1 text contains 2; sort 2 num desc",
                rows
            ),
            vec![3, 0, 2]
        );
        assert!(records(":filter 1 text = z", rows).is_empty());
    }

    #[test]
    fn row_query_rejects_mistakes_and_stops_before_over_budget_keys() {
        for input in [
            ":sort 0",
            ":sort 3",
            ":sort 1 typo",
            ":filter 1 num >= bad",
            ":filter 2 date = 2025-02-29",
        ] {
            assert!(RowQuery::parse(input, 2).is_none(), "{input}");
        }
        let mut query = RowQuery::parse(":sort 1 natural", 1).unwrap();
        query.remaining = 8192;
        assert!(!query.push(0, &[Some("a9".repeat(200))]));
        assert!(query.rows.is_empty());
    }

    #[test]
    fn row_query_keeps_original_positions() {
        let mut query = RowQuery::parse(":sort 1 num desc", 1).unwrap();
        for line in 0..101 {
            assert!(query.push(line, &[Some(alloc::format!("{line}"))]));
        }
        let result = query.finish();
        assert_eq!(result.original(0), Some(100));
        assert_eq!(result.original(100), Some(0));
        assert_eq!(result.body(99), Some(1));
        assert_eq!(result.original(101), None);
    }

    #[test]
    fn leading_integer_zeros_keep_text_distinct_and_numeric_ties_stable() {
        let tiny = alloc::format!("0.{}1", "0".repeat(37));
        let rows: &[&[Option<&str>]] = &[
            &[Some("bad")],
            &[Some(&tiny)],
            &[Some("1e-38")],
            &[Some("0")],
        ];
        assert_eq!(records(":sort 1 num", rows), vec![3, 1, 2, 0]);
        assert_eq!(records(":filter 1 num = 1e-38", rows), vec![1, 2]);
        assert_eq!(records(":filter 1 text = 1e-38", rows), vec![2]);
    }

    #[test]
    fn row_query_any_group_keeps_required_clauses_and_inverts_whole_tests() {
        let rows: &[&[Option<&str>]] = &[
            &[Some("Tokyo"), Some("100")],
            &[Some("Tokyo"), Some("99")],
            &[Some("Kyoto"), Some("100")],
            &[Some("Osaka"), Some("bad")],
            &[Some(""), Some("10")],
            &[Some("Kobe")],
        ];
        assert_eq!(records(RowQuery::ANY_EXAMPLE, rows), vec![0, 1, 3, 4, 5]);
        let query = ":any 1 text = Tokyo; filter 1 text filled; any 2 num not >= 100; sort 2 num";
        assert_eq!(records(query, rows), vec![1, 0, 3, 5]);
        assert_eq!(
            records(
                ":filter 1 text not contains Tokyo; filter 2 num >= 10",
                rows
            ),
            vec![2, 4]
        );
        assert_eq!(records(":filter 2 num not >= 100", rows), vec![1, 3, 4, 5]);
        assert_eq!(
            records(":any 1 text = Tokyo; any 1 text = Tokyo", rows),
            vec![0, 1]
        );
        assert_eq!(
            records(
                ":any 1 text = Tokyo; any 2 text empty; check 2 digits=3",
                rows
            ),
            vec![1]
        );
    }

    #[test]
    fn row_query_any_group_rejects_invalid_alternatives_and_excess_clauses() {
        for input in [
            ":filter 2 num not >= abc",
            ":any 1 text empty; any 2 date = nonsense",
            ":any 1 text not not empty",
            ":any 2 num not",
            ":any 3 text filled",
        ] {
            assert!(RowQuery::parse(input, 2).is_none(), "{input}");
        }
        let clauses = "any 2 num >= 1;".repeat(31);
        assert!(RowQuery::parse(&alloc::format!(":{clauses}sort 1"), 2).is_some());
        assert!(
            RowQuery::parse(&alloc::format!(":{clauses}sort 1;filter 2 text filled"), 2).is_none()
        );
    }

    #[test]
    fn row_query_dense_results_preserve_hidden_selection_and_deletion() {
        let input = ":filter 1 text filled";
        let mut query = RowQuery::parse(input, 1).unwrap();
        query.use_save_order(20_001);
        let mut lines = Vec::new();
        let row = [Some(String::from("x"))];
        for n in 1..=20_000 {
            if n % 3 != 0 {
                assert!(query.push(n, &row));
                lines.push(n);
            } else {
                assert!(query.push(n, &[None]));
            }
        }
        assert!(query.matches.is_some() && query.positions.capacity() == 0);
        let bits = query.finish();
        let list = QueryResults::new(String::from(input), lines, 0, None);
        compare_dense(&bits, &list);
        let mut hidden = crate::hidden_rows::HiddenRows::empty();
        hidden.hide([1..500, 1010..1520, 19_900..20_001], None);
        let mask = |view| QueryResults::masked(Some(view), hidden.clone(), 20_001, None).unwrap();
        compare_dense(&mask(bits), &mask(list));
    }

    fn compare_dense(bits: &QueryResults, list: &QueryResults) {
        let header = Some(nene_ledger_core::header_rows::HeaderRows::single(0));
        assert_eq!(bits.len(), list.len());
        assert_eq!(
            bits.filtered_rows(20_001, header),
            list.filtered_rows(20_001, header)
        );
        assert_eq!(bits.projected_gap(311..912), list.projected_gap(311..912));
        let selected = bits.source_lines(30..=11000).unwrap();
        let reference = list.source_lines(30..=11000).unwrap();
        assert_eq!(selected.span(), reference.span());
        for line in 0..=20_001 {
            assert_eq!(
                bits.original_line(line, header),
                list.original_line(line, header)
            );
            assert_eq!(
                bits.visible_line(line, header),
                list.visible_line(line, header)
            );
            assert_eq!(selected.contains(line), reference.contains(line));
        }
    }

    #[test]
    fn row_query_sparse_and_sorted_keep_explicit_positions() {
        let mut sparse = RowQuery::parse(":filter 1 text filled", 1).unwrap();
        sparse.use_save_order(1_000_000);
        let mut sorted = RowQuery::parse(":sort 1 text", 1).unwrap();
        sorted.use_save_order(5000);
        let row = [Some(String::from("x"))];
        for line in 0_u64..5000 {
            assert!(sparse.push(line.saturating_mul(200), &row));
            assert!(sorted.push(
                line,
                &[Some(String::from(if line == 0 { "z" } else { "a" }))]
            ));
        }
        assert!(sparse.matches.is_none() && sorted.matches.is_none());
        assert_eq!(sparse.finish().original(4999), Some(999_800));
        assert_eq!(sorted.finish().full_sort(5000, None).unwrap().len(), 5000);
    }

    #[test]
    fn row_query_filter_only_budgets_positions_and_preserves_set_order() {
        let mut query = RowQuery::parse(":filter 1 text filled", 1).unwrap();
        query.remaining = 40;
        let row = [Some(String::from("001"))];
        for position in [10, 5, 2, 5, 3] {
            assert!(query.push(position, &row));
        }
        assert!(query.push(11, &[None]));
        assert!(!query.push(12, &row));
        assert!(query.rows.is_empty());
        assert_eq!(query.remaining, 0);
        assert_eq!(query.into_positions(), vec![2, 3, 5, 10]);
    }

    #[test]
    fn row_query_filter_only_passes_the_old_limit() {
        let mut query = RowQuery::parse(":filter 1 text filled", 1).unwrap();
        let row = [Some(String::from("001"))];
        for line in 1..=1_048_577 {
            assert!(query.push(line, &row));
        }
        let first = query.positions.as_ptr();
        let positions = query.into_positions();
        assert_eq!(positions.as_ptr(), first);
        assert_eq!(positions.last(), Some(&1_048_577));
    }

    #[test]
    fn row_query_sources_combine_sort_filters_checks_and_single_column_inspections() {
        let query = RowQuery::parse(
            ":any 3 text filled; filter 1 num not >= 5; check 5 trim; sort 3; sort 8",
            8,
        )
        .unwrap();
        assert_eq!(query.required_columns(), vec![0, 2, 4, 7]);
        assert_eq!(RowQuery::summary(3).required_columns(), vec![2]);
        assert_eq!(RowQuery::distinct(2).required_columns(), vec![1]);
    }

    fn checked(input: &str) -> (u64, Option<CheckTally>) {
        let mut query = RowQuery::parse(input, 2).unwrap();
        for (position, (code, area)) in (0..).zip([("1", "a"), ("x", "b"), ("2", "b"), ("y", "a")])
        {
            assert!(query.push(
                position,
                &[Some(String::from(code)), Some(String::from(area))]
            ));
        }
        let results = query.finish();
        let tally = results.tally();
        if let Some(counts) = tally {
            // 全体 ＝ 対象外 ＋ 正常 ＋ 要確認。
            let outside = counts.input() - counts.examined();
            assert_eq!(counts.input(), outside + counts.passed() + results.len());
        }
        (results.len(), tally)
    }

    #[test]
    fn row_query_check_scope_counts_rows_examined_inside_other_filters() {
        assert_eq!(
            checked(":check 1 num"),
            (2, Some(CheckTally::new((4, 4, 2), false)))
        );
        assert_eq!(
            checked(":filter 2 text = a; check 1 num"),
            (1, Some(CheckTally::new((4, 2, 1), true)))
        );
        assert_eq!(
            checked(":check 1 num; filter 2 text = b"),
            (1, Some(CheckTally::new((4, 2, 1), true)))
        );
        // 1 行に違反が 2 つあっても、要確認は 1 行。
        assert_eq!(
            checked(":check 1 num; check 2 num"),
            (4, Some(CheckTally::new((4, 4, 4), false)))
        );
        assert_eq!(checked(":filter 2 text = a"), (2, None));
    }

    #[test]
    fn row_query_counts_unreadable_rows_once_and_sorts_by_later_keys() {
        let mut query = RowQuery::parse(":sort 1 num; sort 2 date desc", 2).unwrap();
        for (position, (amount, day)) in (0..).zip([
            ("bad", "bad"),
            ("bad", "2026-02-01"),
            ("1", "bad"),
            ("1", "2026-01-01"),
            ("bad", "2026-03-01"),
            ("1", "2026-01-01"),
        ]) {
            assert!(query.push(
                position,
                &[Some(String::from(amount)), Some(String::from(day))]
            ));
        }
        assert!(query.push(6, &[]));
        let result = query.finish();
        assert_eq!(result.unreadable(), 5);
        let order: Vec<_> = (0..7).map(|i| result.original(i).unwrap()).collect();
        assert_eq!(order, vec![3, 5, 2, 4, 1, 0, 6]);
    }
}
