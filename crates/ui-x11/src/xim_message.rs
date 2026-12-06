//! XIM サーバから届く伝言を読む（ADR 0026・GitHub Issue #749）。X を呼ばない。

use crate::xim_attributes::XimAttributes;
use crate::xim_caret::XimCaret;
use crate::xim_draw::XimDraw;
use crate::xim_reader::XimReader;

/// 伝言の種類の番号（The Input Method Protocol 1.0）。
pub(crate) mod opcode {
    /// 接続の求め。
    pub(crate) const CONNECT: u8 = 1;
    /// 接続の答え。
    pub(crate) const CONNECT_REPLY: u8 = 2;
    /// 失敗の知らせ。
    pub(crate) const ERROR: u8 = 20;
    /// 入力メソッドを開く。
    pub(crate) const OPEN: u8 = 30;
    /// 開いた答え。
    pub(crate) const OPEN_REPLY: u8 = 31;
    /// 送ってよいイベントの知らせ。
    pub(crate) const SET_EVENT_MASK: u8 = 37;
    /// 符号化の交渉。
    pub(crate) const ENCODING_NEGOTIATION: u8 = 38;
    /// 符号化の交渉の答え。
    pub(crate) const ENCODING_NEGOTIATION_REPLY: u8 = 39;
    /// 入力メソッドの値の問い合わせ。
    pub(crate) const GET_IM_VALUES: u8 = 44;
    /// 入力メソッドの値の答え。
    pub(crate) const GET_IM_VALUES_REPLY: u8 = 45;
    /// 入力文脈を作る。
    pub(crate) const CREATE_IC: u8 = 50;
    /// 入力文脈を作った答え。
    pub(crate) const CREATE_IC_REPLY: u8 = 51;
    /// 入力文脈の値を変える。
    pub(crate) const SET_IC_VALUES: u8 = 54;
    /// 入力文脈に焦点が来た。
    pub(crate) const SET_IC_FOCUS: u8 = 58;
    /// 入力文脈から焦点が去った。
    pub(crate) const UNSET_IC_FOCUS: u8 = 59;
    /// キーのイベントの転送。
    pub(crate) const FORWARD_EVENT: u8 = 60;
    /// 同期の求め。
    pub(crate) const SYNC: u8 = 61;
    /// 同期の答え。
    pub(crate) const SYNC_REPLY: u8 = 62;
    /// 確定。
    pub(crate) const COMMIT: u8 = 63;
    /// 確定前の文字列の始まり。
    pub(crate) const PREEDIT_START: u8 = 73;
    /// 始まりへの答え。
    pub(crate) const PREEDIT_START_REPLY: u8 = 74;
    /// 確定前の文字列の書き換え。
    pub(crate) const PREEDIT_DRAW: u8 = 75;
    /// 確定前の文字列のカーソルの動き。
    pub(crate) const PREEDIT_CARET: u8 = 76;
    /// カーソルの動きへの答え。
    pub(crate) const PREEDIT_CARET_REPLY: u8 = 77;
    /// 確定前の文字列の終わり。
    pub(crate) const PREEDIT_DONE: u8 = 78;
}

/// 同期の印（転送と確定の旗）。立っていれば、処理の後に同期の答えを返す。
const SYNCHRONOUS: u16 = 0x0001;
/// 確定に文字列が付いている印。
const LOOKUP_CHARS: u16 = 0x0002;
/// 確定に keysym が付いている印。
const LOOKUP_KEYSYM: u16 = 0x0004;
/// 書き換えに文字列が無い印。
const NO_STRING: u32 = 0x0001;

/// サーバから届く伝言。使わない種類は `Other`。
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum XimMessage {
    /// 接続できた。
    Connected,
    /// 入力メソッドが開いた。番号と属性の番号。
    Opened(u16, XimAttributes),
    /// 使える入力の形の並び。
    Styles(Vec<u32>),
    /// 符号化の交渉の答え。こちらが並べた名前の何番目か（負なら決まらなかった）。
    Encoding(i16),
    /// 入力文脈ができた。その番号。
    Created(u16),
    /// 転送してよいイベントと、同期で送るイベント。
    EventMask {
        /// 転送するイベントの種類。
        forward: u32,
        /// 同期の印を立てて送るイベントの種類。
        synchronous: u32,
    },
    /// サーバが使わなかったキーのイベント（32 バイトの X のイベント）。
    Forwarded {
        /// 同期の答えが要るか。
        synchronous: bool,
        /// X のイベントの生のバイト列。
        event: [u8; 32],
    },
    /// 同期の求め（答えを返す）。
    Sync,
    /// 確定。文字列が無い確定（keysym だけ）は `None`。
    Commit {
        /// 同期の答えが要るか。
        synchronous: bool,
        /// 確定した文字列（交渉した符号化のバイト列）。
        text: Option<Vec<u8>>,
    },
    /// 確定前の文字列が始まる（答えを返す）。
    PreeditStart,
    /// 確定前の文字列の書き換え。
    PreeditDraw(XimDraw),
    /// 確定前の文字列のカーソルの動き（答えを返す）。
    PreeditCaret(XimCaret),
    /// 確定前の文字列が終わった。
    PreeditDone,
    /// 失敗の知らせ。
    Failed,
    /// 使わない種類。
    Other,
}

