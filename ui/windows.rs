//! Placement des fenêtres et sélecteur commun à l'éditeur de règles.
use super::*;

const WINDOW_PANEL: Ink = 0x131311;

impl Panel {
    pub(super) fn windows(&mut self, s: &App) {
        self.window_list(s);
        if s.auto_select {
            self.c.glyph([468, 312, 667, 65], '\u{e7f4}', 43, ACCENT);
            self.c
                .mid([468, 389, 667, 37], "Choisis une fenêtre", -23, WHITE);
            self.c.mid(
                [468, 431, 667, 28],
                "Ouvre une application ou prépare son placement à l’avance.",
                15,
                SUB,
            );
            self.button([707, 492, 188, 44], "Nouvelle règle", A::New, true, true);
            return;
        }
        self.window_details(s);
        self.window_preview(s);
        self.window_dimensions(s);
        self.window_options(s);
    }

    pub(super) fn window_list(&mut self, s: &App) {
        self.c.rect([427, 67, 1, 669], 0, EDGE);
        let ids = s.sidebar_windows();
        self.c
            .text([123, 66, 207, 36], "Applications ouvertes", -17, WHITE);
        if ids.len() <= LIST_ROWS {
            self.c
                .right([339, 66, 57, 36], format!("{:02}", ids.len()), 212, SUB);
        }
        if s.first_window > 0 {
            self.icon([340, 69, 31, 31], '\u{e70e}', 13, A::PrevWindows);
        }
        if s.first_window + LIST_ROWS < ids.len() {
            self.icon([374, 69, 31, 31], '\u{e70d}', 13, A::NextWindows);
        }
        self.field(s, Field::Filter, [123, 113, 281, 39], "Rechercher…");
        if !s.filter.is_empty() {
            self.icon([369, 117, 31, 30], '\u{e711}', 13, A::ClearFilter);
        } else if !matches!(s.focus, Some((Field::Filter, _))) {
            self.c.right([322, 113, 68, 39], "Ctrl + F", 211, SUB);
        }
        if ids.is_empty() {
            self.c.glyph([142, 344, 263, 53], '\u{e721}', 29, SUB);
            self.c.mid(
                [142, 401, 263, 30],
                if s.filter.is_empty() {
                    "Aucune fenêtre ouverte"
                } else {
                    "Aucun résultat"
                },
                -16,
                SOFT,
            );
            if !s.filter.is_empty() {
                self.button(
                    [176, 449, 195, 40],
                    "Effacer la recherche",
                    A::ClearFilter,
                    false,
                    true,
                );
            }
        }
        for (row, &i) in ids.iter().skip(s.first_window).take(LIST_ROWS).enumerate() {
            let win = &s.apps[i];
            let y = 168 + row as i32 * 67;
            let active = if matches!(s.page, Page::Editor(_)) {
                s.selected_app == Some((win.handle, win.pid))
            } else {
                s.target.as_ref().is_some_and(|t| t.same_window(win))
            };
            let b = [115, y, 292, 65];
            let hovered = self.bind(b, win.action());
            self.c.rect([124, y, 277, 1], 0, 0x252523);
            if active || hovered {
                self.c.rect(b, 7, if active { PC_BG } else { CARD });
            }
            if active {
                self.c.rect([115, y + 17, 2, 31], 1, ACCENT)
            }
            self.app_icon(s, win, 130, y + 16);
            let name = app_name(win);
            let caption = title(win);
            let detail = if caption.is_empty() || caption.eq_ignore_ascii_case(&name) {
                exe(win)
            } else {
                caption
            };
            let room = if active { 191 } else { 219 };
            self.c.text(
                [175, y + 9, room, 24],
                name,
                -15,
                if active { 0x9cc4ff } else { WHITE },
            );
            self.c.text(
                [175, y + 33, room, 21],
                if win.minimized != 0 {
                    format!("Réduite  ·  {detail}")
                } else {
                    detail
                },
                12,
                if active { SOFT } else { SUB },
            );
            if active {
                self.c.glyph([370, y, 30, 65], '\u{e73e}', 14, ACCENT);
            }
        }
        if ids.len() > LIST_ROWS {
            let count = ids.len() as i32;
            let height = LIST_ROWS as i32 * 67 - 2;
            let thumb = (height * LIST_ROWS as i32 / count).max(16);
            let y = 168 + (height - thumb) * s.first_window as i32 / (count - LIST_ROWS as i32);
            self.c.rect([411, y, 3, thumb], 1, FADE);
        }
        self.c.rect([123, 652, 278, 1], 0, EDGE);
        self.c
            .text([123, 663, 170, 22], "Placer ou rétablir", 14, SUB);
        self.c.right(
            [313, 663, 83, 22],
            if s.hotkeys.0 { "Actif" } else { "Occupé" },
            13,
            if s.hotkeys.0 { ACCENT } else { RED },
        );
        for (x, width, key) in [(123, 42, "Ctrl"), (171, 38, "Alt"), (215, 28, "F")] {
            self.c.panel([x, 689, width, 25], 5, CARD, EDGE);
            self.c.mid([x, 689, width, 25], key, 212, WHITE);
        }
    }

