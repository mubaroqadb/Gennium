//! The part of the Win32 API that Gennium's shared code uses, written on top of GTK, GLib, and libsoup. Only what is
//! really called exists here, with the names and shapes of the `windows` crate, so that the shared files build
//! unchanged. Coordinates are physical pixels from the top left, as on Windows, but from that of the main window: under
//! Wayland no program learns where on the screen its windows are.
#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals, clippy::missing_safety_doc, clippy::too_many_arguments)]

#[path = "../../../win/base.rs"]
pub mod base;
mod clock;
mod crypt;
pub mod host;
mod keyboard;
#[path = "../../../win/names.rs"]
mod names;
mod net;
#[path = "../../../win/vk.rs"]
mod vk;
mod window;

pub mod core {
    pub use crate::base::{Error, Result, BOOL, HSTRING, PCWSTR, PWSTR};
    pub use crate::w;
}

pub mod Win32 {
    pub mod Foundation {
        pub use crate::base::{COLORREF, FILETIME, HINSTANCE, HWND, LPARAM, LRESULT, POINT, RECT, SYSTEMTIME, WPARAM};
    }
    pub mod Globalization {
        pub use crate::clock::{GetDateFormatEx, DATE_LONGDATE, ENUM_DATE_FORMATS_FLAGS};
    }
    pub mod Graphics {
        pub mod Dwm {
            pub use crate::window::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND};
        }
        pub mod Gdi {
            pub use crate::base::{HBRUSH, HDC, HFONT, HGDIOBJ};
            pub use crate::window::{
                ClientToScreen, CreateRectRgn, CreateRoundRectRgn, CreateSolidBrush, DeleteObject, GetDC, GetMonitorInfoW, InvalidateRect, MonitorFromWindow, ReleaseDC, ScreenToClient, SetWindowRgn,
                MONITORINFO, MONITOR_DEFAULTTONEAREST,
            };
        }
    }
    pub mod Networking {
        pub mod WinHttp {
            pub use crate::net::*;
        }
    }
    pub mod Security {
        pub mod Cryptography {
            pub use crate::crypt::*;
        }
    }
    pub mod System {
        pub mod SystemInformation {
            pub use crate::clock::GetLocalTime;
        }
        pub mod Time {
            pub use crate::clock::{FileTimeToSystemTime, SystemTimeToTzSpecificLocalTime};
        }
    }
    pub mod UI {
        pub mod Controls {
            pub use crate::window::SetWindowTheme;
        }
        pub mod Input {
            pub mod KeyboardAndMouse {
                pub use crate::keyboard::*;
                pub use crate::window::{GetFocus, ReleaseCapture, SetCapture, SetFocus};
            }
        }
        pub mod Shell {
            pub use crate::window::ShellExecuteW;
        }
        pub mod WindowsAndMessaging {
            pub use crate::base::HMENU;
            pub use crate::window::*;
        }
    }
}
