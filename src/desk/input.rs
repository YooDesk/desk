//! 输入语义：与 `hbb.MouseEvent` / `hbb.KeyEvent` 对齐的平台无关数据结构。
//!
//! 掩码常量与 RustDesk 端侧协议一致（`mask & 0x7` 为事件类型，`mask >> 3` 为按钮），
//! 这样浏览器发来的 `MouseEvent` 可以原样映射，不需要自创第二套语义。
//!
//! ## 控制键编号以冻结快照为准
//!
//! [`control_key`] 的数值来自 `protocol/rustdesk/message-v1.proto`（由 `protocol/sources.json`
//! 固定上游提交）。注意该快照的编号与 RustDesk 当前 main **不同**（例如 `Home` 在快照中是 16，
//! 在 main 中是 21）。本产品与浏览器都按快照编号通信，平台适配层负责映射到本地虚拟键码；
//! 不得用上游最新分支的编号覆盖，否则浏览器会打出错误的键。

use crate::json::ApiError;

/// 事件类型掩码。
pub const MOUSE_TYPE_MASK: i32 = 0x7;
/// 移动。
pub const MOUSE_TYPE_MOVE: i32 = 0;
/// 按下。
pub const MOUSE_TYPE_DOWN: i32 = 1;
/// 抬起。
pub const MOUSE_TYPE_UP: i32 = 2;
/// 滚轮。
pub const MOUSE_TYPE_WHEEL: i32 = 3;
/// 触控板模式（本实现不支持）。
pub const MOUSE_TYPE_TRACKPAD: i32 = 4;
/// 相对移动。
pub const MOUSE_TYPE_MOVE_RELATIVE: i32 = 5;

/// 左键。
pub const MOUSE_BUTTON_LEFT: i32 = 0x01;
/// 右键。
pub const MOUSE_BUTTON_RIGHT: i32 = 0x02;
/// 中键。
pub const MOUSE_BUTTON_WHEEL: i32 = 0x04;
/// 后退键。
pub const MOUSE_BUTTON_BACK: i32 = 0x08;
/// 前进键。
pub const MOUSE_BUTTON_FORWARD: i32 = 0x10;

/// 相对位移上限，与端侧一致，防止极端值直接打到 OS API。
pub const MAX_RELATIVE_DELTA: i32 = 10_000;

/// 单个鼠标按钮的物理状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum MouseButton {
    /// 左键。
    Left,
    /// 右键。
    Right,
    /// 中键。
    Middle,
    /// 后退。
    Back,
    /// 前进。
    Forward,
}

impl MouseButton {
    /// 由 `mask >> 3` 得到按钮；未知位返回 `None`。
    pub fn from_mask_bits(bits: i32) -> Option<Self> {
        match bits {
            MOUSE_BUTTON_LEFT => Some(Self::Left),
            MOUSE_BUTTON_RIGHT => Some(Self::Right),
            MOUSE_BUTTON_WHEEL => Some(Self::Middle),
            MOUSE_BUTTON_BACK => Some(Self::Back),
            MOUSE_BUTTON_FORWARD => Some(Self::Forward),
            _ => None,
        }
    }
}

/// 解析后的鼠标输入。
#[derive(Debug, Clone, Copy, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum MouseInput {
    /// 绝对移动（虚拟桌面物理像素）。
    Move {
        /// X。
        x: i32,
        /// Y。
        y: i32,
    },
    /// 相对移动（像素增量，已限幅）。
    MoveRelative {
        /// ΔX。
        dx: i32,
        /// ΔY。
        dy: i32,
    },
    /// 按钮按下。
    Down {
        /// 按钮。
        button: MouseButton,
    },
    /// 按钮抬起。
    Up {
        /// 按钮。
        button: MouseButton,
    },
    /// 滚轮；`vertical` 为正表示向上滚。
    Wheel {
        /// 水平滚动量（正为向右）。
        horizontal: i32,
        /// 垂直滚动量（正为向上）。
        vertical: i32,
    },
}

/// 输入语义错误。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InputError {
    /// 稳定的错误说明。
    pub reason: &'static str,
}

impl std::fmt::Display for InputError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.reason)
    }
}

impl InputError {
    /// 转成 API 错误。
    pub fn into_api(self) -> ApiError {
        ApiError::invalid_request(self.reason)
    }
}

