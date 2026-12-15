//! Sensitivity page: five DPI stages, stage count and indicator colours.

use super::*;

impl App {
    pub(crate) fn page_dpi(&mut self, r: Rect) {
        let pad = self.px(PAGE_PAD);
        let card = Rect::new(r.x + pad, r.y + pad, r.w - pad * 2, r.h - pad * 2);
        self.panel(card, CARD_RADIUS);
        self.c.text(self.f.h3, "DPI 档位", card.x + self.px(24.0), card.y + self.px(20.0), self.th.text);
        self.c.text(
            self.f.small,
            "每一档可单独设定数值与指示颜色，滚轮下方的 DPI 键用于循环切换。",
            card.x + self.px(24.0),
            card.y + self.px(46.0),
            self.th.text_mute,
        );

        let mut y = card.y + self.px(84.0);
        for i in 0..5usize {
            let row = Rect::new(card.x + self.px(16.0), y, card.w - self.px(32.0), self.px(66.0));
            let enabled = i < self.s.dpi_count as usize;
            let hov = self.hit(row);
            if hov {
                self.hot = 300 + i as u32;
            }
            self.c.fill_round(
                row,
                self.px(12.0),
                if hov { self.th.card_hi } else { blend(self.th.card, self.th.bg, 0.35) },
            );
            // colour dot
            let col = self.s.dpi_colors[i];
            let cc = rgb(col[0], col[1], col[2]);
            self.c.ellipse(
                row.x + self.px(22.0),
                row.cy(),
                self.px(8.0),
                self.px(8.0),
                if enabled { cc } else { self.th.line_hi },
            );
            if enabled {
                self.c.ellipse(
                    row.x + self.px(22.0),
                    row.cy(),
                    self.px(3.0),
                    self.px(3.0),
                    blend(cc, rgb(255, 255, 255), 0.65),
                );
            }
            self.c.text(
                self.f.body,
                &format!("档位 {}", i + 1),
                row.x + self.px(42.0),
                row.cy() - self.px(9.0),
                if enabled { self.th.text } else { self.th.text_mute },
            );
            // value slider
            let sl = Rect::new(
                row.x + self.px(126.0),
                row.y + self.px(14.0),
                row.w - self.px(126.0) - self.px(260.0),
                self.px(20.0),
            );
            if enabled {
                let tint = if self.s.dpi[i] >= 200 { cc } else { self.th.accent };
                let (v, ch) = self.slider_tint(400 + i as u32, sl, self.s.dpi[i] as f32, 200.0, 12000.0, 100.0, tint);
                if ch {
                    self.s.dpi[i] = v as u16;
                }
            } else {
                self.c.fill_round(Rect::new(sl.x, sl.cy() - 2, sl.w, 4), 2, self.th.line);
            }
            self.c.text_r(
                self.f.num,
                &format!("{}", self.s.dpi[i]),
                row.right() - self.px(190.0),
                row.cy() - self.px(10.0),
                if enabled { self.th.text } else { self.th.text_mute },
            );
            self.c.text(self.f.tiny, "DPI", row.right() - self.px(184.0), row.cy() - self.px(7.0), self.th.text_mute);
            // active-stage chip
            let rad = Rect::new(row.right() - self.px(114.0), row.cy() - self.px(11.0), self.px(98.0), self.px(22.0));
            let sel = self.s.dpi_active as usize == i && enabled;
            if self.chip(500 + i as u32, rad, if sel { "当前档位" } else { "设为当前" }, sel) && enabled {
                self.s.dpi_active = i as u8;
            }
            y += self.px(74.0);
        }

        // stage count
        let y2 = y + self.px(6.0);
        self.c.text(self.f.small, "启用的档位数", card.x + self.px(24.0), y2, self.th.text_mute);
        for n in 1..=5u8 {
            let b = Rect::new(
                card.x + self.px(150.0) + (n as i32 - 1) * self.px(54.0),
                y2 - self.px(6.0),
                self.px(44.0),
                self.px(28.0),
            );
            if self.chip(600 + n as u32, b, &format!("{}", n), self.s.dpi_count == n) {
                self.s.dpi_count = n;
                if self.s.dpi_active >= n {
                    self.s.dpi_active = n - 1;
                }
            }
        }

        // ---- colour section ----
        let top = card.bottom() - self.px(104.0);
        self.c.fill(Rect::new(card.x + self.px(16.0), top, card.w - self.px(32.0), 1), self.th.line);
        let cy = top + self.px(20.0);
        self.c.text(self.f.small, "档位指示色", card.x + self.px(24.0), cy + self.px(4.0), self.th.text_mute);
        self.c.text(
            self.f.tiny,
            "选择档位后调整该档的灯光颜色",
            card.x + self.px(24.0),
            cy + self.px(26.0),
            self.th.text_mute,
        );
        for i in 0..5usize {
            let x = card.x + self.px(180.0) + i as i32 * self.px(42.0);
            let col = self.s.dpi_colors[i];
            let c = rgb(col[0], col[1], col[2]);
            let bx = Rect::new(x, cy - self.px(6.0), self.px(32.0), self.px(32.0));
            let sel = self.sel_dpi_color == i;
            if sel {
                self.c.stroke_round(
                    Rect::new(bx.x - self.px(3.0), bx.y - self.px(3.0), bx.w + self.px(6.0), bx.h + self.px(6.0)),
                    self.px(11.0),
                    self.th.accent,
                    2,
                );
            }
            self.c.fill_round(bx, self.px(9.0), c);
            if self.hit(bx) {
                self.hot = 660 + i as u32;
            }
            if self.hit(bx) && self.clicked {
                self.sel_dpi_color = i;
            }
            self.c.text_c(
                self.f.tiny,
                &format!("{}", i + 1),
                bx.cx(),
                cy + self.px(34.0),
                if sel { self.th.text } else { self.th.text_mute },
            );
        }
        self.dpi_color_editor(Rect::new(
            card.right() - self.px(300.0),
            cy - self.px(10.0),
            self.px(276.0),
            self.px(74.0),
        ));
    }

    fn dpi_color_editor(&mut self, r: Rect) {
        if !self.s.dpi_color_on {
            return;
        }
        let idx = self.sel_dpi_color.min(4);
        let mut c = self.s.dpi_colors[idx];
        let mut changed = false;
        for i in 0..3usize {
            let y = r.y + i as i32 * self.px(24.0);
            let sl = Rect::new(r.x + self.px(20.0), y, r.w - self.px(62.0), self.px(18.0));
            if self.channel_slider(700 + i as u32, sl, CHANNEL_LABELS[i], (r.x, y + self.px(5.0)), i, &mut c[i]) {
                changed = true;
            }
            self.c.text_r(
                self.f.tiny,
                &format!("{}", c[i]),
                r.right(),
                y + self.px(5.0),
                self.th.text_dim,
            );
        }
        if changed {
            self.s.dpi_colors[idx] = c;
        }
    }
}