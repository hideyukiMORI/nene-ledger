//! XIM のクライアントの状態（ADR 0026・GitHub Issue #749）。X を呼ばない。
//!
//! サーバから届いた伝言を 1 つずつ受け、送る伝言を溜め、画面に求めることを返す。運ぶのは `InputMethod`。

use crate::xim_attributes::XimAttributes;
use crate::xim_caret::XimCaret;
use crate::xim_draw::XimDraw;
use crate::xim_effect::XimEffect;
use crate::xim_encoding;
use crate::xim_message::{self, XimMessage};
use crate::xim_preedit::XimPreedit;
use crate::xim_request;
use crate::xim_stage::XimStage;

/// キーを押したイベントの種類（X のイベントマスクの `KeyPress`）。
pub(crate) const KEY_PRESS: u32 = 0x0001;
/// キーを離したイベントの種類（X のイベントマスクの `KeyRelease`）。
pub(crate) const KEY_RELEASE: u32 = 0x0002;
/// 望む入力の形の順。確定前の文字列をこちらで描く形（`XIMPreeditCallbacks`）を先に、次にサーバが打っている所に
/// 出す形（`XIMPreeditPosition`）、最後に何も出さない形（`XIMPreeditNothing`）。状態の欄はどれもこちらでは描かない。
const STYLES: [u32; 6] = [0x0402, 0x0802, 0x0404, 0x0804, 0x0408, 0x0808];
/// サーバが形を告げなかったときの形（`XIMPreeditNothing | XIMStatusNothing`）。
const PLAIN_STYLE: u32 = 0x0408;

/// XIM のクライアント。段・番号・交渉した符号化・今の確定前の文字列を持つ。
#[derive(Debug)]
pub(crate) struct XimClient {
    stage: XimStage,
    window: u32,
    locale: Vec<u8>,
    im: u16,
    ic: u16,
    attributes: XimAttributes,
    forward: u32,
    synchronous: u32,
    focused: bool,
    spot: (i16, i16),
    preedit: XimPreedit,
    outgoing: Vec<Vec<u8>>,
}

/// サーバが並べた形 `offered` から、望む順で最初に合うもの。合わなければサーバの最初の形。
fn chosen_style(offered: &[u32]) -> u32 {
    STYLES
        .iter()
        .find(|style| offered.contains(style))
        .or_else(|| offered.first())
        .copied()
        .unwrap_or(PLAIN_STYLE)
}

/// 確定。読めた文字列だけを欄に挿す。
fn committed(text: Option<&[u8]>) -> Vec<XimEffect> {
    text.and_then(xim_encoding::decode)
        .filter(|text| !text.is_empty())
        .map(XimEffect::Commit)
        .into_iter()
        .collect()
}

impl XimClient {
    /// 入力を受ける窓 `window` と、開くときに名乗るロケール `locale` で始める。接続の求めを溜めてある。
    pub(crate) fn new(window: u32, locale: &[u8]) -> Self {
        Self {
            stage: XimStage::Connecting,
            window,
            locale: locale.to_vec(),
            im: 0,
            ic: 0,
            attributes: XimAttributes::parse(&[], &[]),
            forward: KEY_PRESS,
            synchronous: 0,
            focused: false,
            spot: (0, 0),
            preedit: XimPreedit::new(),
            outgoing: vec![xim_request::connect()],
        }
    }

    /// 溜めた伝言を取り出す（送る順）。
    pub(crate) fn take_outgoing(&mut self) -> Vec<Vec<u8>> {
        core::mem::take(&mut self.outgoing)
    }

    /// 続けられなくなったか。
    pub(crate) fn is_lost(&self) -> bool {
        self.stage == XimStage::Lost
    }

    /// 入力文脈ができていて、キーを転送できるか。
    pub(crate) fn is_ready(&self) -> bool {
        self.stage == XimStage::Ready
    }

    /// 種類 `kind`（`KEY_PRESS` か `KEY_RELEASE`）のキーのイベントを転送する。転送したら `true`（こちらでは扱わない）。
    pub(crate) fn forward_key(&mut self, kind: u32, event: &[u8; 32]) -> bool {
        let forwards = self.is_ready() && self.forward & kind != 0;
        if forwards {
            let synchronous = self.synchronous & kind != 0;
            self.outgoing
                .push(xim_request::forward(self.im, self.ic, synchronous, event));
        }
        forwards
    }