/// 把 `hbb.MouseEvent` 的 `mask/x/y` 解析为 [`MouseInput`]。
///
/// 规则与端侧一致：
/// - `MOUSE_TYPE_MOVE`：绝对坐标；
/// - `MOUSE_TYPE_DOWN/UP`：`mask >> 3` 必须是已知按钮；
/// - `MOUSE_TYPE_WHEEL`：`x/y` 为滚动量；平台适配层再换算成系统刻度；
/// - `MOUSE_TYPE_MOVE_RELATIVE`：`x/y` 为增量，限幅到 ±10000。
pub fn parse_mouse(mask: i32, x: i32, y: i32) -> Result<MouseInput, InputError> {
    let event_type = mask & MOUSE_TYPE_MASK;
    let buttons = mask >> 3;
    match event_type {
        MOUSE_TYPE_MOVE => Ok(MouseInput::Move { x, y }),
        MOUSE_TYPE_MOVE_RELATIVE => Ok(MouseInput::MoveRelative {
            dx: x.clamp(-MAX_RELATIVE_DELTA, MAX_RELATIVE_DELTA),
            dy: y.clamp(-MAX_RELATIVE_DELTA, MAX_RELATIVE_DELTA),
        }),
        MOUSE_TYPE_DOWN | MOUSE_TYPE_UP => {
            let button = MouseButton::from_mask_bits(buttons).ok_or(InputError {
                reason: "unknown mouse button",
            })?;
            Ok(if event_type == MOUSE_TYPE_DOWN {
                MouseInput::Down { button }
            } else {
                MouseInput::Up { button }
            })
        }
        MOUSE_TYPE_WHEEL => Ok(MouseInput::Wheel {
            horizontal: x,
            vertical: y,
        }),
        MOUSE_TYPE_TRACKPAD => Err(InputError {
            reason: "trackpad events are not supported",
        }),
        _ => Err(InputError {
            reason: "unknown mouse event type",
        }),
    }
}

/// 键盘输入。
///
/// 三种方式并存：
/// - [`KeyInput::Text`]：普通文本（中文、emoji 等），不依赖目标机键盘布局；
/// - [`KeyInput::Control`]：物理控制键，按 [`control_key`] 编号；
/// - [`KeyInput::Layout`]：已知布局下的字符键位，供组合键（Ctrl+C 等）使用。
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum KeyInput {
    /// 输入一段文本。
    Text(String),
    /// 按下/抬起一个物理控制键（编号与 `hbb.ControlKey` 一致）。
    Control {
        /// `ControlKey` 枚举值。
        code: i32,
        /// 是否按下。
        down: bool,
    },
    /// 按下/抬起一个布局字符键（用于组合键）。
    Layout {
        /// 字符。
        ch: char,
        /// 是否按下。
        down: bool,
    },
}

/// HTTP 的旧控制键兼容编号。本产品页面和平台适配层使用此表；
/// RustDesk 原生消息的枚举按冻结快照定义，由引擎桥按名称转换，不能直接强制转换整数。
pub mod control_key {
    /// 未知。
    pub const UNKNOWN: i32 = 0;

    macro_rules! define_keys {
        ($($key:ident = $number:literal => $name:ident, $vk:ident $(, $detail:literal)?;)+) => {
            $(
                #[doc = stringify!($name)]
                $(#[doc = $detail])?
                pub const $key: i32 = $number;
            )+

            pub(super) fn name(code: i32) -> Option<&'static str> {
                match code {
                    $($key => Some(stringify!($name)),)+
                    _ => None,
                }
            }
        };
    }
    crate::desk::control_keys::define!(define_keys);
}

