//! 窓を出して、閉じられるまで描き続ける。

use std::sync::Arc;

use nene_ledger_application::click_count::ClickCount;
use nene_ledger_application::intent::Intent;
use nene_ledger_application::pointer_shape::PointerShape;
use nene_ledger_application::selection_mode::SelectionMode;
use nene_ledger_application::session::Session;
use nene_ledger_application::wakeup::Wakeup;
use nene_ledger_application::window_view::WindowView;
use nene_ledger_application::zoom_level::ZoomLevel;
use nene_ledger_core::chrome_hit::ChromeHit;
use nene_ledger_core::pixel_point::PixelPoint;
use nene_ledger_core::pixel_rect::PixelRect;
use nene_ledger_core::pixel_size::PixelSize;
use nene_ledger_core::pointer_point::PointerPoint;
use x11rb::protocol::Event;
use x11rb::protocol::xproto::{KEY_PRESS_EVENT, KeyPressEvent, NotifyMode};
use x11rb::x11_utils::TryParse;

use crate::chrome_action::ChromeAction;
use crate::cursor_shape::CursorShape;
use crate::drop_step::DropStep;
use crate::frame_surface::{measure, measure_advances, paint};
use crate::key_intent::button_intent;
use crate::paste_receipt::PasteReceipt;
use crate::pointer_at::PointerAt;
use crate::screen::Screen;
use crate::step::Step;
use crate::ui_failure::UiFailure;
use crate::viewport::Viewport;
use crate::x11_window::{LEFT_BUTTON, X11Window};
use crate::xim_client::{KEY_PRESS, KEY_RELEASE};
use crate::xim_effect::XimEffect;

/// 最初の窓の大きさ。画面ごとの倍率と、前回の大きさの記憶を入れるまでの仮。
const INITIAL_SIZE: PixelSize = PixelSize::new_const(1024, 640);
/// 入力メソッドに名乗るロケールの既定（合成ルートが利用者のロケールを渡さなかったとき）。
const NEUTRAL_LOCALE: &str = "en_US.UTF-8";

/// X11 の画面。窓を開き、作業のスレッドに起こす口を渡し、閉じられるまで `Session` を描く。
#[derive(Debug)]
pub struct Ui {
    window: X11Window,
    locale: String,
}

impl Ui {
    /// 窓を開く。`title` は窓の題名（タスクバーなどウィンドウマネージャーが見せる名前）。
    ///
    /// # Errors
    ///
    /// X サーバにつなげない・画面の形式が違うとき。
    pub fn open(title: &str) -> Result<Self, UiFailure> {
        Ok(Self {
            window: X11Window::open(INITIAL_SIZE, title)?,
            locale: String::from(NEUTRAL_LOCALE),
        })
    }

    /// 入力メソッド（XIM サーバ）に名乗るロケールを `locale` にする（`ja_JP.UTF-8` など・FR-020・ADR 0026）。
    /// 環境を読むのはアダプタの役目なので、値で受け取る（RS-015）。
    #[must_use]
    pub fn with_input_locale(mut self, locale: &str) -> Self {
        locale.clone_into(&mut self.locale);
        self
    }

    /// 作業のスレッドからこの窓を起こす口。
    #[must_use]
    pub fn wakeup(&self) -> Arc<dyn Wakeup> {
        Arc::new(self.window.wakeup())
    }

    /// OS の文字の倍率（百分率・X の資源の `Xft.dpi` から・読めなければ 100・A11Y-03・GitHub Issue #263）。
    #[must_use]
    pub fn text_scale(&self) -> u32 {
        self.window.text_scale()
    }

