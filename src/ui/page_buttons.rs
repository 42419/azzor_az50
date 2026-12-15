//! Button assignment page: clickable mouse diagram and function list.

use super::*;

impl App {
    pub(crate) fn page_buttons(&mut self, r: Rect) {
        let lw = (r.w as f32 * 0.44) as i32;
        let (left, right) = self.columns(r, lw);

        self.panel(left, CARD_RADIUS);
        self.c.text(self.f.small, "点击图示按键进行设置", left.x + self.px(20.0), left.y + self.px(16.0), self.th.text_mute);
        self.draw_mouse(
            Rect::new(left.x, left.y + self.px(24.0), left.w, left.h - self.px(44.0)),
            true,
            Some(self.sel_key),
            true,
        );

        self.panel(right, CARD_RADIUS);
        let idx = self.sel_key.min(5);
        let keynames = ["左键", "右键", "中键", "侧键 后", "侧键 前", "DPI 键"];
        self.c.text(
            self.f.h2,
            &format!("{} · 按键 {}", idx + 1, keynames[idx]),
            right.x + self.px(22.0),
            right.y + self.px(18.0),
            self.th.text,
        );
        self.c.text(
            self.f.small,
            &format!("当前功能：{}", fn_label(self.s.keys[idx], &self.s.macros)),
            right.x + self.px(22.0),
            right.y + self.px(48.0),
            self.th.accent,
        );

        let list_top = right.y + self.px(78.0);
        let list = Rect::new(right.x + self.px(12.0), list_top, right.w - self.px(24.0), right.bottom() - list_top - self.px(12.0));
        let oldclip = self.c.clip_to(list);
        let mut y = list.y - self.scroll_buttons;
        let groups = [G_MOUSE, G_DPI, G_MEDIA, G_ADV, G_MACRO, G_DISABLE];
        let mut id = 900u32;
        for g in groups {
            if g == G_MACRO {
                self.c.text(self.f.tiny, group_name(g), list.x + self.px(8.0), y + self.px(4.0), self.th.text_mute);
                y += self.px(22.0);
                for m in self.s.macros.clone() {
                    let item = Rect::new(list.x + self.px(4.0), y, list.w - self.px(8.0), self.px(34.0));
                    if item.y >= list.y && item.bottom() <= list.bottom() {
                        let bind = macro_fn(m.id);
                        if self.list_item(id, item, &format!("宏 · {}", m.name), self.s.keys[idx] == bind) {
                            self.s.keys[idx] = bind;
                        }
                        id += 1;
                    }
                    y += self.px(36.0);
                }
                continue;
            }
            self.c.text(self.f.tiny, group_name(g), list.x + self.px(8.0), y + self.px(4.0), self.th.text_mute);
            y += self.px(22.0);
            for f in FN_TABLE.iter().filter(|f| f.group == g) {
                let item = Rect::new(list.x + self.px(4.0), y, list.w - self.px(8.0), self.px(34.0));
                if item.y >= list.y && item.bottom() <= list.bottom() {
                    if self.list_item(id, item, f.name, self.s.keys[idx] == f.id) {
                        self.s.keys[idx] = f.id;
                    }
                    id += 1;
                }
                y += self.px(36.0);
            }
        }
        let content_h = y - list.y + self.scroll_buttons;
        self.c.restore_clip(oldclip);
        let (offset, max) = self.wheel_scroll(list, self.scroll_buttons, content_h);
        self.scroll_buttons = offset;
        self.scrollbar(list, self.scroll_buttons, content_h, max);
    }

    fn list_item(&mut self, id: u32, r: Rect, label: &str, selected: bool) -> bool {
        let hov = self.hit(r);
        if hov {
            self.hot = id;
        }
        if selected {
            self.c.fill_round(r, self.px(8.0), self.th.accent_dim);
        } else if hov {
            self.c.fill_round(r, self.px(8.0), self.th.card_hi);
        }
        self.c.text(
            self.f.body,
            label,
            r.x + self.px(12.0),
            r.y + self.px(8.0),
            if selected { self.th.text } else { self.th.text_dim },
        );
        if selected {
            self.c.fill_round(Rect::new(r.x, r.y + self.px(9.0), self.px(3.0), r.h - self.px(18.0)), 2, self.th.accent);
        }
        hov && self.clicked
    }
}