    fn window_details(&mut self, s: &App) {
        let p = &s.draft;
        let manual = p.id == "default";
        let rule = if let Some(win) = s.current_window().or(s.target.as_ref()) {
            let caption = title(win);
            if caption.is_empty() || caption.eq_ignore_ascii_case(&p.name) {
                exe(win)
            } else {
                format!("{}   ·   {}", exe(win), caption)
            }
        } else if manual {
            "Pour les fenêtres sans réglage dédié".into()
        } else if p.title.is_empty() {
            p.exe.clone()
        } else {
            format!(
                "{}{}Titre contenant « {} »",
                p.exe,
                if p.exe.is_empty() { "" } else { "   ·   " },
                p.title
            )
        };
        self.c.text([468, 66, 282, 34], &p.name, -21, WHITE);
        if !manual {
            self.icon([756, 66, 36, 34], '\u{e70f}', 16, A::Edit);
        }
        self.c.text([468, 100, 495, 22], rule, 13, SUB);
        self.button([987, 71, 148, 37], "Nouvelle règle", A::New, false, true);
        let (state, ok) = s.status();
        self.c.right(
            [797, 73, 170, 28],
            state,
            -13,
            if ok { ACCENT } else { SUB },
        );

        let issue = s.target_issue();
        let hint = if let Some(msg) = s.recovery.as_deref().or(issue) {
            msg
        } else if !s.valid() {
            "Choisis une taille de 320 × 200 px minimum, sans dépasser ton écran."
        } else if p.id == "cs2" || p.exe.eq_ignore_ascii_case("cs2.exe") {
            "CS2    ·    Plein écran fenêtré     /     Normal (4:3)     /     1920 × 1440"
        } else if manual {
            "Active une fenêtre, puis utilise Ctrl + Alt + F pour la placer ou la rétablir."
        } else if s.fresh.is_some() {
            "« Appliquer » mémorise tes réglages et place cette fenêtre."
        } else {
            "Fais glisser les poignées de l’aperçu ou saisis les dimensions au pixel près."
        };
        let ink = if !s.valid() || s.recovery.is_some() || issue.is_some() {
            RED
        } else {
            SOFT
        };
        self.c.glyph([468, 392, 21, 29], '\u{e946}', 14, ink);
        self.c.text([495, 392, 640, 29], hint, 13, ink);
    }