    /// 閉じられるまで `session` を描く。起こされたら取り込み、キーとホイールは意図にして渡し、
    /// タイトルバーと縁の操作はウィンドウマネージャーに頼み、描き直す（ARC-011・ADR 0013）。
    ///
    /// # Errors
    ///
    /// 接続が切れた・描けないとき。
    pub fn run<S: Session>(self, session: &mut S) -> Result<(), UiFailure> {
        let language = session.display_language();
        let family = crate::frame_surface::select_family(language)?;
        let mut screen = Screen::new(
            Viewport::new(
                INITIAL_SIZE,
                measure(ZoomLevel::hundred(), family)?,
                self.window.placement()?,
            ),
            self.window.input_method(&self.locale)?,
            (language, family),
        );
        session.measured(&measure_advances(ZoomLevel::hundred(), family)?);
        loop {
            let event = self.window.next_event()?;
            match self.respond(session, &event, &mut screen)? {
                Step::Wait => {}
                // 閉じる頼み（窓の管理者・× のボタン）は描く相手に尋ねる。未保存なら尋ねる画面を出して残る（ADR 0026）。
                Step::Quit if session.close() => return Ok(()),
                Step::Redraw | Step::Quit => self.redraw(session, &mut screen)?,
            }
            if session.take_fullscreen_toggle() {
                self.window.toggle_fullscreen()?;
            }
            // 尋ねる画面で選んだ・保存が終わったので、描く相手が閉じると決めた。
            if session.finished() {
                return Ok(());
            }
        }
    }

    /// 描き直す。拡大が変わっていたら中身の字を測り直す（段階は application が決める・ADR 0020）。
    fn redraw<S: Session>(&self, session: &mut S, screen: &mut Screen) -> Result<(), UiFailure> {
        let previous = screen.viewport();
        screen.set_viewport(
            previous.placed(previous.placement().with_palette(session.palette_open())),
        );
        let zoom = session.zoom();
        let language = session.display_language();
        let switched = language != screen.font().0;
        if switched {
            let font = crate::frame_surface::select_family(language)?;
            let viewport = screen.viewport();
            screen.set_viewport(Viewport::new(
                viewport.size(),
                measure(ZoomLevel::hundred(), font)?,
                viewport.placement(),
            ));
            screen.set_font(language, font);
        }
        let family = screen.font().1;
        if switched || zoom != screen.zoom() {
            screen.set_zoom(zoom, measure(zoom, family)?);
            // 送り幅も測り直して渡す（GitHub Issue #464）。
            session.measured(&measure_advances(zoom, family)?);
        }
        let name = session.window_name();
        if screen.rename(&name) {
            self.window.rename(&name)?;
        }
        let width = |text: &str| crate::frame_surface::chrome_width(text, family);
        let frame = session.frame_measured(screen.view(), &width);
        self.window.present(&paint(&frame, zoom, family)?)?;
        // 入力メソッドの窓（候補・サーバが描く確定前の文字列）を、入力位置の下に出させる。
        if let Some(spot) = session
            .typing_area(screen.view(), &width)
            .and_then(spot_below)
        {
            screen.input().place(spot)?;
        }
        Ok(())
    }

    /// 1 つのイベントに応える。
    ///
    /// X のイベントは開いた集合なので `match` の `_` ではなく `if let` の連なりで書く（Rust 規約 第 4 節）。
    fn respond<S: Session>(
        &self,
        session: &mut S,
        event: &Event,
        screen: &mut Screen,
    ) -> Result<Step, UiFailure> {
        if self.window.is_close_request(event) {
            return Ok(Step::Quit);
        }
        if let Some(effects) = screen.input().handle(event)? {
            return self.input_effects(session, effects, screen);
        }
        if let Event::ConfigureNotify(configure) = event
            && self.window.owns(configure.window)
        {
            let size = PixelSize::new(u32::from(configure.width), u32::from(configure.height));
            if size == screen.viewport().size() {
                return Ok(Step::Wait);
            }
            // 縮んだときは Expose が来ないので、ここで描き直す（ボタンの位置が右の端に付いて動く）。
            screen.set_viewport(screen.viewport().resized(size));
            session.resized(screen.view());
            return Ok(Step::Redraw);
        }
        if self.window.is_state_change(event) {
            return self.placement_changed(session, screen);
        }
        if let Event::KeyPress(key) = event
            && let Some(action) = self.window.window_key(key.detail, key.state)
        {
            return self.perform(action, PointerAt::new(key.root_x, key.root_y, key.time));
        }
        if let Some(step) = input_event(session, event, screen)? {
            return Ok(step);
        }
        let changed = update_title(session, event, screen);
        let client = client_pointer_event(session, event, screen);
        let client = if changed { Some(Step::Redraw) } else { client };
        if let Some(step) = self.pointer_event(event, screen, session.pointer_shape())? {
            return Ok(merged(client, step));
        }
        if let Some(step) = client {
            return Ok(step);
        }
        if let Some(step) = self.intent_event(session, event, screen)? {
            return Ok(step);
        }
        if let Some(step) = self.clipboard_event(event, screen)? {
            return Ok(step);
        }
        if let Some(step) = self.transfer_event(session, event, screen)? {
            return Ok(step);
        }
        if self.roused(session, event, screen.view()) {
            return Ok(Step::Redraw);
        }
        Ok(
            if matches!(event, Event::Expose(expose) if expose.count == 0) {
                Step::Redraw
            } else {
                Step::Wait
            },
        )
    }

