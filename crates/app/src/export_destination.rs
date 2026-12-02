//! 書き出し1回の保存先と、上書きを認めた時点の印（ADR 0036・JP-02）。

use nene_ledger_application::save_target::SaveTarget;
use nene_ledger_store::save_failure::SaveFailure;
use nene_ledger_store::stamping::target_state;
use std::path::{Path, PathBuf};

/// 往復文字の確認後も同じ保存先の印を使う。別の書き出しへ確認を持ち越さない。
#[derive(Debug)]
pub(crate) struct ExportDestination {
    path: PathBuf,
    expected: SaveTarget,
    roundtrip_confirmed: bool,
}

impl ExportDestination {
    pub(crate) fn new(path: &Path) -> Result<Self, SaveFailure> {
        Ok(Self {
            path: path.to_path_buf(),
            expected: target_state(path).map_err(SaveFailure::Target)?,
            roundtrip_confirmed: false,
        })
    }

    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    pub(crate) const fn expected(&self) -> SaveTarget {
        self.expected
    }

    pub(crate) const fn roundtrip_confirmed(&self) -> bool {
        self.roundtrip_confirmed
    }

    pub(crate) fn confirmed(mut self) -> Self {
        self.roundtrip_confirmed = true;
        self
    }
}
