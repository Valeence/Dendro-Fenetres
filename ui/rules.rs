use super::*;

impl Panel {
    pub(super) fn saved(&mut self, s: &App) {
        self.title(
            "Réglages enregistrés",
            "Modifie une règle même si l’application est fermée.",
        );
        self.divider(130);
        for (row, (i, p)) in s
            .data
            .profiles
            .iter()
            .enumerate()
            .skip(s.first_profile)
            .take(PROFILE_ROWS)
            .enumerate()
        {
            let y = 146 + row as i32 * 77;
            let b = [290, y, 754, 68];
            let hover = self.bind(b, A::Select(i));
            self.c.rect([290, y - 4, 754, 1], 0, EDGE);
            if hover {
                self.c.rect(b, 7, CARD);
            }
            self.c
                .text([294, y, 35, 68], format!("{:02}", i + 1), 211, FADE);
            self.c.text([337, y + 8, 369, 26], &p.name, -16, WHITE);
            let detail = if p.id == "default" {
                "Ctrl + Alt + F pour les autres fenêtres".to_string()
            } else if p.title.is_empty() {
                p.exe.clone()
            } else if p.exe.is_empty() {
                format!("Titre contenant « {} »", p.title)
            } else {
                format!("{}   ·   {}", p.exe, p.title)
            };
            self.c.text([337, y + 34, 369, 23], detail, 13, SUB);
            self.c.right(
                [718, y, 125, 68],
                format!("{} × {}", p.width, p.height),
                -14,
                SOFT,
            );
            self.c.right(
                [859, y, 127, 68],
                if p.auto {
                    if p.full_only {
                        "Plein écran"
                    } else {
                        "Premier plan"
                    }
                } else {
                    "Manuel"
                },
                13,
                if p.auto { ACCENT } else { SUB },
            );
            self.c.glyph([995, y, 39, 68], '\u{e76c}', 13, SUB);
        }
        if s.first_profile > 0 {
            self.icon([962, 622, 35, 33], '\u{e70e}', 14, A::PrevProfiles);
        }
        if s.first_profile + PROFILE_ROWS < s.data.profiles.len() {
            self.icon([1005, 622, 35, 33], '\u{e70d}', 14, A::NextProfiles);
        }
        self.divider(677);
        self.button(
            [290, 696, 168, 44],
            "Préférences",
            A::Tab(Page::Prefs),
            false,
            true,
        );
        self.button([858, 696, 186, 44], "Nouvelle règle", A::New, true, true);
    }
    pub(super) fn rows(&mut self, s: &App, x: i32, w: i32) {
        let ids = s.filtered();
        let end = ids.len();
        self.field(
            s,
            Field::Search,
            [x, 144, w, 43],
            "Rechercher une application…",
        );
        if ids.is_empty() {
            self.c
                .mid([x, 304, w, 31], "Aucune fenêtre trouvée", -16, SOFT);
            self.c.mid(
                [x, 339, w, 28],
                "Essaie un autre nom ou ouvre l’application.",
                13,
                SUB,
            );
        }
        for (row, &i) in ids.iter().skip(s.first).take(LIST_ROWS).enumerate() {
            let y = 200 + row as i32 * 58;
            let win = &s.apps[i];
            let b = [x, y, w, 54];
            let on = self.bind(b, A::Choose(i));
            if on {
                self.c.rect(b, 9, CARD)
            }
            let (title, exe) = (title(win), exe(win));
            let label = if title.is_empty() { &exe } else { &title };
            self.app_icon(s, win, x + 8, y + 11);
            let room = w - 61;
            self.c.text([x + 53, y + 4, room, 23], label, -14, WHITE);
            self.c.text(
                [x + 53, y + 27, room, 21],
                if win.minimized != 0 {
                    format!("{exe}  ·  réduite")
                } else {
                    exe
                },
                12,
                SUB,
            );
        }
        self.c.text(
            [x, 617, w - 95, 33],
            if end == 0 {
                "0 fenêtre".to_owned()
            } else {
                format!(
                    "{} – {}   /   {} fenêtres",
                    s.first + 1,
                    (s.first + LIST_ROWS).min(end),
                    end
                )
            },
            13,
            SUB,
        );
        if s.first > 0 {
            self.icon([x + w - 80, 617, 35, 33], '\u{e70e}', 14, A::PrevApps)
        }
        if end > s.first + LIST_ROWS {
            self.icon([x + w - 39, 617, 35, 33], '\u{e70d}', 14, A::NextApps)
        }
    }
    pub(super) fn pick(&mut self, s: &App) {
        self.title(
            "Choisir une fenêtre",
            "Choisis la fenêtre qui doit recevoir ces réglages.",
        );
        self.rows(s, 290, 754);
        self.divider(677);
        self.button([887, 696, 157, 44], "Annuler", A::Cancel, false, true);
    }
    pub(super) fn editor(&mut self, s: &App, new: bool) {
        self.window_list(s);
        self.c.text(
            [468, 66, 650, 34],
            if new {
                "Nouvelle règle"
            } else {
                "Modifier la règle"
            },
            -21,
            WHITE,
        );
        self.c.text(
            [468, 100, 670, 24],
            "Choisis une fenêtre à gauche ou indique le fichier exécutable.",
            14,
            SUB,
        );
        self.c.rect([468, 139, 667, 1], 0, EDGE);
        for (y, l, f, w, example) in [
            (151, "Nom de la règle", Field::Name, 670, "Mon application"),
            (249, "Programme", Field::Exe, 474, "Ex. vlc.exe"),
            (
                347,
                "Titre contenant",
                Field::Title,
                670,
                "Facultatif, par exemple le nom d’un site",
            ),
        ] {
            self.c.text([466, y, 670, 27], l, -15, WHITE);
            self.field(s, f, [466, y + 34, w, 44], example);
        }
        self.button(
            [956, 283, 180, 44],
            "Parcourir les .exe",
            A::Browse,
            false,
            true,
        );
        self.c.text([466, 436, 670, 26], "Garde une partie stable du titre ou laisse ce champ vide pour accepter tous les titres.", 14, SUB);
        self.c.rect([466, 491, 670, 1], 0, EDGE);
        self.c
            .text([466, 511, 670, 30], "Quand placer la fenêtre ?", -15, WHITE);
        let active = if !s.edit.auto {
            0
        } else if s.edit.full_only {
            2
        } else {
            1
        };
        for (i, l) in ["Manuellement", "Au premier plan", "En plein écran"]
            .iter()
            .enumerate()
        {
            self.chip(
                [466 + i as i32 * 227, 555, 215, 44],
                l,
                A::Trigger(i as i32),
                active == i,
                true,
            )
        }
        let hint = match active {
            0 => "Utilise « Appliquer » ou le raccourci Ctrl + Alt + F.",
            1 => "Dendro App place la fenêtre dès qu’elle passe au premier plan.",
            _ => "Dendro App attend que la fenêtre au premier plan couvre tout l’écran.",
        };
        self.c.text([466, 616, 670, 28], hint, 14, SUB);
        self.c.rect([466, 643, 670, 1], 0, EDGE);
        if !new && s.fresh.is_none() {
            let b = [466, 662, 158, 44];
            if self.bind(b, A::Remove) {
                self.c.rect(b, 8, 0x3c232d)
            }
            self.c.mid(b, "Supprimer", -14, RED)
        }
        self.button([811, 662, 126, 44], "Annuler", A::Cancel, false, true);
        self.button(
            [950, 662, 186, 44],
            if new {
                "Créer la règle"
            } else {
                "Enregistrer"
            },
            A::Submit,
            true,
            true,
        );
    }
}