    fn placement_changed<S: Session>(
        &self,
        session: &mut S,
        screen: &mut Screen,
    ) -> Result<Step, UiFailure> {
        let viewport = screen.viewport();
        let placement = self.window.placement()?;
        // ほかの属性だけ変わったときは、一時表示中の帯を保つ。
        if placement.is_fullscreen() && viewport.placement().is_fullscreen() {
            return Ok(Step::Wait);
        }
        screen.set_viewport(viewport.placed(placement));
        if placement.is_fullscreen() != viewport.placement().is_fullscreen() {
            session.resized(screen.view());
        }
        Ok(Step::Redraw)
    }

    /// 落とされたファイルと、求めた貼り付けの答え。どちらのイベントでもなければ `None`。
    fn transfer_event<S: Session>(
        &self,
        session: &mut S,
        event: &Event,
        screen: &mut Screen,
    ) -> Result<Option<Step>, UiFailure> {
        match self.window.drop_event(event, screen.drop_source())? {
            Some(DropStep::Dropped(paths)) => {
                session.open_files(&paths);
                return Ok(Some(Step::Redraw));
            }
            Some(DropStep::Handled) => return Ok(Some(Step::Wait)),
            None => {}
        }
        let property = self.window.paste_property(screen.paste_slot());
        match self
            .window
            .pasted_text(event, (screen.incoming_paste(), property))?
        {
            Some(PasteReceipt::Done(text)) => {
                session.paste(&text, screen.view());
                return Ok(Some(Step::Redraw));
            }
            Some(PasteReceipt::Pending) => return Ok(Some(Step::Wait)),
            None => {}
        }
        Ok(None)
    }

    /// 裏の仕事に起こされたか、窓が前面に来たか。起こされたなら知らせを取り込ませ、前面に来たなら原本が外から変わって
    /// いないかを確かめさせる（ADR 0039 の決定 1）。どちらでもなければ `false`。
    fn roused<S: Session>(&self, session: &mut S, event: &Event, view: WindowView) -> bool {
        if self.window.is_wake(event) {
            session.refresh(view);
            return true;
        }
        let focused = matches!(event, Event::FocusIn(_));
        if focused {
            session.activated(view);
        }
        focused
    }

    /// 入力メソッドの伝言が求めたことを中身へ渡す（FR-020・ADR 0026 の決定 4）。確定は欄に挿し、確定前の文字列は欄に
    /// 出し、サーバが使わなかったキーは keysym から打つ従来の経路で扱う。
    fn input_effects<S: Session>(
        &self,
        session: &mut S,
        effects: Vec<XimEffect>,
        screen: &mut Screen,
    ) -> Result<Step, UiFailure> {
        let mut step = Step::Wait;
        for effect in effects {
            step = Step::Redraw;
            match effect {
                XimEffect::Commit(text) => session.commit_text(&text, screen.view()),
                XimEffect::Compose(preedit) => session.compose(preedit, screen.view()),
                XimEffect::Key(bytes) => self.returned_key(session, &bytes, screen)?,
            }
        }
        Ok(step)
    }

    /// 入力メソッドが使わずに返したキー。押したイベントだけを意図にする（離したイベントは使わない）。
    fn returned_key<S: Session>(
        &self,
        session: &mut S,
        bytes: &[u8; 32],
        screen: &mut Screen,
    ) -> Result<(), UiFailure> {
        if let Ok((key, _rest)) = KeyPressEvent::try_parse(bytes)
            && key.response_type & 0x7f == KEY_PRESS_EVENT
        {
            self.intent_event(session, &Event::KeyPress(key), screen)?;
        }
        Ok(())
    }

