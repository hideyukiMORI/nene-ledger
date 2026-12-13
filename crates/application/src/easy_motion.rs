//! 見えている行と列に印を出して跳ぶ（イージーモーション・ADR 0044）。印の割り当てと絞りは純関数。
use crate::easy_step::EasyStep;
use alloc::{string::String, vec::Vec};

/// 印に使う鍵（打ちやすい順・NeNeNib の ADR 0163 と同じ並び）。
const KEYS: &str = "asdghklqwertyuiopzxcvbnmfj;";

/// `count` 個の跳び先の印。近い順に並んだ跳び先の頭から 1 文字の印を配り、足りない分は 2 文字にする。
/// どの印も他の印の頭と重ならない。2 文字でも足りない分（鍵の数の 2 乗を超える分）には印を出さない。
pub(crate) fn labels(count: usize) -> Vec<String> {
    let keys: Vec<char> = KEYS.chars().collect();
    let size = keys.len();
    let count = count.min(size.saturating_mul(size));
    // 2 文字の印の頭に回す鍵の数。残りの鍵が 1 文字の印になる。
    let leads = (0..=size)
        .find(|leads| {
            size.saturating_sub(*leads)
                .saturating_add(leads.saturating_mul(size))
                >= count
        })
        .unwrap_or(size);
    let (singles, leading) = keys.split_at(size.saturating_sub(leads));
    let short = singles.iter().map(|key| String::from(*key));
    let long = leading.iter().flat_map(|lead| {
        keys.iter().map(move |key| {
            let mut label = String::from(*lead);
            label.push(*key);
            label
        })
    });
    short.chain(long).take(count).collect()
}

/// 印を出している間の状態。行の跳び先が残っていれば行を、無ければ列を選ぶ。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct EasyMotion {
    rows: Vec<u64>,
    columns: Vec<usize>,
    typed: String,
}

impl EasyMotion {
    /// 近い順に並べた行と列の跳び先から始める。印を配れない分は捨てる。
    pub(crate) fn new(mut rows: Vec<u64>, mut columns: Vec<usize>) -> Self {
        rows.truncate(labels(rows.len()).len());
        columns.truncate(labels(columns.len()).len());
        Self {
            rows,
            columns,
            typed: String::new(),
        }
    }

    /// 選ぶものが残っていないか。
    pub(crate) fn finished(&self) -> bool {
        self.rows.is_empty() && self.columns.is_empty()
    }

    /// 跳び先が 1 つだけなら、印を出さずに跳ぶ先。
    pub(crate) fn only(&self) -> Option<EasyStep> {
        match (self.rows.as_slice(), self.columns.as_slice()) {
            ([row], []) => Some(EasyStep::Row(*row)),
            ([], [column]) => Some(EasyStep::Column(*column)),
            _ => None,
        }
    }

    /// 鍵 `key` で印を絞る。当たれば、その軸の跳び先を空にして跳ぶ先を返す。
    pub(crate) fn key(&mut self, key: char) -> EasyStep {
        self.typed.push(key);
        let rows = !self.rows.is_empty();
        let count = if rows {
            self.rows.len()
        } else {
            self.columns.len()
        };
        let all = labels(count);
        let Some(index) = all.iter().position(|label| *label == self.typed) else {
            return if all.iter().any(|label| label.starts_with(&self.typed)) {
                EasyStep::Wait
            } else {
                EasyStep::Miss
            };
        };
        self.typed.clear();
        if rows {
            let row = self.rows.get(index).copied();
            self.rows.clear();
            row.map_or(EasyStep::Miss, EasyStep::Row)
        } else {
            let column = self.columns.get(index).copied();
            self.columns.clear();
            column.map_or(EasyStep::Miss, EasyStep::Column)
        }
    }

    /// 行番号の欄に出す印（表示順の行と印）。1 文字目を打った後は、その字で始まる印だけ。
    pub(crate) fn row_labels(&self) -> Vec<(u64, String)> {
        shown(&self.rows, &self.typed)
    }

    /// 列の見出しに出す印（表示の列と印）。行を選んでいる間は全部、列を選ぶ段では打った字で始まる印だけ。
    pub(crate) fn column_labels(&self) -> Vec<(usize, String)> {
        let typed = if self.rows.is_empty() {
            self.typed.as_str()
        } else {
            ""
        };
        shown(&self.columns, typed)
    }
}