/// 入力メソッドを開いた答え。
fn opened(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let im = reader.card16()?;
    let method_list = reader.counted()?;
    let length = usize::from(reader.card16()?);
    let _unused = reader.card16()?;
    let context_list = reader.bytes(length)?;
    Some(XimMessage::Opened(
        im,
        XimAttributes::parse(method_list, context_list),
    ))
}

/// 入力メソッドの値の答えから、入力の形の並び（最初の属性の値）を読む。
fn styles(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _im = reader.card16()?;
    let _all = reader.card16()?;
    let _id = reader.card16()?;
    let _length = reader.card16()?;
    let count = reader.card16()?;
    let _unused = reader.card16()?;
    (0..count)
        .map(|_| reader.card32())
        .collect::<Option<Vec<u32>>>()
        .map(XimMessage::Styles)
}

/// 符号化の交渉の答え。
fn encoding(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _im = reader.card16()?;
    let _category = reader.card16()?;
    let index = reader.bytes(2)?.try_into().ok().map(i16::from_le_bytes)?;
    Some(XimMessage::Encoding(index))
}

/// 入力文脈を作った答え。
fn created(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _im = reader.card16()?;
    reader.card16().map(XimMessage::Created)
}

/// 転送してよいイベントの知らせ。
fn event_mask(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _ids = reader.card32()?;
    Some(XimMessage::EventMask {
        forward: reader.card32()?,
        synchronous: reader.card32()?,
    })
}

/// サーバが使わなかったキーのイベント。
fn forwarded(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _ids = reader.card32()?;
    let flag = reader.card16()?;
    let _serial = reader.card16()?;
    Some(XimMessage::Forwarded {
        synchronous: flag & SYNCHRONOUS != 0,
        event: reader.bytes(32)?.try_into().ok()?,
    })
}

/// 確定。文字列だけ・keysym だけ・両方の 3 つの形がある。
fn commit(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _ids = reader.card32()?;
    let flag = reader.card16()?;
    if flag & LOOKUP_KEYSYM != 0 {
        let _unused = reader.card16()?;
        let _keysym = reader.card32()?;
    }
    let text = if flag & LOOKUP_CHARS == 0 {
        None
    } else {
        Some(reader.counted()?.to_vec())
    };
    Some(XimMessage::Commit {
        synchronous: flag & SYNCHRONOUS != 0,
        text,
    })
}

/// 確定前の文字列の書き換え。
fn preedit_draw(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _ids = reader.card32()?;
    let caret = reader.int32()?;
    let first = reader.int32()?;
    let length = reader.int32()?;
    let status = reader.card32()?;
    let text = reader.counted()?;
    let text = (status & NO_STRING == 0).then(|| text.to_vec());
    Some(XimMessage::PreeditDraw(XimDraw::new(
        caret, first, length, text,
    )))
}

/// 確定前の文字列のカーソルの動き（位置・向き・見え）。
fn preedit_caret(body: &[u8]) -> Option<XimMessage> {
    let mut reader = XimReader::new(body);
    let _ids = reader.card32()?;
    let position = reader.int32()?;
    let direction = reader.card32()?;
    Some(XimMessage::PreeditCaret(XimCaret::of(direction, position)))
}

/// 伝言 1 つ（頭つき）を読む。頭が欠けていれば `None`。中身が欠けた既知の種類も `None`。
pub(crate) fn parse(message: &[u8]) -> Option<XimMessage> {
    let major = message.first().copied()?;
    let body = message.get(4..)?;
    match major {
        opcode::CONNECT_REPLY => Some(XimMessage::Connected),
        opcode::OPEN_REPLY => opened(body),
        opcode::GET_IM_VALUES_REPLY => styles(body),
        opcode::ENCODING_NEGOTIATION_REPLY => encoding(body),
        opcode::CREATE_IC_REPLY => created(body),
        opcode::SET_EVENT_MASK => event_mask(body),
        opcode::FORWARD_EVENT => forwarded(body),
        opcode::SYNC => Some(XimMessage::Sync),
        opcode::COMMIT => commit(body),
        opcode::PREEDIT_START => Some(XimMessage::PreeditStart),
        opcode::PREEDIT_DRAW => preedit_draw(body),
        opcode::PREEDIT_CARET => preedit_caret(body),
        opcode::PREEDIT_DONE => Some(XimMessage::PreeditDone),
        opcode::ERROR => Some(XimMessage::Failed),
        _ => Some(XimMessage::Other),
    }
}

