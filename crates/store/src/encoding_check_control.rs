//! 文字コード検査の中止と、調べたセル数。原本や保存先は変更しない。

use nene_ledger_application::wakeup::Wakeup;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

/// 作業からだけセル数を増やし、画面から中止を求める。
pub struct EncodingCheckControl {
    cancelled: AtomicBool,
    checked: AtomicU64,
    wakeup: Arc<dyn Wakeup>,
}

impl EncodingCheckControl {
    pub(crate) fn new(wakeup: Arc<dyn Wakeup>) -> Self {
        Self {
            cancelled: AtomicBool::new(false),
            checked: AtomicU64::new(0),
            wakeup,
        }
    }

    /// 次の検査の区切りで止める。
    pub fn cancel(&self) {
        self.cancelled.store(true, Ordering::Release);
    }

    /// 中止を求められたか。
    #[must_use]
    pub fn stopped(&self) -> bool {
        self.cancelled.load(Ordering::Acquire)
    }

    /// 1セルを調べる。進捗は4096セルごとに画面へ知らせる。
    pub fn examined(&self) {
        let previous = self.checked.fetch_add(1, Ordering::Relaxed);
        if previous.is_multiple_of(4096) {
            self.wakeup.wake();
        }
    }

    /// 調べ始めたセル数。成功時だけ全件の数と扱う。
    #[must_use]
    pub fn checked(&self) -> u64 {
        self.checked.load(Ordering::Relaxed)
    }
}

impl std::fmt::Debug for EncodingCheckControl {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("EncodingCheckControl")
            .field("cancelled", &self.cancelled)
            .field("checked", &self.checked)
            .finish_non_exhaustive()
    }
}
