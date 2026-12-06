//! XIM サーバへ送る伝言を組み立てる（ADR 0026・GitHub Issue #749）。X を呼ばない。

use crate::xim_attributes::XimAttributes;
use crate::xim_message::opcode;
use crate::xim_writer::XimWriter;

/// バイトの並びがリトルエンディアンだと名乗る印。
const LITTLE_ENDIAN: u8 = 0x6c;
/// 同期の印（転送の旗）。
const SYNCHRONOUS: u16 = 0x0001;
/// 確定前の文字列の長さに上限を付けない、という始まりへの答え。
const NO_LIMIT: i32 = -1;

/// 入力メソッドと入力文脈の番号。
fn ids(im: u16, ic: u16) -> XimWriter {
    XimWriter::new().card16(im).card16(ic)
}

/// 属性 1 つ（番号・長さ・値・詰め物）。
fn attribute(writer: XimWriter, id: u16, value: &[u8]) -> XimWriter {
    writer.card16(id).counted(value).pad(value.len())
}

/// 接続の求め。版は 1.0、認証は求めない。
pub(crate) fn connect() -> Vec<u8> {
    XimWriter::new()
        .card8(LITTLE_ENDIAN)
        .card8(0)
        .card16(1)
        .card16(0)
        .card16(0)
        .finish(opcode::CONNECT)
}

/// 入力メソッドを `locale` で開く。
pub(crate) fn open(locale: &[u8]) -> Vec<u8> {
    let length = u8::try_from(locale.len()).unwrap_or(0);
    let name = locale.get(..usize::from(length)).unwrap_or(&[]);
    XimWriter::new()
        .card8(length)
        .bytes(name)
        .finish(opcode::OPEN)
}

/// 使える入力の形を問い合わせる。`attribute_id` は `queryInputStyle` の番号。
pub(crate) fn query_styles(im: u16, attribute_id: u16) -> Vec<u8> {
    XimWriter::new()
        .card16(im)
        .card16(2)
        .card16(attribute_id)
        .finish(opcode::GET_IM_VALUES)
}

/// 符号化を交渉する。`names` は望む順の名前。
pub(crate) fn negotiate_encoding(im: u16, names: &[&[u8]]) -> Vec<u8> {
    let list = names
        .iter()
        .fold(XimWriter::new(), |writer, name| {
            writer
                .card8(u8::try_from(name.len()).unwrap_or(0))
                .bytes(name)
        })
        .into_body();
    XimWriter::new()
        .card16(im)
        .counted(&list)
        .pad(list.len())
        .card16(0)
        .card16(0)
        .finish(opcode::ENCODING_NEGOTIATION)
}

/// 打っている所（`spot`）を入れた、確定前の文字列の属性（入れ子）。番号を知らなければ足さない。
fn with_spot(writer: XimWriter, attributes: &XimAttributes, spot: (i16, i16)) -> XimWriter {
    let (Some(outer), Some(inner)) = (attributes.preedit_attributes(), attributes.spot_location())
    else {
        return writer;
    };
    let point = XimWriter::new().int16(spot.0).int16(spot.1).into_body();
    let nested = attribute(XimWriter::new(), inner, &point).into_body();
    attribute(writer, outer, &nested)
}

/// 入力文脈を作る。入力の形 `style`・入力を受ける窓 `window`（焦点の窓も同じ）・打っている所 `spot`。
pub(crate) fn create_context(
    im: u16,
    attributes: &XimAttributes,
    (style, window): (u32, u32),
    spot: (i16, i16),
) -> Vec<u8> {
    let pairs = [
        (attributes.input_style(), style),
        (attributes.client_window(), window),
        (attributes.focus_window(), window),
    ];
    let list = pairs
        .iter()
        .fold(XimWriter::new(), |writer, (id, value)| match id {
            Some(id) => attribute(writer, *id, &value.to_le_bytes()),
            None => writer,
        });
    let list = with_spot(list, attributes, spot).into_body();
    XimWriter::new()
        .card16(im)
        .counted(&list)
        .finish(opcode::CREATE_IC)
}

/// 打っている所を変える。番号を知らなければ `None`（送らない）。
pub(crate) fn move_spot(
    (im, ic): (u16, u16),
    attributes: &XimAttributes,
    spot: (i16, i16),
) -> Option<Vec<u8>> {
    let list = with_spot(XimWriter::new(), attributes, spot).into_body();
    (!list.is_empty()).then(|| {
        ids(im, ic)
            .card16(u16::try_from(list.len()).unwrap_or(0))
            .card16(0)
            .bytes(&list)
            .finish(opcode::SET_IC_VALUES)
    })
}

/// 入力文脈に焦点が来た（`focused`）・去った。
pub(crate) fn focus(im: u16, ic: u16, focused: bool) -> Vec<u8> {
    ids(im, ic).finish(if focused {
        opcode::SET_IC_FOCUS
    } else {
        opcode::UNSET_IC_FOCUS
    })
}

