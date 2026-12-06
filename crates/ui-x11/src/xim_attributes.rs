//! XIM サーバが開いたときに告げる属性の番号（ADR 0026・GitHub Issue #749）。

use crate::xim_reader::XimReader;

/// 使う属性の番号。サーバが告げなかったものは `None`（その属性は送らない）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct XimAttributes {
    query_input_style: Option<u16>,
    input_style: Option<u16>,
    client_window: Option<u16>,
    focus_window: Option<u16>,
    preedit_attributes: Option<u16>,
    spot_location: Option<u16>,
}

/// 属性の並び（番号・型・名前）から `name` の番号を引く。
fn id_of(list: &[u8], name: &[u8]) -> Option<u16> {
    let mut reader = XimReader::new(list);
    while !reader.is_empty() {
        let id = reader.card16()?;
        let _kind = reader.card16()?;
        let length = usize::from(reader.card16()?);
        if reader.padded(length, length.saturating_add(2))? == name {
            return Some(id);
        }
    }
    None
}

impl XimAttributes {
    /// 入力メソッドの属性の並び `im` と、入力文脈の属性の並び `ic` から番号を引く。
    pub(crate) fn parse(im: &[u8], ic: &[u8]) -> Self {
        Self {
            query_input_style: id_of(im, b"queryInputStyle"),
            input_style: id_of(ic, b"inputStyle"),
            client_window: id_of(ic, b"clientWindow"),
            focus_window: id_of(ic, b"focusWindow"),
            preedit_attributes: id_of(ic, b"preeditAttributes"),
            spot_location: id_of(ic, b"spotLocation"),
        }
    }

    /// 使える入力の形の問い合わせ。
    pub(crate) const fn query_input_style(&self) -> Option<u16> {
        self.query_input_style
    }

    /// 入力の形。
    pub(crate) const fn input_style(&self) -> Option<u16> {
        self.input_style
    }

    /// 入力を受ける窓。
    pub(crate) const fn client_window(&self) -> Option<u16> {
        self.client_window
    }

    /// 入力の焦点の窓。
    pub(crate) const fn focus_window(&self) -> Option<u16> {
        self.focus_window
    }

    /// 確定前の文字列の属性（入れ子）。
    pub(crate) const fn preedit_attributes(&self) -> Option<u16> {
        self.preedit_attributes
    }

    /// 打っている所（確定前の文字列の属性の中）。
    pub(crate) const fn spot_location(&self) -> Option<u16> {
        self.spot_location
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::xim_writer::XimWriter;

    /// 属性 1 つ（番号・型・名前）。テストの組み立て用。
    pub(crate) fn attribute(writer: XimWriter, id: u16, name: &[u8]) -> XimWriter {
        writer
            .card16(id)
            .card16(3)
            .counted(name)
            .pad(2 + name.len())
    }

    #[test]
    fn ids_are_found_by_name_and_missing_names_are_none() {
        let im = attribute(XimWriter::new(), 0, b"queryInputStyle").into_body();
        let ic = attribute(
            attribute(
                attribute(XimWriter::new(), 1, b"inputStyle"),
                2,
                b"clientWindow",
            ),
            9,
            b"spotLocation",
        )
        .into_body();
        let attributes = XimAttributes::parse(&im, &ic);
        assert_eq!(attributes.query_input_style(), Some(0));
        assert_eq!(attributes.input_style(), Some(1));
        assert_eq!(attributes.client_window(), Some(2));
        assert_eq!(attributes.spot_location(), Some(9));
        assert_eq!(attributes.focus_window(), None);
        assert_eq!(attributes.preedit_attributes(), None);
        // 途中で切れた並びは、そこまでに見つからなければ無い。
        assert_eq!(
            XimAttributes::parse(&[1, 0, 3], &[]).query_input_style(),
            None
        );
    }
}
