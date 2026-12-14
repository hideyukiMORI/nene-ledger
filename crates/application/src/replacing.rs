//! 一時ファイルで原本を置き換えるポート（ADR 0025 の決定 4）。

use crate::replace_failure::ReplaceFailure;

/// 一時ファイルで原本を置き換えるポート。Linux の実装は store（`rename`）、Windows の実装は adapters-windows
/// （`ReplaceFileW` と再試行）にあり、合成ルートが OS で選んで store に渡す。
pub trait Replacing {
    /// ファイルの場所（std の道筋）。application は `no_std` なので、型は実装が決める。
    type Location: ?Sized;

    /// `replacement`（同じフォルダの一時ファイル）を、`target` の名前に置き換える。成功したら `replacement` は無くなる。
    ///
    /// # Errors
    ///
    /// [`ReplaceFailure`] のとおり。
    fn replace(
        &self,
        replacement: &Self::Location,
        target: &Self::Location,
    ) -> Result<(), ReplaceFailure>;

    /// 自動で再試行する実装は、待ち時間の後に `unchanged` を照会してから次の置き換えを試す。
    /// 最初の確認は呼び出し側が済ませる。既定は自動再試行をしない。
    ///
    /// # Errors
    ///
    /// 再確認で元の状態を確認できなければ [`ReplaceFailure::ChangedOutside`]。ほかは置き換えの失敗。
    fn replace_with_retry_check(
        &self,
        replacement: &Self::Location,
        target: &Self::Location,
        _unchanged: &dyn Fn() -> bool,
    ) -> Result<(), ReplaceFailure> {
        self.replace(replacement, target)
    }

    /// 標準のファイル情報でリンク数を読めない OS で、保存先のリンク数を調べる。
    /// 標準の情報で調べられる場合は既定のままでよい。
    ///
    /// # Errors
    ///
    /// 対応する OS で確認できないときは、置き換えを始めずに失敗を伝える。
    fn check_links(&self, _target: &Self::Location) -> Result<(), ReplaceFailure> {
        Ok(())
    }

    /// フォルダ `folder` のあるボリュームの、今の利用者が使える空きのバイト数（保存を書き始める前に確かめる・SAVE-02・
    /// ADR 0025 の決定 2・GitHub Issue #515）。OS から読めない・読む口が無いなら `None`（確かめずに書く）。既定は `None`
    /// （std には空きを読む API が無い。Unix は `rustix` を足すかを M2 の終わりに決める・ADR 0025 の施主の判断 6）。
    fn free_space(&self, _folder: &Self::Location) -> Option<u64> {
        None
    }
}

/// 保存先の名前が複数なら、置き換えでリンクを切らない（ADR 0025 の決定 5）。
///
/// # Errors
///
/// 2 つ以上のときにリンク数を添えて断る。
pub const fn check_link_count(count: u64) -> Result<(), ReplaceFailure> {
    if count > 1 {
        return Err(ReplaceFailure::HardLinked(count));
    }
    Ok(())
}
