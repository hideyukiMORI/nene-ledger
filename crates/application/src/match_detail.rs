//! 不一致を候補単位でたどる。重複は対を作らず一行ずつ提示する（DIFF-02）。
use crate::{match_entry::MatchEntry, match_kind::MatchKind, match_record::MatchRecord};
use alloc::vec::Vec;

/// 結果の添字と、同じキーの中で左、右の順に数えた候補位置。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MatchDetail {
    group: usize,
    candidate: usize,
}

impl MatchDetail {
    /// 一致を除いた参照だけを持つ。一意な変更は一対で一件。
    #[must_use]
    pub fn exceptions(entries: &[MatchEntry]) -> Vec<Self> {
        let mut out = Vec::new();
        for (group, entry) in entries.iter().enumerate() {
            let count = match entry.kind {
                MatchKind::Equal => 0,
                MatchKind::Changed => 1,
                MatchKind::LeftOnly
                | MatchKind::RightOnly
                | MatchKind::Duplicate
                | MatchKind::Missing => entry
                    .group
                    .left
                    .len()
                    .saturating_add(entry.group.right.len()),
            };
            out.extend((0..count).map(|candidate| Self { group, candidate }));
        }
        out
    }

    /// 対応の確定した変更だけで両側を同時に返す。
    #[must_use]
    pub fn resolve(
        self,
        entries: &[MatchEntry],
    ) -> Option<(&MatchEntry, [Option<&MatchRecord>; 2])> {
        let entry = entries.get(self.group)?;
        let group = &entry.group;
        let left = group.left.get(self.candidate);
        let right = if entry.kind == MatchKind::Changed {
            group.right.first()
        } else {
            self.candidate
                .checked_sub(group.left.len())
                .and_then(|i| group.right.get(i))
        };
        Some((entry, [left, right]))
    }
}