/// キーのイベント（32 バイトの X のイベント）を転送する。通し番号の上の 16 ビットは 0 で送る（下の 16 ビットはイベントの中にある）。
pub(crate) fn forward(im: u16, ic: u16, synchronous: bool, event: &[u8; 32]) -> Vec<u8> {
    ids(im, ic)
        .card16(if synchronous { SYNCHRONOUS } else { 0 })
        .card16(0)
        .bytes(event)
        .finish(opcode::FORWARD_EVENT)
}

/// 同期の答え。
pub(crate) fn sync_reply(im: u16, ic: u16) -> Vec<u8> {
    ids(im, ic).finish(opcode::SYNC_REPLY)
}

/// 確定前の文字列の始まりへの答え（長さの上限は無い）。
pub(crate) fn preedit_start_reply(im: u16, ic: u16) -> Vec<u8> {
    ids(im, ic)
        .int32(NO_LIMIT)
        .finish(opcode::PREEDIT_START_REPLY)
}

/// 確定前の文字列のカーソルの動きへの答え（今の位置 `position`）。
pub(crate) fn preedit_caret_reply(im: u16, ic: u16, position: u32) -> Vec<u8> {
    ids(im, ic)
        .card32(position)
        .finish(opcode::PREEDIT_CARET_REPLY)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xim_attributes::tests::attribute as named;

    fn attributes() -> XimAttributes {
        let ic = [
            (1_u16, &b"inputStyle"[..]),
            (2, b"clientWindow"),
            (3, b"focusWindow"),
            (4, b"preeditAttributes"),
            (5, b"spotLocation"),
        ]
        .iter()
        .fold(XimWriter::new(), |writer, (id, name)| {
            named(writer, *id, name)
        })
        .into_body();
        XimAttributes::parse(&[], &ic)
    }

    #[test]
    fn connect_and_open_have_the_documented_bytes() {
        assert_eq!(connect(), [1, 0, 2, 0, 0x6c, 0, 1, 0, 0, 0, 0, 0]);
        assert_eq!(open(b"C"), [30, 0, 1, 0, 1, b'C', 0, 0]);
        assert_eq!(open(b"ja_JP").len(), 12);
        assert_eq!(query_styles(7, 0), [44, 0, 2, 0, 7, 0, 2, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn the_encoding_list_is_length_prefixed_names() {
        let message = negotiate_encoding(7, &[b"UTF8_STRING", b"COMPOUND_TEXT"]);
        let mut expected = vec![38, 0, 9, 0, 7, 0, 26, 0, 11];
        expected.extend_from_slice(b"UTF8_STRING");
        expected.push(13);
        expected.extend_from_slice(b"COMPOUND_TEXT");
        expected.extend_from_slice(&[0, 0, 0, 0, 0, 0]);
        assert_eq!(message, expected);
    }

    #[test]
    fn a_context_carries_style_windows_and_the_nested_spot() {
        let message = create_context(7, &attributes(), (0x0402, 0x0060_0001), (10, -3));
        let mut expected = vec![50, 0, 10, 0, 7, 0, 36, 0];
        expected.extend_from_slice(&[1, 0, 4, 0, 2, 4, 0, 0]);
        expected.extend_from_slice(&[2, 0, 4, 0, 1, 0, 0x60, 0]);
        expected.extend_from_slice(&[3, 0, 4, 0, 1, 0, 0x60, 0]);
        expected.extend_from_slice(&[4, 0, 8, 0, 5, 0, 4, 0, 10, 0, 0xfd, 0xff]);
        assert_eq!(message, expected);
        // 属性の番号を知らないサーバには、その属性を送らない。
        let bare = create_context(7, &XimAttributes::parse(&[], &[]), (1, 2), (0, 0));
        assert_eq!(bare, [50, 0, 1, 0, 7, 0, 0, 0]);
    }

    #[test]
    fn spot_focus_forward_and_replies() {
        let spot = move_spot((7, 9), &attributes(), (1, 2)).unwrap();
        assert_eq!(
            spot,
            [
                54, 0, 5, 0, 7, 0, 9, 0, 12, 0, 0, 0, 4, 0, 8, 0, 5, 0, 4, 0, 1, 0, 2, 0
            ]
        );
        assert_eq!(
            move_spot((7, 9), &XimAttributes::parse(&[], &[]), (1, 2)),
            None
        );
        assert_eq!(focus(7, 9, true), [58, 0, 1, 0, 7, 0, 9, 0]);
        assert_eq!(focus(7, 9, false), [59, 0, 1, 0, 7, 0, 9, 0]);
        let forwarded = forward(7, 9, true, &[5; 32]);
        assert_eq!(forwarded.len(), 44);
        assert_eq!(
            forwarded.get(..12),
            Some(&[60, 0, 10, 0, 7, 0, 9, 0, 1, 0, 0, 0][..])
        );
        assert_eq!(sync_reply(7, 9), [62, 0, 1, 0, 7, 0, 9, 0]);
        assert_eq!(
            preedit_start_reply(7, 9),
            [74, 0, 2, 0, 7, 0, 9, 0, 0xff, 0xff, 0xff, 0xff]
        );
        assert_eq!(
            preedit_caret_reply(7, 9, 3),
            [77, 0, 2, 0, 7, 0, 9, 0, 3, 0, 0, 0]
        );
    }
}
