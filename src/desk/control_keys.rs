macro_rules! define {
    ($define:ident) => {
        $define! {
            ALT = 1 => Alt, VK_LMENU;
            BACKSPACE = 2 => Backspace, VK_BACK;
            CAPS_LOCK = 3 => CapsLock, VK_CAPITAL;
            CONTROL = 4 => Control, VK_LCONTROL;
            DELETE = 5 => Delete, VK_DELETE;
            DOWN_ARROW = 6 => DownArrow, VK_DOWN, "下方向键。";
            END = 7 => End, VK_END;
            ESCAPE = 8 => Escape, VK_ESCAPE;
            F1 = 9 => F1, VK_F1;
            F10 = 10 => F10, VK_F10;
            F11 = 11 => F11, VK_F11;
            F12 = 12 => F12, VK_F12;
            F2 = 13 => F2, VK_F2;
            F3 = 14 => F3, VK_F3;
            F4 = 15 => F4, VK_F4;
            HOME = 16 => Home, VK_HOME;
            LEFT_ARROW = 17 => LeftArrow, VK_LEFT, "左方向键。";
            META = 18 => Meta, VK_LWIN, "Meta / Win / Command。";
            NUM_LOCK = 19 => NumLock, VK_NUMLOCK;
            PAGE_DOWN = 20 => PageDown, VK_NEXT;
            PAGE_UP = 21 => PageUp, VK_PRIOR;
            RETURN = 22 => Return, VK_RETURN;
            RIGHT_ARROW = 23 => RightArrow, VK_RIGHT, "右方向键。";
            SCROLL_LOCK = 24 => ScrollLock, VK_SCROLL;
            SHIFT = 25 => Shift, VK_LSHIFT;
            SPACE = 26 => Space, VK_SPACE;
            TAB = 27 => Tab, VK_TAB;
            UP_ARROW = 28 => UpArrow, VK_UP, "上方向键。";
            INSERT = 29 => Insert, VK_INSERT;
            R_CONTROL = 30 => RControl, VK_RCONTROL, "右 Control。";
            R_SHIFT = 31 => RShift, VK_RSHIFT, "右 Shift。";
            R_ALT = 32 => RAlt, VK_RMENU, "右 Alt。";
            R_WIN = 33 => RWin, VK_RWIN, "右 Win。";
            NUMPAD_0 = 34 => Numpad0, VK_NUMPAD0, "小键盘数字 0–9 对应连续编号 34–43。";
            NUMPAD_1 = 35 => Numpad1, VK_NUMPAD1;
            NUMPAD_2 = 36 => Numpad2, VK_NUMPAD2;
            NUMPAD_3 = 37 => Numpad3, VK_NUMPAD3;
            NUMPAD_4 = 38 => Numpad4, VK_NUMPAD4;
            NUMPAD_5 = 39 => Numpad5, VK_NUMPAD5;
            NUMPAD_6 = 40 => Numpad6, VK_NUMPAD6;
            NUMPAD_7 = 41 => Numpad7, VK_NUMPAD7;
            NUMPAD_8 = 42 => Numpad8, VK_NUMPAD8;
            NUMPAD_9 = 43 => Numpad9, VK_NUMPAD9, "小键盘数字 9。";
            NUMPAD_DECIMAL = 44 => Decimal, VK_DECIMAL, "小键盘小数点。";
            NUMPAD_DIVIDE = 45 => Divide, VK_DIVIDE, "小键盘除号。";
            NUMPAD_MULTIPLY = 46 => Multiply, VK_MULTIPLY, "小键盘乘号。";
            NUMPAD_SUBTRACT = 47 => Subtract, VK_SUBTRACT, "小键盘减号。";
            NUMPAD_ADD = 48 => Add, VK_ADD, "小键盘加号。";
            NUMPAD_ENTER = 49 => NumpadEnter, VK_RETURN, "小键盘回车。";
            NUMPAD_EQUAL = 50 => Equals, VK_OEM_NEC_EQUAL, "小键盘等号。";
        }
    };
}
pub(crate) use define;

pub(crate) fn modifier_bit(code: i32) -> u32 {
    match code {
        4 => 1,
        25 => 2,
        1 => 4,
        18 => 8,
        30 => 16,
        31 => 32,
        32 => 64,
        33 => 128,
        _ => 0,
    }
}
