//! `NeNe Ledger` の書き出し。保存の計画（core の `SavePlan`）を、同じフォルダの一時ファイルに書き、同期してから
//! 原本の名前に置き換える（ADR 0005 の 6・ADR 0025）。
//!
//! 🔴 原本はポート（`SourceBytes`）越しに読む。scan には依存しない（`PROJECT_LAYOUT` 第 2 節）。
//! ファイルとプロセスの番号を読める区画の 1 つ（ARC-007・CNF-012）。

pub mod encoding;
pub mod encoding_check_control;
pub mod encoding_check_failure;
pub mod encoding_check_job;
mod file_sink;
pub mod locating;
#[cfg(windows)]
mod lock_probe;
pub mod reading_failure;
mod reading_file;
pub mod reading_lookup;
mod reading_path;
pub mod reading_profile;
pub mod reading_record;
pub mod reading_store;
pub mod rename_replacing;
pub mod run_file_failure;
pub mod run_reader;
pub mod run_writer;
mod save_control;
pub mod save_failure;
pub mod save_job;
pub mod save_output;
pub mod saving;
pub mod stamping;
mod temporary_file;
mod watched_sink;
pub mod write_access;
