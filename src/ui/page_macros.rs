//! Macro editor page: macro list, action list and editing buttons.

use super::*;

const BTN_RECORD: u32 = 1100;
const BTN_DELAY: u32 = 1101;
const BTN_CLEAR: u32 = 1102;
const BTN_PUSH: u32 = 1103;

impl App {
    pub(crate) fn page_macros(&mut self, r: Rect) {
        let (left, right) = self.columns(r, self.px(260.0));

        self.panel(left, CARD_RADIUS);
        self.c.text(self.f.h3, "宏列表", left.x + self.px(18.0), left.y + self.px(16.0), self.th.text);
        let mut y = left.y + self.px(50.0);
        for (i, m) in self.s.macros.clone().iter().enumerate() {
            let item = Rect::new(left.x + self.px(10.0), y, left.w - self.px(20.0), self.px(54.0));
            let sel = self.sel_macro == i;
            let hov = self.hit(item);
            if hov {
                self.hot = 1000 + i as u32;
            }
            if sel {
                self.c.fill_round(item, self.px(10.0), self.th.accent_dim);
            } else if hov {
                self.c.fill_round(item, self.px(10.0), self.th.card_hi);
            }
            self.c.text(
                self.f.body,
                &m.name,
                item.x + self.px(14.0),
                item.y + self.px(10.0),
                if sel { self.th.text } else { self.th.text_dim },
            );
            self.c.text(
                self.f.tiny,
                &format!("{} 个动作 · 槽位 {}", m.actions.len(), m.slot + 1),
                item.x + self.px(14.0),
                item.y + self.px(32.0),
                self.th.text_mute,
            );
            if hov && self.clicked {
                self.sel_macro = i;
            }
            y += self.px(58.0);
        }

        self.panel(right, CARD_RADIUS);
        if self.sel_macro >= self.s.macros.len() {
            self.sel_macro = 0;
        }
        let m = self.s.macros[self.sel_macro].clone();
        self.c.text(self.f.h2, &m.name, right.x + self.px(22.0), right.y + self.px(18.0), self.th.text);
        self.c.text(
            self.f.small,
            &format!("{} 个动作", m.actions.len()),
            right.x + self.px(22.0),
            right.y + self.px(46.0),
            self.th.text_mute,
        );

        let btns = [
            ("录入按键", BTN_RECORD),
            ("插入延时", BTN_DELAY),
            ("清空", BTN_CLEAR),
            ("下发到鼠标", BTN_PUSH),
        ];
        let mut bx = right.right() - self.px(22.0);
        for (label, id) in btns.iter().rev() {
            let w = self.c.text_w(self.f.small, label) + self.px(20.0);
            bx -= w;
            let primary = *id == BTN_PUSH;
            let enabled = self.link.is_connected() || !primary;
            if self.button_style(*id, Rect::new(bx, right.y + self.px(22.0), w, self.px(30.0)), label, primary, enabled) {
                match *id {
                    BTN_RECORD => {
                        self.capturing = true;
                        self.toast("请按下要录制的按键，ESC 结束");
                    }
                    BTN_DELAY => {
                        if let Some(mm) = self.s.macros.get_mut(self.sel_macro) {
                            mm.actions.push(Action {
                                kind: ActKind::Delay,
                                code: 0,
                                delay: 50,
                                vk_name: "延时 50ms".into(),
                            });
                        }
                    }
                    BTN_CLEAR => {
                        if let Some(mm) = self.s.macros.get_mut(self.sel_macro) {
                            mm.actions.clear();
                        }
                    }
                    BTN_PUSH => {
                        if let Some(mm) = self.s.macros.get(self.sel_macro).cloned() {
                            let ok = self.link.write_macro(&mm);
                            self.toast(if ok { "宏已下发" } else { "宏下发失败" });
                        }
                    }
                    _ => {}
                }
                save(&self.s);
            }
            bx -= self.px(8.0);
        }

        let list = Rect::new(
            right.x + self.px(16.0),
            right.y + self.px(70.0),
            right.w - self.px(32.0),
            right.bottom() - right.y - self.px(86.0),
        );
        self.c.fill_round(list, self.px(10.0), blend(self.th.card, self.th.bg, 0.5));
        let oldclip = self.c.clip_to(list);
        let mut y = list.y + self.px(8.0) - self.scroll_macros;
        if m.actions.is_empty() {
            let bh = self.px(150.0);
            let by = list.cy() - bh / 2 - self.px(10.0);
            // keyboard glyph
            let kx = list.cx() - self.px(26.0);
            self.c.stroke_round(Rect::new(kx, by, self.px(52.0), self.px(34.0)), self.px(8.0), self.th.line_hi, 2);
            for r in 0..2 {
                for c in 0..5 {
                    self.c.fill_round(
                        Rect::new(kx + self.px(8.0) + c * self.px(8.0), by + self.px(8.0) + r * self.px(9.0), self.px(4.0), self.px(4.0)),
                        1,
                        self.th.line_hi,
                    );
                }
            }
            self.c.text_c(self.f.h3, "还没有动作", list.cx(), by + self.px(52.0), self.th.text);
            self.c.text_c(
                self.f.small,
                "点击右上角「录入按键」，然后按下想录进宏的键",
                list.cx(),
                by + self.px(76.0),
                self.th.text_mute,
            );
            self.c.text_c(
                self.f.tiny,
                "Esc 结束录制 · 点击任意动作行可删除 · 支持插入延时",
                list.cx(),
                by + self.px(98.0),
                blend(self.th.text_mute, self.th.bg, 0.25),
            );
        }
        for (i, a) in m.actions.iter().enumerate() {
            let row = Rect::new(list.x + self.px(8.0), y, list.w - self.px(16.0), self.px(34.0));
            if row.y >= list.y && row.bottom() <= list.bottom() {
                let hov = self.hit(row);
                if hov {
                    self.hot = 1200 + i as u32;
                }
                if hov {
                    self.c.fill_round(row, self.px(7.0), self.th.card_hi);
                }
                let kind = match a.kind {
                    ActKind::KeyDown => "按下",
                    ActKind::KeyUp => "抬起",
                    ActKind::MouseDown => "鼠标按下",
                    ActKind::MouseUp => "鼠标抬起",
                    ActKind::Delay => "延时",
                };
                let col = match a.kind {
                    ActKind::Delay => self.th.warn,
                    ActKind::KeyUp | ActKind::MouseUp => self.th.text_dim,
                    _ => self.th.accent,
                };
                self.c.fill_round(
                    Rect::new(row.x + self.px(8.0), row.cy() - self.px(3.0), self.px(6.0), self.px(6.0)),
                    3,
                    col,
                );
                self.c.text(self.f.small, kind, row.x + self.px(24.0), row.cy() - self.px(8.0), self.th.text_dim);
                self.c.text(self.f.small, &a.vk_name, row.x + self.px(96.0), row.cy() - self.px(8.0), self.th.text);
                if a.kind == ActKind::Delay {
                    self.c.text_r(
                        self.f.tiny,
                        &format!("{} ms", a.delay),
                        row.right() - self.px(24.0),
                        row.cy() - self.px(7.0),
                        self.th.text_mute,
                    );
                }
                if hov && self.clicked {
                    if let Some(mm) = self.s.macros.get_mut(self.sel_macro) {
                        mm.actions.remove(i);
                    }
                    break;
                }
            }
            y += self.px(36.0);
        }
        let content_h = y - (list.y + self.px(8.0)) + self.scroll_macros;
        self.c.restore_clip(oldclip);
        let (offset, max) = self.wheel_scroll(list, self.scroll_macros, content_h);
        self.scroll_macros = offset;
        self.scrollbar(list, self.scroll_macros, content_h, max);
    }
}