//! 検査規則に記載された出典。表示用に限り、参照先を開かない（ADR 0048）。
use alloc::string::String;
use nene_ledger_core::{date_order::DateOrder, date_reading::read_date};

/// 第2版の確認日と出典。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CheckSource {
    /// ファイル作成者が記載した確認日。
    pub verified: String,
    /// 自動でアクセスしない。
    pub url: String,
}

impl CheckSource {
    pub(crate) fn parse(lines: &mut core::str::Lines<'_>) -> Option<Self> {
        let date = lines.next()?.strip_prefix("verified ")?;
        if date.trim() != date
            || date.len() != 10
            || date.as_bytes().get(4) != Some(&b'-')
            || date.as_bytes().get(7) != Some(&b'-')
        {
            return None;
        }
        read_date(date, DateOrder::YearFirst)?;
        let url = lines.next()?.strip_prefix("source ")?;
        if url.len() > 2048 || !url.bytes().all(|b| b.is_ascii_graphic() && b != b'\\') {
            return None;
        }
        let host = url
            .strip_prefix("https://")?
            .split(['/', '?', '#'])
            .next()?;
        for part in host.split('.') {
            if part.is_empty()
                || part.starts_with('-')
                || part.ends_with('-')
                || !part.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            {
                return None;
            }
        }
        Some(Self {
            verified: String::from(date),
            url: String::from(url),
        })
    }
}
