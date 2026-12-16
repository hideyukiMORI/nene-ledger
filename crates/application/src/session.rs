//! 窓が描く相手の口。

use alloc::string::String;

use nene_ledger_core::char_advances::CharAdvances;
use nene_ledger_core::frame::Frame;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::preedit::Preedit;

use crate::clipboard_text::ClipboardText;
use crate::intent::Intent;
use crate::pointer_shape::PointerShape;
use crate::window_view::WindowView;
use crate::zoom_level::ZoomLevel;

/// 入力欄の文字列を物理画素で測る。測定できない場合は None。
pub type TextMeasure<'a> = &'a dyn Fn(&str) -> Option<u32>;

/// 窓が描く相手の口（port）。合成ルートが組み、UI は描いて起こされたら取り込むだけ（ARC-011）。
pub trait Session {
    /// 未処理の全画面切り替え要求を一度だけ取り出す。
    fn take_fullscreen_toggle(&mut self) -> bool;

    /// 操作の一覧とその入力欄を使う間、上端から出した帯を残す。
    fn palette_open(&self) -> bool;
    /// 表の操作に文字キーを直接使う間は IME を通さない。
    fn vim_normal(&self) -> bool;
    /// 今の窓 `view` の画面。
    fn frame(&mut self, view: WindowView) -> Frame {
        self.frame_measured(view, &|_| None)
    }

    /// 入力欄の字を描画と同じ字体・倍率で測ってから画面を組む。
    fn frame_measured(
        &mut self,
        view: WindowView,
        measure: crate::session::TextMeasure<'_>,
    ) -> Frame;

    /// 窓が前面に来た。原本が外から変わっていないかを確かめる（ADR 0039 の決定 1）。`view` は今の窓。
    fn activated(&mut self, view: WindowView);

    /// 起こされた。作業のスレッドの知らせと時計の刻みを状態に取り込む。`view` は今の窓。
    fn refresh(&mut self, view: WindowView);

    /// 窓の大きさが変わった。`view` は変わった後の窓（広げて表の右に空きができれば、左へ隠れた列を戻す・GitHub Issue #265）。
    fn resized(&mut self, view: WindowView);

    /// 窓の名前（OS の窓の名前に付ける・未保存なら頭に印）。UI は描くたびに問い合わせ、変わっていれば付け直す。
    fn window_name(&self) -> String;

    /// UI が中身の字体から字の送り幅 `advances` を測った（窓を開いたとき・拡大と画面の倍率が変わったとき）。詳細ペインの
    /// 押した所・カーソルの棒・選択を実際の字に合わせる（GitHub Issue #462・#464）。
    fn measured(&mut self, advances: &CharAdvances);

    /// 描画と字の計測に使う表示言語（入力メソッドのロケールとは独立）。
    fn display_language(&self) -> nene_ledger_core::language::Language;

    /// 今の表と詳細ペインの文字の大きさ。UI はこれが変わったら中身の字を測り直す（ADR 0020）。
    fn zoom(&self) -> ZoomLevel;

    /// 利用者の意図。`view` は今の窓（1 画面の大きさを決める）。コピーなら、クリップボードに置く文字列を返す。
    fn intent(&mut self, intent: Intent, view: WindowView) -> Option<ClipboardText>;

    /// `intent`が返した文字列をOSへ置けたか。次のイベントより前に同期して一度だけ呼ぶ。
    fn clipboard_written(&mut self, succeeded: bool);

    /// IME の確定前の文字列が変わった（`None` で消えた・ADR 0026 の決定 4）。編集中のセルの中に描く。
    fn compose(&mut self, preedit: Option<Preedit>, view: WindowView);

    /// IME が文字列を確定した。編集の欄に挿す（パレットでは 1 字ずつ打ったのと同じ）。
    fn commit_text(&mut self, text: &str, view: WindowView);

    /// クリップボードの文字列 `text` を貼る（Ctrl+V・CLIP-01）。UI が OS のクリップボードから読んで渡す。
    /// 編集中なら欄に、パレットなら欄に、そうでなければ表に貼る。
    fn paste(&mut self, text: &str, view: WindowView);

    /// 窓にファイルが落とされた（ドラッグ＆ドロップ・CLIP-04）。`paths` は落とされたファイルの道筋（UI が OS の形から文字列に
    /// した）。どれも新しい窓で開く（施主の判断・GitHub Issue #243）。
    fn open_files(&mut self, paths: &[String]);

    /// IME の候補の窓を置く所（入力中の欄またはセルの窓内矩形）。無ければ `None`（UI は動かさない）。
    fn composition_area(&self, view: WindowView, measure: TextMeasure<'_>) -> Option<PixelRect>;

    /// 字を打ち始める欄またはセルの窓内矩形（編集中ならそのセル、そうでなければカーソルのセル）。無ければ `None`。
    /// 確定前の文字列を自分の窓に出す入力メソッドに、出す所を先に知らせる（X11 の XIM・GitHub Issue #749）。
    fn typing_area(&self, view: WindowView, measure: TextMeasure<'_>) -> Option<PixelRect>;

    /// 指がボタンを押さずに中身の `at` へ動いた（`None` は中身の外）。見た目が変わるなら `true`（描き直す）。
    fn hover(&mut self, at: Option<PixelPoint>, view: WindowView) -> bool;

    /// 中身の上で出すカーソルの形（最後の `hover` と、押している間の状態から・Issue #64）。
    fn pointer_shape(&self) -> PointerShape;

    /// 閉じるよう求められた（× のボタン・Alt+F4・窓の管理者）。すぐ閉じてよければ `true`。
    /// 未保存の書き換えがあれば尋ねる画面を出して `false`（UI は窓を閉じずに描き直す・ADR 0026 の決定 7）。
    fn close(&mut self) -> bool;

    /// 描く相手が閉じると決めた（尋ねる画面で選んだ・保存が終わった）。UI は窓を閉じる。
    fn finished(&self) -> bool;
}