    fn window_preview(&mut self, s: &App) {
        let p = &s.draft;
        let [x, y, w, h] = PREVIEW;
        let sw = s.screen.width.max(1);
        let width = p.width.clamp(1, sw);
        let (left, right) = placement::margins(sw, width, p.alignment()).unwrap_or_default();
        let pixels = |n| (f64::from(n) * f64::from(w) / f64::from(sw)).round() as i32;
        let l = x + pixels(left);
        let r = x + w - pixels(right);
        let v = (1.0 - (p.height as f32 / s.screen.height.max(1) as f32).clamp(0., 1.))
            * h as f32
            * 0.5;
        let top = y + v as i32;
        let bottom = y + h - v as i32;
        let mid = y + h / 2;
        self.c
            .panel([x - 17, y - 30, w + 34, h + 60], 11, PC_BG, 0x393935);
        self.c.preview_scene(PREVIEW);
        self.c.tint(PREVIEW, 0, ACCENT_BG, 145);

        // Les côtés hachurés restent libres. Les deux valeurs sont calculées
        // comme dans le moteur, y compris si l'espace restant est impair.
        for (a, b, px) in [(x, l, left), (r, x + w, right)] {
            let gap = b - a;
            if gap <= 0 {
                continue;
            }
            self.c.rect([a, y, gap, h], 0, 0x1b1b19);
            for offset in (0..gap + h).step_by(13) {
                let start = (offset - h).max(0);
                let end = offset.min(gap);
                if end > start {
                    self.c.line(
                        &[(a + start, y + offset - start), (a + end, y + offset - end)],
                        1.,
                        0x303135,
                    );
                }
            }
            if gap >= 62 {
                self.c
                    .mid([a, mid - 17, gap, 34], format!("{px} px"), 212, SUB);
            }
        }
        for (a, b) in [(y, top), (bottom, y + h)] {
            self.c.tint([l, a, r - l, b - a], 0, SIDE, 210);
        }
        self.c.rect([l, top, r - l, 1], 0, ACCENT);
        self.c.rect([l, bottom - 1, r - l, 1], 0, ACCENT);
        for xx in [l, r] {
            let c = xx.clamp(x + 2, x + w - 2);
            self.c.rect([c - 1, top, 2, bottom - top], 0, ACCENT);
            if (xx == l && p.align == "left") || (xx == r && p.align == "right") {
                continue;
            }
            let on = self.bind([c - 12, y, 24, h], A::Handle);
            self.c
                .rect([c - 3, mid - 18, 6, 36], 3, if on { WHITE } else { ACCENT });
        }
        if r - l >= 88 {
            let detail = r - l >= 175 && bottom - top >= 75;
            self.c.mid(
                [l + 8, mid - if detail { 33 } else { 18 }, r - l - 16, 36],
                format!("{} × {}", p.width, p.height),
                if r - l < 170 { -15 } else { -23 },
                WHITE,
            );
            if detail {
                self.c
                    .mid([l + 8, mid + 6, r - l - 16, 27], &p.name, 14, 0xbedaff);
            }
        }
        self.c.finish_scene(PREVIEW, false);
    }

    fn window_dimensions(&mut self, s: &App) {
        let p = &s.draft;
        for (track, field, label, action, n, min, max) in [
            (
                WIDTH_TRACK,
                Field::Width,
                "Largeur",
                A::WidthSlide,
                p.width,
                320,
                s.screen.width,
            ),
            (
                HEIGHT_TRACK,
                Field::Height,
                "Hauteur",
                A::HeightSlide,
                p.height,
                200,
                s.screen.height,
            ),
        ] {
            let [x, y, w, h] = track;
            self.c.text([x, 435, 62, 38], label, 14, SUB);
            self.field(s, field, [x + 64, 435, w - 64, 38], "");
            // Le bouton rond dépasse du rail à chaque extrémité.
            let on = self.bind([x - 10, y, w + 20, h], action);
            let mid = y + h / 2;
            let ratio = (f64::from(n - min) / f64::from((max - min).max(1))).clamp(0., 1.);
            let fill = (ratio * f64::from(w)).round() as i32;
            self.c.rect([x, mid - 3, w, 6], 3, EDGE);
            self.c.rect([x, mid - 3, fill, 6], 3, ACCENT);
            let ink = if on { WHITE } else { ACCENT };
            self.c.dot(x + fill, mid, 10, ink);
            self.c.dot(x + fill, mid, 8, WINDOW_PANEL);
            self.c.dot(x + fill, mid, 6, ink);
        }
        self.c.text([902, 435, 93, 24], "Position", 14, SUB);
        self.c.panel([902, 462, 233, 40], 9, SIDE, EDGE);
        for (i, label) in ["Gauche", "Centre", "Droite"].into_iter().enumerate() {
            let i = i as i32;
            let b = [906 + i * 75, 466, 75, 32];
            let on = self.bind(b, A::Align(i));
            let ink = if i == p.alignment() {
                self.c.rect(b, 7, EDGE);
                self.c.right([999, 435, 135, 24], label, -14, WHITE);
                WHITE
            } else if on {
                self.c.rect(b, 7, CARD);
                WHITE
            } else {
                SUB
            };
            let x = b[0] + 37;
            self.c.panel(
                [x - 7, 477, 14, 10],
                1,
                if i == p.alignment() { EDGE } else { SIDE },
                ink,
            );
            let edge = x + (i - 1) * 10;
            if i == 1 {
                self.c.rect([edge, 473, 1, 4], 0, ink);
                self.c.rect([edge, 487, 1, 4], 0, ink);
            } else {
                self.c.rect([edge, 474, 1, 16], 0, ink);
            }
        }
        for (i, n) in crate::suite::widths().into_iter().enumerate() {
            let full = n == 0;
            self.chip(
                [468 + 89 * i as i32, 513, if full { 133 } else { 82 }, 32],
                if full {
                    "Écran entier".into()
                } else {
                    n.to_string()
                },
                A::Preset(n),
                if full {
                    p.width == s.screen.width && p.height == s.screen.height
                } else {
                    p.width == n
                },
                n <= s.screen.width,
            );
        }
    }