fn shown<T: Copy>(targets: &[T], typed: &str) -> Vec<(T, String)> {
    targets
        .iter()
        .copied()
        .zip(labels(targets.len()))
        .filter(|(_, label)| label.starts_with(typed))
        .collect()
}

/// 跳び先 `targets` を、今の位置からの遠さ `far` の小さい順（同じ遠さなら小さい方が先）に並べる。
pub(crate) fn nearest<T: Copy + Ord>(mut targets: Vec<T>, far: impl Fn(T) -> T) -> Vec<T> {
    targets.sort_by_key(|target| (far(*target), *target));
    targets
}

#[cfg(test)]
mod tests {
    use super::{EasyMotion, KEYS, labels, nearest};
    use crate::easy_step::EasyStep;
    use alloc::{string::String, vec, vec::Vec};

    /// 印は跳び先と同じ数で、重ならず、どの印も他の印の頭にならない。鍵の数までは全部 1 文字。
    #[test]
    fn labels_are_unique_and_prefix_free() {
        let size = KEYS.chars().count();
        for count in [0, 1, size, size + 1, 60, 200, size * size] {
            let all = labels(count);
            assert_eq!(all.len(), count);
            for (index, label) in all.iter().enumerate() {
                assert!(
                    all.iter()
                        .enumerate()
                        .all(|(other, text)| other == index || !text.starts_with(label.as_str())),
                    "{label} が他の印の頭になっている（{count} 個）"
                );
            }
            if count <= size {
                assert!(all.iter().all(|label| label.chars().count() == 1));
            }
        }
        // 鍵の数の 2 乗を超える分には印を出さない。
        assert_eq!(labels(size * size + 5).len(), size * size);
    }

    /// 近い跳び先から 1 文字の印になる。
    #[test]
    fn near_targets_get_the_short_labels() {
        let all = labels(40);
        assert_eq!(all.first().map(String::as_str), Some("a"));
        let long: Vec<usize> = all.iter().map(|label| label.chars().count()).collect();
        assert!(long.windows(2).all(|pair| pair[0] <= pair[1]));
        assert_eq!(
            nearest(vec![1_u64, 2, 3, 7, 8], |row| row.abs_diff(4)),
            vec![3, 2, 1, 7, 8]
        );
    }

    /// 行を選んでから列を選ぶ。行を選んだ後は行の印が消え、列の印が残る。
    #[test]
    fn row_then_column() {
        let mut easy = EasyMotion::new(vec![5, 6, 7], vec![0, 1]);
        assert_eq!(easy.only(), None);
        assert_eq!(easy.row_labels().len(), 3);
        assert_eq!(easy.column_labels().len(), 2);
        assert_eq!(easy.key('s'), EasyStep::Row(6));
        assert!(easy.row_labels().is_empty());
        assert!(!easy.finished());
        assert_eq!(easy.key('a'), EasyStep::Column(0));
        assert!(easy.finished());
    }

    /// 2 文字の印は 1 文字目で絞り、当たらない鍵はやめる。
    #[test]
    fn two_keys_narrow_and_a_wrong_key_misses() {
        let rows: Vec<u64> = (0..40).collect();
        let mut easy = EasyMotion::new(rows, Vec::new());
        let last = labels(40).pop().unwrap();
        let mut keys = last.chars();
        assert_eq!(easy.key(keys.next().unwrap()), EasyStep::Wait);
        assert!(
            easy.row_labels()
                .iter()
                .all(|(_, label)| label.starts_with(&last[..1]))
        );
        assert_eq!(easy.key(keys.next().unwrap()), EasyStep::Row(39));
        let mut short = EasyMotion::new(vec![1, 2], Vec::new());
        assert_eq!(short.key('!'), EasyStep::Miss);
    }

    /// 跳び先が 1 つなら印を出さずに跳ぶ。
    #[test]
    fn a_single_target_jumps_at_once() {
        assert_eq!(
            EasyMotion::new(vec![9], Vec::new()).only(),
            Some(EasyStep::Row(9))
        );
        assert_eq!(
            EasyMotion::new(Vec::new(), vec![3]).only(),
            Some(EasyStep::Column(3))
        );
    }
}