    /// 窓に焦点が来た（`focused`）・去った。
    pub(crate) fn set_focus(&mut self, focused: bool) {
        if self.focused != focused && self.is_ready() {
            self.outgoing
                .push(xim_request::focus(self.im, self.ic, focused));
        }
        if !focused {
            // 画面は確定前の文字列を消す。こちらの写しも消して、次の差分を古い字に重ねない。
            self.preedit.clear();
        }
        self.focused = focused;
    }

    /// 打っている所（窓の中の点）が `spot` になった。変わったときだけ知らせる。
    pub(crate) fn place(&mut self, spot: (i16, i16)) {
        if self.spot == spot {
            return;
        }
        self.spot = spot;
        if self.is_ready() {
            self.outgoing.extend(xim_request::move_spot(
                (self.im, self.ic),
                &self.attributes,
                spot,
            ));
        }
    }

    /// サーバから届いた伝言 1 つを受ける。画面に求めることを返す。
    pub(crate) fn receive(&mut self, message: &[u8]) -> Vec<XimEffect> {
        let Some(message) = xim_message::parse(message) else {
            self.fail_setup();
            return Vec::new();
        };
        if self.setup(&message) {
            return Vec::new();
        }
        self.running(message)
    }

    /// 入力文脈ができる前の読めない答え・失敗の知らせは、続けられない。できた後は捨てて続ける。
    fn fail_setup(&mut self) {
        if !self.is_ready() {
            self.stage = XimStage::Lost;
        }
    }

    /// 段を進める伝言なら進めて `true`。段に合わない伝言は進めない。
    fn setup(&mut self, message: &XimMessage) -> bool {
        match (self.stage, message) {
            (XimStage::Connecting, XimMessage::Connected) => {
                self.outgoing.push(xim_request::open(&self.locale));
                self.stage = XimStage::Opening;
            }
            (XimStage::Opening, XimMessage::Opened(im, attributes)) => {
                self.opened(*im, *attributes);
            }
            (XimStage::AskingStyles, XimMessage::Styles(offered)) => {
                self.negotiate(chosen_style(offered));
            }
            (XimStage::Negotiating, XimMessage::Encoding(index)) => {
                // UTF-8 を話さないサーバとは続けない（読めない確定で打鍵を失わないため）。
                self.stage = if xim_encoding::is_utf8(*index) {
                    XimStage::Creating
                } else {
                    XimStage::Lost
                };
            }
            (XimStage::Creating, XimMessage::Created(ic)) => self.created(*ic),
            (_, XimMessage::Failed) => self.fail_setup(),
            _ => return false,
        }
        true
    }

    /// 入力メソッドが開いた。形を問い合わせる。問い合わせの番号が無ければ、何も出さない形で進む。
    fn opened(&mut self, im: u16, attributes: XimAttributes) {
        self.im = im;
        self.attributes = attributes;
        if let Some(id) = attributes.query_input_style() {
            self.outgoing.push(xim_request::query_styles(im, id));
            self.stage = XimStage::AskingStyles;
        } else {
            self.negotiate(PLAIN_STYLE);
        }
    }

    /// 形が決まった。符号化を交渉し、その答えを待たずに入力文脈を作る求めも溜める（答えは順に届く）。
    fn negotiate(&mut self, style: u32) {
        self.outgoing.push(xim_request::negotiate_encoding(
            self.im,
            &xim_encoding::NAMES,
        ));
        self.outgoing.push(xim_request::create_context(
            self.im,
            &self.attributes,
            (style, self.window),
            self.spot,
        ));
        self.stage = XimStage::Negotiating;
    }

    /// 入力文脈ができた。窓に焦点があれば知らせる。
    fn created(&mut self, ic: u16) {
        self.ic = ic;
        self.stage = XimStage::Ready;
        if self.focused {
            self.outgoing
                .push(xim_request::focus(self.im, self.ic, true));
        }
    }

    /// 同期の答えを溜める（`wanted` のときだけ）。
    fn answer_sync(&mut self, wanted: bool) {
        if wanted {
            self.outgoing
                .push(xim_request::sync_reply(self.im, self.ic));
        }
    }

