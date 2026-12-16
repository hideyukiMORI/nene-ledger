//! 隣に開いた表の所有者（ADR 0050）。

use crate::viewer::Viewer;
use nene_ledger_application::document::pane_buffer::PaneBuffer;

/// 同じ原本では表示だけを分け、別の原本では読取・編集・保存の仕事も分ける。
#[derive(Debug)]
pub(crate) enum OtherPane {
    Shared(Box<PaneBuffer>),
    Separate(Box<Viewer>),
}
