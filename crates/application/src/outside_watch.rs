//! 原本が外から変わったかと、書き換えを捨てて読み直す問いの状態（ADR 0039）。

use crate::outside_change::OutsideChange;

/// 原本が外から変わったかと、書き換えを捨てて読み直す問いの状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OutsideWatch {
    change: Option<OutsideChange>,
    armed: bool,
    rescuable: bool,
    asking: bool,
}

impl OutsideWatch {
    /// 開いたときのまま。
    #[must_use]
    pub const fn unchanged() -> Self {
        Self {
            change: None,
            armed: false,
            rescuable: false,
            asking: false,
        }
    }

    /// 外から変わっていれば、その様子。
    #[must_use]
    pub const fn change(&self) -> Option<OutsideChange> {
        self.change
    }

    /// 比べた結果 `change` を覚える。様子が変われば、読み直しの問いはやめる。
    pub fn set(&mut self, change: Option<OutsideChange>) {
        self.observe(change, false, false);
    }

    /// 外部変更と古い原本の可読性を観測した。新しい変化で未保存編集があれば選択を尋ねる。
    pub fn observe(&mut self, change: Option<OutsideChange>, rescuable: bool, edited: bool) {
        if self.change != change {
            self.armed = false;
            self.asking = change.is_some() && edited;
        }
        self.change = change;
        self.rescuable = change.is_some() && rescuable;
    }

    /// 古い原本から別名保存できるか。
    #[must_use]
    pub const fn rescuable(&self) -> bool {
        self.rescuable
    }

    /// 外部変更後の選択を尋ねているか。
    #[must_use]
    pub const fn asking(&self) -> bool {
        self.asking
    }

    /// 外部変更の選択を出す、または閉じる。
    pub const fn ask(&mut self, asking: bool) {
        self.asking = asking;
    }

    /// 確認画面で明示して編集の破棄を選んだ。既存の読込経路が一度で受ける。
    pub const fn confirm_reload(&mut self) {
        self.asking = false;
        self.armed = true;
    }

    /// 読み直しのほかの操作が来たので、読み直しの問いをやめる。
    pub const fn disarm(&mut self) {
        self.armed = false;
    }

    /// 読み直しを求められた。読み直してよければ `true`。書き換えがあれば（`edited`）一度尋ねて `false` を返し、続けて
    /// もう一度求められたら `true`。
    pub const fn reload_requested(&mut self, edited: bool) -> bool {
        self.asking = false;
        let allowed = !edited || self.armed;
        self.armed = !allowed;
        allowed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_edited_table_reloads_only_on_the_second_request() {
        let mut watch = OutsideWatch::unchanged();
        assert!(watch.reload_requested(false));
        assert!(!watch.reload_requested(true));
        assert!(watch.reload_requested(true));
        assert!(!watch.reload_requested(true));
        watch.disarm();
        assert!(!watch.reload_requested(true));
        // 様子が変われば尋ね直す。同じ様子なら問いは続く。
        watch.set(Some(OutsideChange::Changed));
        assert_eq!(watch.change(), Some(OutsideChange::Changed));
        assert!(!watch.reload_requested(true));
        watch.set(Some(OutsideChange::Changed));
        assert!(watch.reload_requested(true));
    }
}