    /// 段を進めない伝言（キー・確定・確定前の文字列）。
    fn running(&mut self, message: XimMessage) -> Vec<XimEffect> {
        match message {
            XimMessage::EventMask {
                forward,
                synchronous,
            } => {
                self.forward = forward;
                self.synchronous = synchronous;
                Vec::new()
            }
            XimMessage::Forwarded { synchronous, event } => {
                self.answer_sync(synchronous);
                vec![XimEffect::Key(event)]
            }
            XimMessage::Sync => {
                self.answer_sync(true);
                Vec::new()
            }
            XimMessage::Commit { synchronous, text } => {
                self.answer_sync(synchronous);
                committed(text.as_deref())
            }
            XimMessage::PreeditStart => {
                self.outgoing
                    .push(xim_request::preedit_start_reply(self.im, self.ic));
                Vec::new()
            }
            XimMessage::PreeditDraw(draw) => self.drawn(&draw),
            XimMessage::PreeditCaret(motion) => self.caret_moved(motion),
            XimMessage::PreeditDone => {
                self.preedit.clear();
                vec![XimEffect::Compose(None)]
            }
            XimMessage::Connected
            | XimMessage::Opened(..)
            | XimMessage::Styles(_)
            | XimMessage::Encoding(_)
            | XimMessage::Created(_)
            | XimMessage::Failed
            | XimMessage::Other => Vec::new(),
        }
    }

    /// カーソルの動き。動かした後の位置を答え、変わったら画面にも知らせる。
    fn caret_moved(&mut self, motion: XimCaret) -> Vec<XimEffect> {
        let before = self.preedit.caret();
        self.preedit.move_caret(motion);
        let position = u32::try_from(self.preedit.caret()).unwrap_or(0);
        self.outgoing
            .push(xim_request::preedit_caret_reply(self.im, self.ic, position));
        if self.preedit.caret() == before {
            Vec::new()
        } else {
            vec![XimEffect::Compose(self.preedit.shown())]
        }
    }

    /// 確定前の文字列の書き換え。読めない文字列の書き換えは捨てる（前のまま）。
    fn drawn(&mut self, draw: &XimDraw) -> Vec<XimEffect> {
        let Some(text) = xim_encoding::decode(draw.text().unwrap_or(&[])) else {
            return Vec::new();
        };
        self.preedit
            .draw((draw.first(), draw.length()), &text, draw.caret());
        vec![XimEffect::Compose(self.preedit.shown())]
    }
}

#[cfg(test)]
mod tests {
    use nene_ledger_core::preedit::Preedit;

    use super::*;
    use crate::xim_attributes::tests::attribute;
    use crate::xim_message::opcode;
    use crate::xim_writer::XimWriter;

    fn ids() -> XimWriter {
        XimWriter::new().card16(7).card16(9)
    }

    fn open_reply(with_query: bool) -> Vec<u8> {
        let im = if with_query {
            attribute(XimWriter::new(), 0, b"queryInputStyle").into_body()
        } else {
            Vec::new()
        };
        let ic = attribute(XimWriter::new(), 1, b"inputStyle").into_body();
        XimWriter::new()
            .card16(7)
            .counted(&im)
            .card16(u16::try_from(ic.len()).unwrap())
            .card16(0)
            .bytes(&ic)
            .finish(opcode::OPEN_REPLY)
    }

    fn styles(list: &[u32]) -> Vec<u8> {
        let head = XimWriter::new()
            .card16(7)
            .card16(0)
            .card16(0)
            .card16(0)
            .card16(u16::try_from(list.len()).unwrap())
            .card16(0);
        list.iter()
            .fold(head, |writer, style| writer.card32(*style))
            .finish(opcode::GET_IM_VALUES_REPLY)
    }

    fn encoding(index: i16) -> Vec<u8> {
        XimWriter::new()
            .card16(7)
            .card16(0)
            .int16(index)
            .card16(0)
            .finish(opcode::ENCODING_NEGOTIATION_REPLY)
    }

    fn kinds(messages: &[Vec<u8>]) -> Vec<u8> {
        messages
            .iter()
            .filter_map(|message| message.first().copied())
            .collect()
    }

    /// 入力文脈ができるまで進めたクライアント（UTF-8 を交渉した）。
    fn draw(first: i32, length: i32, text: &str, caret: i32) -> Vec<u8> {
        ids()
            .int32(caret)
            .int32(first)
            .int32(length)
            .card32(0)
            .counted(text.as_bytes())
            .finish(opcode::PREEDIT_DRAW)
    }

