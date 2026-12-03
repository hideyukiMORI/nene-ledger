//! クリップボードへTSVとHTMLを置き、文字列を読む（CLIP-01）。

use nene_ledger_application::clipboard_text::ClipboardText;
use windows::Win32::Foundation::{GlobalFree, HANDLE, HGLOBAL, HWND};
use windows::Win32::System::DataExchange::{
    CloseClipboard, EmptyClipboard, GetClipboardData, IsClipboardFormatAvailable, OpenClipboard,
    RegisterClipboardFormatW, SetClipboardData,
};
use windows::Win32::System::Memory::{
    GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock,
};
use windows::Win32::System::Ole::CF_UNICODETEXT;
use windows::core::w;

use crate::win32_failure::Win32Failure;

/// 窓を持ち主として文字列と、表ならHTMLを置く。引渡しに成功したメモリだけOSへ移す。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 のクリップボードと GlobalAlloc を呼ぶ（ADR 0002 の 4）"
)]
pub(crate) fn put(window: HWND, text: &ClipboardText) -> Result<(), Win32Failure> {
    let wide = unicode_text(text.as_str())?;
    let mut formats = vec![(u32::from(CF_UNICODETEXT.0), wide)];
    if let Some(html) = text.html() {
        // SAFETY: 静的なNUL終端の形式名を登録するだけ。
        let format = unsafe { RegisterClipboardFormatW(w!("HTML Format")) };
        if format == 0 {
            return Err(Win32Failure::OutOfRange);
        }
        let mut payload = crate::clipboard_html::encode(html).into_bytes();
        payload.push(0);
        // 豊かな形式を先に渡し、受け手が列挙順で選んでも文字列書式を使えるようにする。
        formats.insert(0, (format, payload));
    }
    // SAFETY: 自分の窓で開き、結果にかかわらず下で閉じる。
    unsafe { OpenClipboard(Some(window)) }?;
    let placed = (|| -> Result<(), Win32Failure> {
        // SAFETY: 開いたクリップボードを空にする。
        unsafe { EmptyClipboard() }?;
        for (format, payload) in formats {
            // SAFETY: 渡すバイト数の動かせるメモリを確保する。
            let memory: HGLOBAL = unsafe { GlobalAlloc(GMEM_MOVEABLE, payload.len()) }?;
            // SAFETY: 自分が確保した領域を固定する。
            let target = unsafe { GlobalLock(memory) }.cast::<u8>();
            if target.is_null() {
                // SAFETY: まだOSへ渡していない自分のメモリを解放する。
                let _freed = unsafe { GlobalFree(Some(memory)) };
                return Err(Win32Failure::OutOfRange);
            }
            // SAFETY: 確保済みのpayload.len()バイトだけ写し、固定を外す。
            unsafe {
                core::ptr::copy_nonoverlapping(payload.as_ptr(), target, payload.len());
                let _still_locked = GlobalUnlock(memory);
            }
            // SAFETY: 成功時だけ所有権がOSへ移る。失敗時は下で解放する。
            if let Err(error) = unsafe { SetClipboardData(format, Some(HANDLE(memory.0))) } {
                // SAFETY: 引渡しに失敗し、所有権はまだこの呼出しにある。
                let _freed = unsafe { GlobalFree(Some(memory)) };
                return Err(error.into());
            }
        }
        Ok(())
    })();
    // SAFETY: 上で開いたクリップボードを閉じる。
    let _closed = unsafe { CloseClipboard() };
    placed
}

/// NUL終端形式へ変換する。埋込NULは全体を表せないため、OSを触る前に拒否する。
fn unicode_text(text: &str) -> Result<Vec<u8>, Win32Failure> {
    if text.contains('\0') {
        return Err(Win32Failure::OutOfRange);
    }
    Ok(text
        .encode_utf16()
        .chain(core::iter::once(0))
        .flat_map(u16::to_ne_bytes)
        .collect())
}

/// クリップボードの文字列（`CF_UNICODETEXT`）を、窓 `window` で開いて読む（貼り付け・CLIP-01）。文字列が無い・開けない・
/// 読めなければ `None`。終端の NUL まで（無ければメモリの大きさまで）。対にならないサロゲートは置き換える。
#[expect(
    unsafe_code,
    reason = "RS-010: Win32 のクリップボードと GlobalLock を呼ぶ（ADR 0002 の 4・CLIP-01）"
)]
pub(crate) fn take(window: HWND) -> Option<String> {
    let format = u32::from(CF_UNICODETEXT.0);
    // SAFETY: 形の有無を尋ねるだけ。
    unsafe { IsClipboardFormatAvailable(format) }.ok()?;
    // SAFETY: 自分の窓でクリップボードを開く。下で必ず閉じる。
    unsafe { OpenClipboard(Some(window)) }.ok()?;
    let text = (|| -> Option<String> {
        // SAFETY: 開いたクリップボードの持ち物のハンドル。持ち主は OS で、解放しない。
        let handle = unsafe { GetClipboardData(format) }.ok()?;
        let memory = HGLOBAL(handle.0);
        // SAFETY: ハンドルのメモリの大きさを尋ねる。
        let bytes = unsafe { GlobalSize(memory) };
        let units = bytes / 2;
        // SAFETY: 固定して、大きさの内側（UTF-16 の単位 units 個）だけを読み、読んだら固定を外す。
        unsafe {
            let source = GlobalLock(memory).cast::<u16>().cast_const();
            if source.is_null() {
                return None;
            }
            let wide = core::slice::from_raw_parts(source, units);
            let end = wide.iter().position(|&unit| unit == 0).unwrap_or(units);
            let text = String::from_utf16_lossy(wide.get(..end).unwrap_or_default());
            let _still_locked: Result<(), _> = GlobalUnlock(memory);
            Some(text)
        }
    })();
    // SAFETY: 上で開いたクリップボードを閉じる。
    let _closed: Result<(), _> = unsafe { CloseClipboard() };
    text
}

#[cfg(test)]
mod tests {
    use super::unicode_text;

    /// NULの位置に依らず、短縮した成功値を作らない。
    #[test]
    fn embedded_nul_is_not_a_successful_partial_copy() {
        for text in ["\0", "\0ab", "a\0b", "ab\0", "漢\0字", "😀\0末"] {
            assert!(unicode_text(text).is_err());
        }
    }

    /// 通常のUnicode・改行と空文字列は、値の後に終端だけを付ける。
    #[test]
    fn unicode_clipboard_preserves_units_and_has_one_terminator() {
        let expected: Vec<u8> = [0x6f22_u16, 0xd83d, 0xde00, 13, 10, 0]
            .into_iter()
            .flat_map(u16::to_ne_bytes)
            .collect();
        assert_eq!(unicode_text("漢😀\r\n").unwrap(), expected);
        assert_eq!(unicode_text("").unwrap(), vec![0, 0]);
    }
}