/// 控制键的稳定名称，用于错误信息与日志（不含平台虚拟键码）。
///
/// 返回 `None` 表示该编号不在当前支持集合内；调用方必须明确拒绝而不是猜测。
pub fn control_key_name(code: i32) -> Option<&'static str> {
    control_key::name(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_absolute_move() {
        assert_eq!(
            parse_mouse(MOUSE_TYPE_MOVE, 10, 20),
            Ok(MouseInput::Move { x: 10, y: 20 })
        );
    }

    #[test]
    fn parses_button_with_button_bits() {
        let mask = (MOUSE_BUTTON_LEFT << 3) | MOUSE_TYPE_DOWN;
        assert_eq!(
            parse_mouse(mask, 0, 0),
            Ok(MouseInput::Down {
                button: MouseButton::Left
            })
        );
        let mask = (MOUSE_BUTTON_RIGHT << 3) | MOUSE_TYPE_UP;
        assert_eq!(
            parse_mouse(mask, 0, 0),
            Ok(MouseInput::Up {
                button: MouseButton::Right
            })
        );
    }

    #[test]
    fn rejects_unknown_button_and_trackpad() {
        let mask = (0x40 << 3) | MOUSE_TYPE_DOWN;
        assert!(parse_mouse(mask, 0, 0).is_err());
        assert!(parse_mouse(MOUSE_TYPE_TRACKPAD, 0, 0).is_err());
    }

    #[test]
    fn clamps_relative_move() {
        assert_eq!(
            parse_mouse(MOUSE_TYPE_MOVE_RELATIVE, 1_000_000, -1_000_000),
            Ok(MouseInput::MoveRelative {
                dx: MAX_RELATIVE_DELTA,
                dy: -MAX_RELATIVE_DELTA
            })
        );
    }

    #[test]
    fn parses_wheel() {
        assert_eq!(
            parse_mouse(MOUSE_TYPE_WHEEL, 1, -2),
            Ok(MouseInput::Wheel {
                horizontal: 1,
                vertical: -2
            })
        );
    }

    /// HTTP 兼容编号保持稳定；原生 RustDesk 桥按键名映射到冻结消息的枚举。
    #[test]
    fn legacy_http_control_key_numbers_are_stable() {
        let expected: &[(i32, &str)] = &[
            (1, "Alt"),
            (2, "Backspace"),
            (3, "CapsLock"),
            (4, "Control"),
            (5, "Delete"),
            (6, "DownArrow"),
            (7, "End"),
            (8, "Escape"),
            (9, "F1"),
            (10, "F10"),
            (11, "F11"),
            (12, "F12"),
            (13, "F2"),
            (14, "F3"),
            (15, "F4"),
            (16, "Home"),
            (17, "LeftArrow"),
            (18, "Meta"),
            (19, "NumLock"),
            (20, "PageDown"),
            (21, "PageUp"),
            (22, "Return"),
            (23, "RightArrow"),
            (24, "ScrollLock"),
            (25, "Shift"),
            (26, "Space"),
            (27, "Tab"),
            (28, "UpArrow"),
            (29, "Insert"),
            (30, "RControl"),
            (31, "RShift"),
            (32, "RAlt"),
            (33, "RWin"),
        ];
        for (code, name) in expected {
            assert_eq!(control_key_name(*code), Some(*name), "code {code}");
        }
        assert_eq!(control_key_name(0), None);
        assert_eq!(control_key_name(34), Some("Numpad0"));
        assert_eq!(control_key_name(43), Some("Numpad9"));
        assert_eq!(control_key_name(49), Some("NumpadEnter"));
        assert_eq!(control_key_name(51), None);
        assert_eq!(control_key_name(9999), None);
    }

    #[test]
    fn all_supported_control_codes_are_named() {
        for code in [
            control_key::ALT,
            control_key::BACKSPACE,
            control_key::CAPS_LOCK,
            control_key::CONTROL,
            control_key::DELETE,
            control_key::DOWN_ARROW,
            control_key::END,
            control_key::ESCAPE,
            control_key::F1,
            control_key::F2,
            control_key::F3,
            control_key::F4,
            control_key::F10,
            control_key::F11,
            control_key::F12,
            control_key::HOME,
            control_key::LEFT_ARROW,
            control_key::META,
            control_key::NUM_LOCK,
            control_key::PAGE_DOWN,
            control_key::PAGE_UP,
            control_key::RETURN,
            control_key::RIGHT_ARROW,
            control_key::SCROLL_LOCK,
            control_key::SHIFT,
            control_key::SPACE,
            control_key::TAB,
            control_key::UP_ARROW,
            control_key::INSERT,
            control_key::R_CONTROL,
            control_key::R_SHIFT,
            control_key::R_ALT,
            control_key::R_WIN,
        ] {
            assert!(control_key_name(code).is_some(), "code {code}");
        }
    }
}
