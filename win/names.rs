//! The numbers, flags, and structures that belong to windows.
use crate::base::{HWND, POINT, RECT};

macro_rules! flags {
    ($($n:ident)*) => {$(
        #[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
        pub struct $n(pub u32);
        impl std::ops::BitOr for $n {
            type Output = Self;
            fn bitor(self, o: Self) -> Self {
                Self(self.0 | o.0)
            }
        }
        impl $n {
            pub fn contains(self, o: Self) -> bool {
                self.0 & o.0 == o.0
            }
        }
    )*};
}
flags!(WINDOW_EX_STYLE WINDOW_STYLE SET_WINDOW_POS_FLAGS WINDOWPLACEMENT_FLAGS MESSAGEBOX_STYLE);

pub const WS_EX_TOOLWINDOW: WINDOW_EX_STYLE = WINDOW_EX_STYLE(0x80);
pub const WS_EX_NOACTIVATE: WINDOW_EX_STYLE = WINDOW_EX_STYLE(0x0800_0000);
pub const WS_CHILD: WINDOW_STYLE = WINDOW_STYLE(0x4000_0000);
pub const WS_VISIBLE: WINDOW_STYLE = WINDOW_STYLE(0x1000_0000);
pub const WS_POPUP: WINDOW_STYLE = WINDOW_STYLE(0x8000_0000);
pub const ES_AUTOHSCROLL: i32 = 0x80;

pub const SWP_NOSIZE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(1);
pub const SWP_NOMOVE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(2);
pub const SWP_NOZORDER: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(4);
pub const SWP_NOACTIVATE: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(0x10);
pub const SWP_SHOWWINDOW: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(0x40);
pub const SWP_FRAMECHANGED: SET_WINDOW_POS_FLAGS = SET_WINDOW_POS_FLAGS(0x20);
pub const HWND_TOP: HWND = HWND(std::ptr::null_mut());

pub const WM_SETTEXT: u32 = 0x0c;
pub const WM_SETFONT: u32 = 0x30;
pub const WM_CUT: u32 = 0x300;
pub const WM_COPY: u32 = 0x301;
pub const WM_PASTE: u32 = 0x302;
pub const WM_APP: u32 = 0x8000;
pub const EM_GETSEL: u32 = 0xb0;
pub const EM_SETSEL: u32 = 0xb1;

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
pub struct SHOW_WINDOW_CMD(pub i32);
pub const SW_HIDE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(0);
pub const SW_SHOWNORMAL: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(1);
pub const SW_SHOWMINIMIZED: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(2);
pub const SW_SHOWMAXIMIZED: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(3);
pub const SW_MAXIMIZE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(3);
pub const SW_SHOW: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(5);
pub const SW_MINIMIZE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(6);
pub const SW_SHOWNA: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(8);
pub const SW_SHOWNOACTIVATE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(4);
pub const SW_RESTORE: SHOW_WINDOW_CMD = SHOW_WINDOW_CMD(9);

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct WINDOW_LONG_PTR_INDEX(pub i32);
pub const GWLP_HINSTANCE: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(-6);
pub const GWL_EXSTYLE: WINDOW_LONG_PTR_INDEX = WINDOW_LONG_PTR_INDEX(-20);
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct SYSTEM_METRICS_INDEX(pub i32);
pub const SM_CXSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(0);
pub const SM_CYSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(1);
pub const SM_CYFULLSCREEN: SYSTEM_METRICS_INDEX = SYSTEM_METRICS_INDEX(17);
pub const WPF_RESTORETOMAXIMIZED: WINDOWPLACEMENT_FLAGS = WINDOWPLACEMENT_FLAGS(2);
pub const MB_OK: MESSAGEBOX_STYLE = MESSAGEBOX_STYLE(0);
pub const MB_YESNO: MESSAGEBOX_STYLE = MESSAGEBOX_STYLE(4);
pub const MB_ICONERROR: MESSAGEBOX_STYLE = MESSAGEBOX_STYLE(0x10);
pub const MB_ICONINFORMATION: MESSAGEBOX_STYLE = MESSAGEBOX_STYLE(0x40);
pub const IDYES: i32 = 6;
pub const IDNO: i32 = 7;

#[derive(Clone, Copy, Default, Debug)]
pub struct WINDOWPLACEMENT {
    pub length: u32,
    pub flags: WINDOWPLACEMENT_FLAGS,
    pub showCmd: u32,
    pub ptMinPosition: POINT,
    pub ptMaxPosition: POINT,
    pub rcNormalPosition: RECT,
}

#[derive(Clone, Copy, Default, Debug)]
pub struct MONITORINFO {
    pub cbSize: u32,
    pub rcMonitor: RECT,
    pub rcWork: RECT,
    pub dwFlags: u32,
}
#[derive(Clone, Copy)]
pub struct MONITOR_FROM_FLAGS(pub u32);
pub const MONITOR_DEFAULTTONEAREST: MONITOR_FROM_FLAGS = MONITOR_FROM_FLAGS(2);
#[derive(Clone, Copy)]
pub struct DWMWINDOWATTRIBUTE(pub i32);
pub const DWMWA_WINDOW_CORNER_PREFERENCE: DWMWINDOWATTRIBUTE = DWMWINDOWATTRIBUTE(33);
#[derive(Clone, Copy)]
pub struct DWM_WINDOW_CORNER_PREFERENCE(pub i32);
pub const DWMWCP_ROUND: DWM_WINDOW_CORNER_PREFERENCE = DWM_WINDOW_CORNER_PREFERENCE(2);