    fn request_paste<S: Session>(
        &self,
        session: &mut S,
        screen: &mut Screen,
        time: u32,
    ) -> Result<(), UiFailure> {
        // 自分が持ち主なら、持っている文字列をそのまま貼る。そうでなければ持ち主に求め、答えを待つ（CLIP-01）。
        if let Some(text) = screen.clipboard().map(|text| String::from(text.as_str())) {
            session.paste(&text, screen.view());
        } else {
            // 前の受け取りが途中で止まっていても、新しく求める（途中の中身は捨てる）。
            *screen.incoming_paste() = None;
            let slot = screen.next_paste_slot();
            self.window
                .request_clipboard(time, self.window.paste_property(slot))?;
        }
        Ok(())
    }

    /// キーとボタンを意図にして渡す。コピーで文字列が返れば、そのキーの時刻でクリップボードの持ち主になる。
    /// 意図にならなければ `None`。
    fn intent_event<S: Session>(
        &self,
        session: &mut S,
        event: &Event,
        screen: &mut Screen,
    ) -> Result<Option<Step>, UiFailure> {
        let (intent, time) = if let Event::KeyPress(key) = event {
            let normal = session.vim_normal();
            (
                self.window.key_intent(key.detail, key.state, normal),
                key.time,
            )
        } else if let Event::ButtonPress(button) = event {
            let intent = button_intent(button.detail, button.state, button.event_x, button.event_y);
            // 表の上の 2 度目の左の押しはダブルクリック、3 度目はトリプルクリック（Shift・Ctrl を押していないとき・
            // ADR 0026 の決定 1・GitHub Issue #468）。
            let intent = match intent {
                Some(Intent::Point {
                    at,
                    mode: SelectionMode::Collapse,
                }) => Some(
                    match screen.pointer_mut().client_press(PointerAt::new(
                        button.root_x,
                        button.root_y,
                        button.time,
                    )) {
                        2 => Intent::DoubleClick {
                            at,
                            count: ClickCount::Second,
                        },
                        3 => Intent::DoubleClick {
                            at,
                            count: ClickCount::Third,
                        },
                        _ => Intent::Point {
                            at,
                            mode: SelectionMode::Collapse,
                        },
                    },
                ),
                other => other,
            };
            (intent, button.time)
        } else {
            return Ok(None);
        };
        let Some(intent) = intent else {
            return Ok(None);
        };
        if intent == Intent::Paste {
            self.request_paste(session, screen, time)?;
            return Ok(Some(Step::Redraw));
        }
        if let Intent::Point { .. } | Intent::DoubleClick { .. } = intent {
            // 離すまで、指の動きはドラッグとして中身へ渡す（押している間は X が指を窓に結び付ける）。
            screen.set_holding(true);
        }
        if let Some(text) = session.intent(intent, screen.view()) {
            let owned = self.window.own_clipboard(time);
            session.clipboard_written(matches!(owned, Ok(true)));
            if owned? {
                screen.set_clipboard(Some(text));
            }
        }
        Ok(Some(Step::Redraw))
    }

    /// クリップボードの求めに応え、手放す知らせで中身を捨てる。クリップボードのイベントでなければ `None`。
    fn clipboard_event(
        &self,
        event: &Event,
        screen: &mut Screen,
    ) -> Result<Option<Step>, UiFailure> {
        if let Event::SelectionRequest(request) = event {
            self.window.answer_clipboard(request, screen.clipboard())?;
            return Ok(Some(Step::Wait));
        }
        if self.window.is_clipboard_lost(event) {
            screen.set_clipboard(None);
            return Ok(Some(Step::Wait));
        }
        Ok(None)
    }

