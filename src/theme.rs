use crate::sys::rgb;

pub struct Theme {
    pub bg: u32,
    pub panel: u32,
    pub card: u32,
    pub card_hi: u32,
    pub line: u32,
    pub line_hi: u32,
    pub text: u32,
    pub text_dim: u32,
    pub text_mute: u32,
    pub accent: u32,
    pub accent_dim: u32,
    pub accent_text: u32,
    pub ok: u32,
    pub warn: u32,
    pub danger: u32,
    pub shadow: u32,
}

impl Theme {
    pub fn dark() -> Theme {
        Theme {
            bg: rgb(9, 11, 15),
            panel: rgb(13, 16, 21),
            card: rgb(19, 23, 30),
            card_hi: rgb(25, 31, 40),
            line: rgb(31, 38, 48),
            line_hi: rgb(44, 54, 68),
            text: rgb(232, 238, 246),
            text_dim: rgb(150, 162, 178),
            text_mute: rgb(104, 116, 132),
            accent: rgb(0, 169, 224),
            accent_dim: rgb(0, 106, 141),
            accent_text: rgb(255, 255, 255),
            ok: rgb(46, 204, 143),
            warn: rgb(240, 180, 60),
            danger: rgb(235, 90, 96),
            shadow: rgb(5, 6, 9),
        }
    }
}