    fn ready() -> XimClient {
        let mut client = XimClient::new(0x60_0001, b"ja_JP.UTF-8");
        client.set_focus(true);
        assert_eq!(kinds(&client.take_outgoing()), [opcode::CONNECT]);
        client.receive(
            &XimWriter::new()
                .card16(1)
                .card16(0)
                .finish(opcode::CONNECT_REPLY),
        );
        assert_eq!(kinds(&client.take_outgoing()), [opcode::OPEN]);
        client.receive(&open_reply(true));
        assert_eq!(kinds(&client.take_outgoing()), [opcode::GET_IM_VALUES]);
        client.receive(&styles(&[0x0408, 0x0402]));
        let sent = client.take_outgoing();
        assert_eq!(
            kinds(&sent),
            [opcode::ENCODING_NEGOTIATION, opcode::CREATE_IC]
        );
        // 確定前の文字列をこちらで描く形を選んでいる（属性 1 の値）。
        assert_eq!(
            sent.get(1).and_then(|create| create.get(12..16)),
            Some(&[2, 4, 0, 0][..])
        );
        client.receive(&encoding(0));
        assert!(!client.is_ready());
        client.receive(&ids().finish(opcode::CREATE_IC_REPLY));
        assert!(client.is_ready());
        // 焦点があったので、できたら知らせる。
        assert_eq!(kinds(&client.take_outgoing()), [opcode::SET_IC_FOCUS]);
        client
    }

    #[test]
    fn keys_are_forwarded_only_when_ready_and_only_the_kinds_the_server_wants() {
        let mut waiting = XimClient::new(1, b"C");
        assert!(!waiting.forward_key(KEY_PRESS, &[0; 32]));
        let mut client = ready();
        assert!(client.forward_key(KEY_PRESS, &[2; 32]));
        assert!(!client.forward_key(KEY_RELEASE, &[3; 32]));
        let sent = client.take_outgoing();
        assert_eq!(sent.len(), 1);
        // 同期の印は立てない（サーバが求めていない）。
        assert_eq!(
            sent.first().and_then(|key| key.get(8..10)),
            Some(&[0, 0][..])
        );
        client.receive(&ids().card32(3).card32(2).finish(opcode::SET_EVENT_MASK));
        assert!(client.forward_key(KEY_RELEASE, &[3; 32]));
        let synchronous = client.take_outgoing();
        assert_eq!(
            synchronous.first().and_then(|key| key.get(8..10)),
            Some(&[1, 0][..])
        );
    }

    #[test]
    fn a_caret_request_moves_the_caret_and_is_answered() {
        let mut client = ready();
        client.receive(&draw(0_i32, 0_i32, "日本語", 3_i32));
        // 1 字目へ動かす求め（`XIMAbsolutePosition`）。動いた後の位置を答え、画面にも出す。
        let caret = |position: i32, direction: u32| {
            ids()
                .int32(position)
                .card32(direction)
                .card32(1)
                .finish(opcode::PREEDIT_CARET)
        };
        assert_eq!(
            client.receive(&caret(1_i32, 10_u32)),
            [XimEffect::Compose(Some(Preedit::new("日本語", 1)))]
        );
        let reply = client.take_outgoing();
        assert_eq!(
            reply.first().and_then(|reply| reply.get(8..12)),
            Some(&[1, 0, 0, 0][..])
        );
        // 動かさない求め（`XIMDontChange`）は、位置を答えるだけ。
        assert!(client.receive(&caret(0_i32, 11_u32)).is_empty());
        assert_eq!(client.take_outgoing().len(), 1);
    }