    /// 左のボタン・マウスの動き・窓の外へ出たこと。飾りの操作に当たらなければ `None`（ホイールなどは次へ回す）。
    /// `shape` は中身が求めるカーソルの形（中身へ渡した後のもの）。
    fn pointer_event(
        &self,
        event: &Event,
        screen: &mut Screen,
        shape: PointerShape,
    ) -> Result<Option<Step>, UiFailure> {
        let viewport = screen.viewport();
        let (action, at) = if let Event::ButtonPress(press) = event {
            if press.detail == 3 && viewport.hit(press.event_x, press.event_y) == ChromeHit::Caption
            {
                self.window.window_menu(Some(PointerAt::new(
                    press.root_x,
                    press.root_y,
                    press.time,
                )))?;
                return Ok(Some(Step::Wait));
            }
            if press.detail != LEFT_BUTTON {
                return Ok(None);
            }
            let at = PointerAt::new(press.root_x, press.root_y, press.time);
            let hit = viewport.hit(press.event_x, press.event_y);
            if hit == ChromeHit::Client {
                // 中身のクリックはセルを選ぶ意図にする（次の段で）。
                return Ok(None);
            }
            (screen.pointer_mut().press(hit, at), at)
        } else if let Event::ButtonRelease(release) = event {
            if release.detail != LEFT_BUTTON {
                return Ok(None);
            }
            let at = PointerAt::new(release.root_x, release.root_y, release.time);
            let hit = viewport.hit(release.event_x, release.event_y);
            (screen.pointer_mut().release(hit), at)
        } else if let Event::MotionNotify(motion) = event {
            let at = PointerAt::new(motion.root_x, motion.root_y, motion.time);
            let hit = viewport.hit(motion.event_x, motion.event_y);
            self.show_cursor(CursorShape::of(hit, shape), screen)?;
            (screen.pointer_mut().motion(hit, at), at)
        } else if let Event::LeaveNotify(leave) = event {
            let at = PointerAt::new(leave.root_x, leave.root_y, leave.time);
            (screen.pointer_mut().leave(), at)
        } else {
            return Ok(None);
        };
        if viewport.placement().is_fullscreen() {
            if action == ChromeAction::ToggleMaximize {
                self.window.toggle_fullscreen()?;
                return Ok(Some(Step::Redraw));
            }
            if action == ChromeAction::Move {
                return Ok(Some(Step::Wait));
            }
        }
        self.perform(action, at).map(Some)
    }

    /// カーソルを `shape` にする。変わったときだけ X に送る。
    fn show_cursor(&self, shape: CursorShape, screen: &mut Screen) -> Result<(), UiFailure> {
        if shape != screen.cursor() {
            self.window.set_cursor(shape)?;
            screen.set_cursor(shape);
        }
        Ok(())
    }

    /// 飾りの操作が求めることを、ウィンドウマネージャーへの頼みに写す（ADR 0013 の決定 2）。
    fn perform(&self, action: ChromeAction, at: PointerAt) -> Result<Step, UiFailure> {
        match action {
            ChromeAction::Nothing => return Ok(Step::Wait),
            ChromeAction::Redraw => return Ok(Step::Redraw),
            ChromeAction::Menu => self.window.window_menu(None)?,
            ChromeAction::Close => return Ok(Step::Quit),
            ChromeAction::Move => self.window.begin_move_resize(None, at)?,
            ChromeAction::Resize(edge) => {
                self.window.begin_move_resize(Some(edge), at)?;
            }
            ChromeAction::ToggleMaximize => self.window.toggle_maximize()?,
            ChromeAction::Minimize => self.window.minimize()?,
        }
        Ok(Step::Wait)
    }
}

/// 焦点の出入りを入力メソッドに知らせ、キーを入力メソッドへ転送する。転送したキーと、離したキーはここで終わり
/// （`Some`）。入力メソッドが居ない・転送を求めていないキーは `None`（従来の経路へ）。
fn input_event<S: Session>(
    session: &mut S,
    event: &Event,
    screen: &mut Screen,
) -> Result<Option<Step>, UiFailure> {
    if let Event::FocusIn(focus) = event {
        if is_real_focus_change(focus.mode) {
            screen.input().set_focus(!session.vim_normal())?;
        }
    } else if let Event::FocusOut(focus) = event {
        if !is_real_focus_change(focus.mode) {
            return Ok(None);
        }
        screen.input().set_focus(false)?;
        // 焦点が去ったら、サーバの知らせを待たずに確定前の文字列を消す（欄に残さない）。
        session.compose(None, screen.view());
        return Ok(Some(Step::Redraw));
    } else if let Event::KeyPress(key) = event {
        screen.input().set_focus(!session.vim_normal())?;
        if session.vim_normal() {
            return Ok(None);
        }
        return Ok(screen
            .input()
            .forward_key(KEY_PRESS, key)?
            .then_some(Step::Wait));
    } else if let Event::KeyRelease(key) = event {
        if !session.vim_normal() {
            screen.input().forward_key(KEY_RELEASE, key)?;
        }
        return Ok(Some(Step::Wait));
    }
    Ok(None)
}

