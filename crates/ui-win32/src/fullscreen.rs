//! F11 の全画面。配置は窓ごとに保持し、OS の配置情報のまま復帰させる（WIN-10）。

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MONITOR_DEFAULTTONEAREST, MONITORINFO, MonitorFromWindow,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GWL_STYLE, GetWindowLongW, GetWindowPlacement, IsZoomed, SW_RESTORE, SWP_FRAMECHANGED,
    SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER, SetWindowLongW, SetWindowPlacement, SetWindowPos,
    ShowWindow, WINDOWPLACEMENT, WS_OVERLAPPEDWINDOW,
};

#[derive(Debug, Clone, Copy)]
pub(crate) struct Fullscreen {
    placement: WINDOWPLACEMENT,
    frame: i32,
}

impl Fullscreen {
    /// 最大化を解く前に対象画面と復帰先を得る。途中で失敗したら元の枠と配置に戻す。
    #[expect(
        unsafe_code,
        reason = "RS-010: 自分の窓とモニターの配置を Win32 で読み、枠と寸法を変更する（ADR 0002 の 4）"
    )]
    pub(crate) fn enter(window: HWND) -> Option<Self> {
        let mut placement = WINDOWPLACEMENT {
            length: u32::try_from(size_of::<WINDOWPLACEMENT>()).ok()?,
            ..WINDOWPLACEMENT::default()
        };
        let mut info = MONITORINFO {
            cbSize: u32::try_from(size_of::<MONITORINFO>()).ok()?,
            ..MONITORINFO::default()
        };
        // SAFETY: UI スレッドの自窓。サイズを設定した局所変数を呼び出し中だけ書かせる。
        unsafe {
            let monitor = MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST);
            GetMonitorInfoW(monitor, &raw mut info).ok().ok()?;
            GetWindowPlacement(window, &raw mut placement).ok()?;
            let area = info.rcMonitor;
            let width = area.right.checked_sub(area.left)?;
            let height = area.bottom.checked_sub(area.top)?;
            if IsZoomed(window).as_bool() {
                let _visible = ShowWindow(window, SW_RESTORE);
            }
            let style = GetWindowLongW(window, GWL_STYLE);
            let frame = style & WS_OVERLAPPEDWINDOW.0.cast_signed();
            let saved = Self { placement, frame };
            let previous = SetWindowLongW(window, GWL_STYLE, style & !frame);
            if previous == 0_i32
                || SetWindowPos(
                    window,
                    None,
                    area.left,
                    area.top,
                    width,
                    height,
                    SWP_FRAMECHANGED | SWP_NOZORDER,
                )
                .is_err()
            {
                return saved.leave(window);
            }
            Some(saved)
        }
    }

    /// 復帰に失敗したら再試行できるように配置を残す。
    #[expect(
        unsafe_code,
        reason = "RS-010: 自分の窓の枠と配置を Win32 で復元する（ADR 0002 の 4）"
    )]
    pub(crate) fn leave(self, window: HWND) -> Option<Self> {
        // SAFETY: 同じ UI スレッドで同じ窓から得た配置。呼び出し中だけ self の領域を読ませる。
        unsafe {
            let style = GetWindowLongW(window, GWL_STYLE);
            if SetWindowLongW(window, GWL_STYLE, style | self.frame) == 0_i32
                || SetWindowPlacement(window, &raw const self.placement).is_err()
                || SetWindowPos(
                    window,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
                )
                .is_err()
            {
                return Some(self);
            }
        }
        None
    }
}