    #[test]
    fn a_composition_is_drawn_committed_and_done() {
        let mut client = ready();
        assert!(
            client
                .receive(&ids().finish(opcode::PREEDIT_START))
                .is_empty()
        );
        assert_eq!(
            kinds(&client.take_outgoing()),
            [opcode::PREEDIT_START_REPLY]
        );
        assert_eq!(
            client.receive(&draw(0_i32, 0_i32, "にほんご", 4_i32)),
            [XimEffect::Compose(Some(Preedit::new("にほんご", 4)))]
        );
        assert_eq!(
            client.receive(&draw(0_i32, 4_i32, "日本語", 3_i32)),
            [XimEffect::Compose(Some(Preedit::new("日本語", 3)))]
        );
        let commit = ids()
            .card16(3)
            .counted("日本語".as_bytes())
            .finish(opcode::COMMIT);
        assert_eq!(
            client.receive(&commit),
            [XimEffect::Commit(String::from("日本語"))]
        );
        assert_eq!(kinds(&client.take_outgoing()), [opcode::SYNC_REPLY]);
        assert_eq!(
            client.receive(&ids().finish(opcode::PREEDIT_DONE)),
            [XimEffect::Compose(None)]
        );
    }

    #[test]
    fn unused_keys_come_back_and_sync_is_answered() {
        let mut client = ready();
        let key = ids()
            .card16(1)
            .card16(0)
            .bytes(&[4; 32])
            .finish(opcode::FORWARD_EVENT);
        assert_eq!(client.receive(&key), [XimEffect::Key([4; 32])]);
        assert_eq!(kinds(&client.take_outgoing()), [opcode::SYNC_REPLY]);
        assert!(client.receive(&ids().finish(opcode::SYNC)).is_empty());
        assert_eq!(kinds(&client.take_outgoing()), [opcode::SYNC_REPLY]);
        // keysym だけの確定と、使わない種類は何も求めない。
        let keysym = ids()
            .card16(4)
            .card16(0)
            .card32(0xff0d)
            .finish(opcode::COMMIT);
        assert!(client.receive(&keysym).is_empty());
        assert!(client.receive(&[200, 0, 0, 0]).is_empty());
        assert!(client.take_outgoing().is_empty());
    }

    #[test]
    fn focus_and_spot_are_told_only_on_change() {
        let mut client = ready();
        client.set_focus(true);
        client.place((0, 0));
        assert!(client.take_outgoing().is_empty());
        client.set_focus(false);
        assert_eq!(kinds(&client.take_outgoing()), [opcode::UNSET_IC_FOCUS]);
        // このサーバは打っている所の属性を告げていないので、送らない。
        client.place((5, 6));
        assert!(client.take_outgoing().is_empty());
    }

    #[test]
    fn a_server_without_a_style_query_gets_the_plain_style_and_one_without_utf8_is_left() {
        let mut client = XimClient::new(1, b"C");
        client.take_outgoing();
        client.receive(
            &XimWriter::new()
                .card16(1)
                .card16(0)
                .finish(opcode::CONNECT_REPLY),
        );
        client.receive(&open_reply(false));
        let sent = client.take_outgoing();
        assert_eq!(
            kinds(&sent),
            [
                opcode::OPEN,
                opcode::ENCODING_NEGOTIATION,
                opcode::CREATE_IC
            ]
        );
        assert_eq!(
            sent.get(2).and_then(|create| create.get(12..16)),
            Some(&[8, 4, 0, 0][..])
        );
        // UTF-8 を話さない（交渉が決まらない）サーバとは続けない。入力文脈の答えが届いても進まない。
        client.receive(&encoding(-1));
        assert!(client.is_lost());
        client.receive(&ids().finish(opcode::CREATE_IC_REPLY));
        assert!(!client.is_ready());
        assert!(!client.forward_key(KEY_PRESS, &[0; 32]));
    }

    #[test]
    fn a_failure_or_garbage_before_ready_loses_the_server_but_not_after() {
        let mut client = XimClient::new(1, b"C");
        client.receive(&[opcode::ERROR, 0, 0, 0]);
        assert!(client.is_lost());
        let mut garbled = XimClient::new(1, b"C");
        garbled.receive(&[opcode::OPEN_REPLY, 0, 0, 0]);
        assert!(garbled.is_lost());
        let mut running = ready();
        running.receive(&[opcode::ERROR, 0, 0, 0]);
        running.receive(&[opcode::COMMIT, 0, 0, 0]);
        assert!(running.is_ready());
        // 段に合わない答えは進めない。
        running.receive(&ids().finish(opcode::CREATE_IC_REPLY));
        assert!(running.is_ready());
        assert_eq!(chosen_style(&[0x0101]), 0x0101);
        assert_eq!(chosen_style(&[]), PLAIN_STYLE);
    }
}