/// 焦点が本当に移ったか。キーボードの掴み（ほかのアプリの一括のキー・窓の切り替えの一覧）の始まりと終わりは数えない
/// （打っている途中の確定前の文字列を消さない）。
fn is_real_focus_change(mode: NotifyMode) -> bool {
    mode != NotifyMode::GRAB && mode != NotifyMode::UNGRAB
}

/// 入力メソッドに知らせる「打っている所」。打ち始めるセル `cell` の左下の点（X の 16 ビットの座標に収まるとき）。
fn spot_below(cell: PixelRect) -> Option<(i16, i16)> {
    let bottom = cell.origin().y().checked_add(cell.size().height())?;
    Some((
        i16::try_from(cell.origin().x()).ok()?,
        i16::try_from(bottom).ok()?,
    ))
}

/// 表のドラッグ中は帯で選択先を覆わない。描画と当たり判定で同じ配置を使う。
fn update_title<S: Session>(session: &S, event: &Event, screen: &mut Screen) -> bool {
    let viewport = screen.viewport();
    if !viewport.placement().is_fullscreen() || screen.holding() {
        return false;
    }
    let y = if let Event::MotionNotify(motion) = event {
        u32::try_from(motion.event_y).ok()
    } else if let Event::LeaveNotify(_) = event {
        None
    } else {
        return false;
    };
    let next = screen
        .view()
        .chrome()
        .pointer_placement(y, session.palette_open());
    if next == viewport.placement() {
        return false;
    }
    screen.set_viewport(viewport.placed(next));
    true
}

/// 中身へ渡す指の動き。中身の上で押したまま動かせばドラッグ、離せば終わり。押していなければ指が乗った所を知らせる。
/// 中身へ渡すイベントでなければ `None`（飾りの操作は次の段で）。
fn client_pointer_event<S: Session>(
    session: &mut S,
    event: &Event,
    screen: &mut Screen,
) -> Option<Step> {
    if let Event::MotionNotify(motion) = event {
        if screen.holding() {
            let at = PointerPoint::new(i32::from(motion.event_x), i32::from(motion.event_y));
            session.intent(Intent::Drag { at }, screen.view());
            return Some(Step::Redraw);
        }
        let at = (screen.viewport().hit(motion.event_x, motion.event_y) == ChromeHit::Client)
            .then(|| {
                Some(PixelPoint::new(
                    u32::try_from(motion.event_x).ok()?,
                    u32::try_from(motion.event_y).ok()?,
                ))
            })
            .flatten();
        return session.hover(at, screen.view()).then_some(Step::Redraw);
    }
    if let Event::ButtonRelease(release) = event
        && release.detail == LEFT_BUTTON
        && screen.holding()
    {
        screen.set_holding(false);
        session.intent(Intent::Release, screen.view());
        return Some(Step::Redraw);
    }
    if let Event::LeaveNotify(_) = event
        && !screen.holding()
    {
        return session.hover(None, screen.view()).then_some(Step::Redraw);
    }
    None
}

/// 中身へ渡した結果 `client` と、飾りの操作の結果 `chrome` を合わせる（どちらかが描き直すなら描き直す）。
fn merged(client: Option<Step>, chrome: Step) -> Step {
    match (client, chrome) {
        (_, Step::Quit) => Step::Quit,
        (Some(Step::Redraw), Step::Wait | Step::Redraw) | (_, Step::Redraw) => Step::Redraw,
        (Some(Step::Wait | Step::Quit) | None, Step::Wait) => Step::Wait,
    }
}