/// 伝言 1 つの長さ（頭の 4 バイト ＋ 4 バイト単位の本体）。頭が欠けていれば `None`。
pub(crate) fn length_of(message: &[u8]) -> Option<usize> {
    let units = u16::from_le_bytes(message.get(2..4)?.try_into().ok()?);
    usize::from(units).checked_mul(4)?.checked_add(4)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xim_attributes::tests::attribute;
    use crate::xim_writer::XimWriter;

    #[test]
    fn an_open_reply_gives_the_method_id_and_the_attribute_ids() {
        let im = attribute(XimWriter::new(), 0, b"queryInputStyle").into_body();
        let ic = attribute(XimWriter::new(), 4, b"inputStyle").into_body();
        let message = XimWriter::new()
            .card16(7)
            .counted(&im)
            .card16(u16::try_from(ic.len()).unwrap())
            .card16(0)
            .bytes(&ic)
            .finish(opcode::OPEN_REPLY);
        let Some(XimMessage::Opened(id, attributes)) = parse(&message) else {
            panic!("開いた答えとして読めなかった");
        };
        assert_eq!(id, 7);
        assert_eq!(attributes.query_input_style(), Some(0));
        assert_eq!(attributes.input_style(), Some(4));
        assert_eq!(length_of(&message), Some(message.len()));
    }

    #[test]
    fn styles_encoding_created_and_event_mask_are_read() {
        let styles = XimWriter::new()
            .card16(1)
            .card16(16)
            .card16(0)
            .card16(12)
            .card16(2)
            .card16(0)
            .card32(0x0402)
            .card32(0x0408)
            .finish(opcode::GET_IM_VALUES_REPLY);
        assert_eq!(
            parse(&styles),
            Some(XimMessage::Styles(vec![0x0402, 0x0408]))
        );
        let encoding = XimWriter::new()
            .card16(1)
            .card16(0)
            .int16(-1)
            .card16(0)
            .finish(opcode::ENCODING_NEGOTIATION_REPLY);
        assert_eq!(parse(&encoding), Some(XimMessage::Encoding(-1)));
        let created = XimWriter::new()
            .card16(1)
            .card16(5)
            .finish(opcode::CREATE_IC_REPLY);
        assert_eq!(parse(&created), Some(XimMessage::Created(5)));
        let mask = XimWriter::new()
            .card16(1)
            .card16(5)
            .card32(3)
            .card32(1)
            .finish(opcode::SET_EVENT_MASK);
        assert_eq!(
            parse(&mask),
            Some(XimMessage::EventMask {
                forward: 3,
                synchronous: 1
            })
        );
    }

    #[test]
    fn the_three_shapes_of_a_commit_are_read() {
        let head = || XimWriter::new().card16(1).card16(5);
        let chars = head()
            .card16(0x0003)
            .counted("あ".as_bytes())
            .finish(opcode::COMMIT);
        assert_eq!(
            parse(&chars),
            Some(XimMessage::Commit {
                synchronous: true,
                text: Some("あ".as_bytes().to_vec())
            })
        );
        let keysym = head()
            .card16(0x0004)
            .card16(0)
            .card32(0xff0d)
            .finish(opcode::COMMIT);
        assert_eq!(
            parse(&keysym),
            Some(XimMessage::Commit {
                synchronous: false,
                text: None
            })
        );
        let both = head()
            .card16(0x0006)
            .card16(0)
            .card32(0x61)
            .counted(b"a")
            .finish(opcode::COMMIT);
        assert_eq!(
            parse(&both),
            Some(XimMessage::Commit {
                synchronous: false,
                text: Some(b"a".to_vec())
            })
        );
    }

    #[test]
    fn a_draw_with_and_without_a_string_and_a_forwarded_key() {
        let head = || XimWriter::new().card16(1).card16(5);
        let draw = head()
            .int32(2)
            .int32(0)
            .int32(1)
            .card32(0)
            .counted(b"ab")
            .pad(4)
            .card16(0)
            .card16(0)
            .finish(opcode::PREEDIT_DRAW);
        assert_eq!(
            parse(&draw),
            Some(XimMessage::PreeditDraw(XimDraw::new(
                2,
                0,
                1,
                Some(b"ab".to_vec())
            )))
        );
        let erase = head()
            .int32(0)
            .int32(0)
            .int32(2)
            .card32(1)
            .card16(0)
            .finish(opcode::PREEDIT_DRAW);
        assert_eq!(
            parse(&erase),
            Some(XimMessage::PreeditDraw(XimDraw::new(0, 0, 2, None)))
        );
        let key = head()
            .card16(1)
            .card16(0)
            .bytes(&[9; 32])
            .finish(opcode::FORWARD_EVENT);
        assert_eq!(
            parse(&key),
            Some(XimMessage::Forwarded {
                synchronous: true,
                event: [9; 32]
            })
        );
    }

    #[test]
    fn unknown_kinds_are_other_and_truncated_known_kinds_are_none() {
        assert_eq!(parse(&[200, 0, 0, 0]), Some(XimMessage::Other));
        assert_eq!(parse(&[opcode::COMMIT, 0, 0, 0]), None);
        assert_eq!(parse(&[opcode::SYNC, 0]), None);
        assert_eq!(parse(&[opcode::ERROR, 0, 0, 0]), Some(XimMessage::Failed));
        assert_eq!(length_of(&[1, 0]), None);
    }
}