    fn window_options(&mut self, s: &App) {
        let p = &s.draft;
        let configurable = p.id != "default";
        self.c.rect([468, 559, 667, 1], 0, EDGE);
        for (i, (name, detail, action, active, enabled)) in [
            (
                "Automatique",
                "Au premier plan",
                A::Auto,
                p.auto,
                configurable,
            ),
            (
                "Plein écran seul",
                "Attendre le plein écran",
                A::Full,
                p.full_only,
                configurable && p.auto,
            ),
            (
                "Sans bordures",
                "Masquer le cadre",
                A::Bare,
                p.borderless,
                true,
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let x = 468 + i as i32 * 230;
            self.c.text(
                [x, 575, 155, 27],
                name,
                -15,
                if enabled { WHITE } else { FADE },
            );
            self.c.text(
                [x, 602, 164, 23],
                detail,
                13,
                if enabled { SUB } else { FADE },
            );
            self.toggle([x, 570, 207, 58], action, active, enabled);
        }
        self.c.rect([468, 640, 667, 1], 0, EDGE);
        self.button(
            [468, 660, 119, 44],
            "Rétablir",
            A::Restore,
            false,
            s.can_restore(),
        );
        self.button(
            [847, 660, 141, 44],
            "Enregistrer",
            A::Save,
            false,
            (s.dirty() || s.fresh.is_some() || s.recovery.is_some() || s.data.selected_id != p.id)
                && s.valid(),
        );
        self.button(
            [1000, 660, 135, 44],
            "Appliquer",
            A::Apply,
            true,
            s.valid() && s.target_issue().is_none(),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::desktop::sample;

    fn with_windows(test: impl FnOnce(&mut App)) {
        let dir = std::env::temp_dir().join(crate::settings::unique_id());
        std::fs::create_dir(&dir).unwrap();
        let game = sample(10, "cs2.exe", "Counter-Strike 2", false);
        let mut app = App::new(&dir, game.screen, "TEST".into());
        app.command(A::Tab(Page::Profiles));
        app.update_windows(vec![game, sample(11, "Discord.exe", "Discord", false)]);
        test(&mut app);
        drop(app);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn both_dimension_tracks_and_preview_handles_change_only_the_draft() {
        with_windows(|s| {
            let initial = s.data.profiles.clone();
            s.command(A::Preset(2560));
            let view = draw(s, W, H, None);
            for (track, action) in [(WIDTH_TRACK, A::WidthSlide), (HEIGHT_TRACK, A::HeightSlide)] {
                let [x, y, w, h] = track;
                for pos in [x - 5, x + w / 2, x + w + 5] {
                    assert_eq!(view.hit(pos, y + h / 2), Some(action));
                }
            }
            let [x, y, w, h] = PREVIEW;
            for pos in [x + w / 4, x + 3 * w / 4] {
                assert_eq!(view.hit(pos, y + h / 2), Some(A::Handle));
            }
            s.drag(A::WidthSlide, WIDTH_TRACK[0] - 12);
            s.drag(A::HeightSlide, HEIGHT_TRACK[0] - 12);
            assert_eq!((s.draft.width, s.draft.height), (320, 200));
            s.drag(A::WidthSlide, WIDTH_TRACK[0] + WIDTH_TRACK[2] + 12);
            s.drag(A::HeightSlide, HEIGHT_TRACK[0] + HEIGHT_TRACK[2] + 12);
            assert_eq!((s.draft.width, s.draft.height), (5120, 1440));
            assert_eq!(s.data.profiles, initial);
            assert!(!s.sessions.placed(None));
        });
    }

    #[test]
    fn filter_preserves_exact_target_in_both_lists() {
        with_windows(|s| {
            let second = s.apps[1].action();
            s.command(A::Input(Field::Filter));
            for key in "discord".encode_utf16() {
                s.character(key);
            }
            for page in [Page::Profiles, Page::Editor(false)] {
                if page != s.page {
                    s.command(A::Edit);
                }
                assert_eq!(s.page, page);
                let view = draw(s, W, H, None);
                assert_eq!(view.hit(231, 132), Some(A::Input(Field::Filter)));
                assert_eq!(view.hit(385, 132), Some(A::ClearFilter));
                assert_eq!(view.hit(227, 200), Some(second));
                assert_eq!(view.hit(227, 267), None);
            }
        });
    }
}
