// ============================================================================
// themes.rs — 24 Built-in Studio Color Themes + Dynamic GTK 4 CSS Generator
// ============================================================================

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

impl Rgb {
    pub fn cairo_f64(self) -> (f64, f64, f64) {
        (
            self.0 as f64 / 255.0,
            self.1 as f64 / 255.0,
            self.2 as f64 / 255.0,
        )
    }

    pub fn hex(self) -> String {
        format!("#{:02X}{:02X}{:02X}", self.0, self.1, self.2)
    }

    pub fn rgba_css(self, alpha: f32) -> String {
        format!("rgba({}, {}, {}, {:.2})", self.0, self.1, self.2, alpha)
    }

    pub fn luma(self) -> f32 {
        0.299 * self.0 as f32 + 0.587 * self.1 as f32 + 0.114 * self.2 as f32
    }
}

#[derive(Clone, Debug)]
pub struct EditorTheme {
    pub name: &'static str,
    pub syntect_theme: &'static str,
    pub bg: Rgb,
    pub gutter_bg: Rgb,
    pub gutter_fg: Rgb,
    pub gutter_active_fg: Rgb,
    pub text_fg: Rgb,
    pub cursor: Rgb,
    pub selection_bg: Rgb,
    pub active_line_bg: Rgb,
    pub indent_guide: Rgb,
    pub scrollbar_track: Rgb,
    pub scrollbar_thumb: Rgb,
    pub scrollbar_hover: Rgb,
    pub tab_bar_bg: Rgb,
    pub status_bg: Rgb,
    pub status_fg: Rgb,
    pub accent: Rgb,
    pub bracket_match_bg: Rgb,
    pub rainbow: [Rgb; 6],
}

impl EditorTheme {
    pub fn all() -> &'static [EditorTheme] {
        THEMES
    }

    pub fn by_index(idx: usize) -> &'static EditorTheme {
        &THEMES[idx % THEMES.len()]
    }

    pub fn is_dark(&self) -> bool {
        self.bg.luma() < 128.0
    }

    pub fn accent_fg(&self) -> Rgb {
        if self.accent.luma() > 145.0 {
            Rgb(16, 18, 26)
        } else {
            Rgb(255, 255, 255)
        }
    }

    /// Generates the complete dynamic GTK 4 CSS stylesheet for the active Studio Theme.
    pub fn to_gtk_css(&self) -> String {
        let bg = self.bg.hex();
        let gutter_bg = self.gutter_bg.hex();
        let tab_bg = self.tab_bar_bg.hex();
        let status_bg = self.status_bg.hex();
        let status_fg = self.status_fg.hex();
        let text_fg = self.text_fg.hex();
        let muted_fg = self.gutter_fg.hex();
        let border = self.indent_guide.hex();
        let active_bg = self.active_line_bg.hex();
        let sel_bg = self.selection_bg.hex();
        let accent = self.accent.hex();
        let accent_fg = self.accent_fg().hex();
        let accent_soft = self.accent.rgba_css(0.18);

        format!(
            r#"
            window, .studio-window {{
                background-color: {bg};
                color: {text_fg};
                font-family: "Figtree", "Inter", "Noto Sans", "Segoe UI", sans-serif;
                font-size: 13px;
            }}

            headerbar.studio-header {{
                background-color: {gutter_bg};
                background-image: none;
                color: {text_fg};
                border-bottom: 1px solid {border};
                min-height: 40px;
                padding: 2px 6px;
            }}

            headerbar.studio-header .title {{
                color: {text_fg};
                font-weight: 700;
                font-size: 13px;
            }}

            headerbar.studio-header .subtitle {{
                color: {muted_fg};
                font-size: 11px;
            }}

            toolbarview > .top-bar {{
                background-color: {gutter_bg};
                box-shadow: none;
            }}

            menubutton.header-menu-btn > button {{
                background-color: transparent;
                background-image: none;
                color: {text_fg};
                border: 1px solid transparent;
                border-radius: 6px;
                padding: 4px 8px;
                min-height: 28px;
            }}

            menubutton.header-menu-btn > button:hover {{
                background-color: {sel_bg};
                border-color: {accent};
            }}

            toast {{
                background-color: {gutter_bg};
                color: {text_fg};
                border: 1px solid {accent};
                border-radius: 10px;
            }}

            menubar {{
                background-color: {tab_bg};
                background-image: none;
                color: {text_fg};
                border-bottom: 1px solid {border};
                padding: 2px 6px;
                font-weight: 600;
            }}

            menubar > item {{
                background-color: transparent;
                background-image: none;
                padding: 4px 10px;
                border-radius: 5px;
                color: {text_fg};
            }}

            menubar > item > label {{
                color: {text_fg};
            }}

            menubar > item:hover, menubar > item:selected {{
                background-color: {accent};
                color: {accent_fg};
            }}

            menubar > item:hover > label, menubar > item:selected > label {{
                color: {accent_fg};
            }}

            popover.menu contents, popover contents {{
                background-color: {gutter_bg};
                color: {text_fg};
                border: 1px solid {border};
                border-radius: 8px;
                padding: 4px;
            }}

            popover.menu modelbutton {{
                padding: 5px 12px;
                border-radius: 5px;
                color: {text_fg};
            }}

            popover.menu modelbutton:hover {{
                background-color: {accent};
                color: {accent_fg};
            }}

            .studio-toolbar {{
                background-color: {gutter_bg};
                border-bottom: 1px solid {border};
                padding: 5px 8px;
            }}

            .tool-btn {{
                background-color: transparent;
                background-image: none;
                color: {text_fg};
                border: 1px solid transparent;
                border-radius: 6px;
                padding: 5px 8px;
                font-size: 12px;
                font-weight: 600;
            }}

            .tool-btn:hover {{
                background-color: {sel_bg};
                border-color: {accent};
            }}

            .tool-btn-active {{
                background-color: {accent_soft};
                background-image: none;
                color: {accent};
                border: 1px solid {accent};
                border-radius: 6px;
                padding: 5px 8px;
                font-size: 12px;
                font-weight: 700;
            }}

            .tool-btn-accent {{
                background-color: {accent};
                background-image: none;
                color: {accent_fg};
                border: 1px solid {accent};
                border-radius: 6px;
                padding: 5px 10px;
                font-size: 12px;
                font-weight: 700;
            }}

            .tool-label-under {{
                font-size: 10.5px;
                font-weight: 600;
            }}

            .tool-label-beside {{
                font-size: 12px;
                font-weight: 600;
            }}

            .tool-sep {{
                background-color: {border};
                min-width: 1px;
                margin: 4px 4px;
            }}

            .tab-bar {{
                background-color: {tab_bg};
                border-bottom: 1px solid {border};
                padding: 3px 6px 0px 6px;
            }}

            .tab-btn {{
                background-color: {gutter_bg};
                background-image: none;
                color: {muted_fg};
                border: 1px solid {border};
                border-bottom: none;
                border-radius: 7px 7px 0px 0px;
                padding: 4px 8px 5px 10px;
                font-size: 12.5px;
                font-weight: 600;
            }}

            .tab-btn:hover {{
                background-color: {active_bg};
                color: {text_fg};
            }}

            .tab-btn-active {{
                background-color: {bg};
                background-image: none;
                color: {text_fg};
                border: 1px solid {border};
                border-top: 2px solid {accent};
                border-bottom: none;
                border-radius: 7px 7px 0px 0px;
                padding: 4px 8px 5px 10px;
                font-size: 12.5px;
                font-weight: 700;
            }}

            .tab-close-btn {{
                background-color: transparent;
                background-image: none;
                color: {muted_fg};
                border: none;
                border-radius: 4px;
                padding: 0px 4px;
                min-width: 18px;
                min-height: 18px;
                font-size: 11px;
            }}

            .tab-close-btn:hover {{
                background-color: {sel_bg};
                color: {text_fg};
            }}

            .sidebar-box {{
                background-color: {gutter_bg};
                border-right: 1px solid {border};
            }}

            .sidebar-header {{
                background-color: {tab_bg};
                color: {accent};
                border-bottom: 1px solid {border};
                padding: 6px 10px;
                font-size: 11.5px;
                font-weight: 800;
                letter-spacing: 0.4px;
            }}

            list.sidebar-list {{
                background-color: transparent;
                color: {text_fg};
            }}

            list.sidebar-list > row {{
                padding: 4px 10px;
                border-radius: 5px;
                margin: 1px 4px;
                color: {text_fg};
            }}

            list.sidebar-list > row:hover {{
                background-color: {active_bg};
            }}

            list.sidebar-list > row:selected {{
                background-color: {sel_bg};
                color: {text_fg};
            }}

            .sidebar-dir {{
                color: {accent};
                font-weight: 700;
            }}

            .sidebar-file {{
                color: {text_fg};
                font-weight: 500;
            }}

            .overlay-bar {{
                background-color: {gutter_bg};
                border-bottom: 1px solid {accent};
                padding: 6px 10px;
            }}

            entry.studio-entry {{
                background-color: {bg};
                color: {text_fg};
                border: 1px solid {border};
                border-radius: 6px;
                padding: 4px 8px;
                min-height: 26px;
                caret-color: {accent};
            }}

            entry.studio-entry:focus {{
                border-color: {accent};
            }}

            .status-bar {{
                background-color: {status_bg};
                color: {status_fg};
                border-top: 1px solid {border};
                padding: 3px 10px;
                font-size: 12px;
                font-weight: 600;
            }}

            .status-pill {{
                background-color: transparent;
                background-image: none;
                color: {status_fg};
                border: none;
                border-radius: 4px;
                padding: 2px 7px;
                min-height: 20px;
                font-size: 12px;
                font-weight: 600;
            }}

            .status-pill:hover {{
                background-color: {sel_bg};
                color: {accent};
            }}

            .status-vim {{
                background-color: {accent};
                color: {accent_fg};
                border-radius: 4px;
                padding: 1px 7px;
                font-size: 11.5px;
                font-weight: 800;
            }}

            .palette-list {{
                background-color: {bg};
                color: {text_fg};
            }}

            .palette-list > row {{
                padding: 7px 12px;
                border-radius: 6px;
                margin: 1px 4px;
            }}

            .palette-list > row:selected {{
                background-color: {sel_bg};
            }}

            .palette-shortcut {{
                color: {accent};
                font-family: monospace;
                font-size: 11.5px;
                font-weight: 700;
            }}

            .muted-label {{
                color: {muted_fg};
            }}

            .drop-target-active {{
                box-shadow: inset 0 0 0 2px {accent};
            }}
            "#
        )
    }
}

const DEFAULT_RAINBOW_DARK: [Rgb; 6] = [
    Rgb(255, 215, 0),   // Gold
    Rgb(218, 112, 214), // Orchid Purple
    Rgb(56, 189, 248),  // Sky Cyan
    Rgb(52, 211, 153),  // Emerald
    Rgb(251, 146, 60),  // Coral Orange
    Rgb(167, 139, 250), // Soft Violet
];

const DEFAULT_RAINBOW_LIGHT: [Rgb; 6] = [
    Rgb(180, 110, 0),   // Deep Amber
    Rgb(147, 51, 234),  // Royal Purple
    Rgb(2, 132, 199),   // Ocean Blue
    Rgb(5, 150, 105),   // Deep Emerald
    Rgb(217, 119, 6),   // Burnt Orange
    Rgb(124, 58, 237),  // Violet
];

pub static THEMES: &[EditorTheme] = &[
    // 1. Tokyo Night
    EditorTheme {
        name: "Tokyo Night",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(26, 27, 38),
        gutter_bg: Rgb(22, 22, 30),
        gutter_fg: Rgb(86, 95, 137),
        gutter_active_fg: Rgb(122, 162, 247),
        text_fg: Rgb(192, 202, 245),
        cursor: Rgb(122, 162, 247),
        selection_bg: Rgb(45, 63, 118),
        active_line_bg: Rgb(33, 35, 50),
        indent_guide: Rgb(44, 48, 68),
        scrollbar_track: Rgb(22, 22, 30),
        scrollbar_thumb: Rgb(59, 66, 97),
        scrollbar_hover: Rgb(122, 162, 247),
        tab_bar_bg: Rgb(19, 20, 28),
        status_bg: Rgb(22, 22, 30),
        status_fg: Rgb(192, 202, 245),
        accent: Rgb(122, 162, 247),
        bracket_match_bg: Rgb(59, 66, 97),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 2. Dracula
    EditorTheme {
        name: "Dracula",
        syntect_theme: "base16-mocha.dark",
        bg: Rgb(40, 42, 54),
        gutter_bg: Rgb(33, 34, 44),
        gutter_fg: Rgb(98, 114, 164),
        gutter_active_fg: Rgb(255, 121, 198),
        text_fg: Rgb(248, 248, 242),
        cursor: Rgb(255, 121, 198),
        selection_bg: Rgb(68, 71, 90),
        active_line_bg: Rgb(49, 52, 66),
        indent_guide: Rgb(60, 63, 80),
        scrollbar_track: Rgb(33, 34, 44),
        scrollbar_thumb: Rgb(68, 71, 90),
        scrollbar_hover: Rgb(189, 147, 249),
        tab_bar_bg: Rgb(25, 26, 34),
        status_bg: Rgb(33, 34, 44),
        status_fg: Rgb(248, 248, 242),
        accent: Rgb(189, 147, 249),
        bracket_match_bg: Rgb(68, 71, 90),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 3. Catppuccin Mocha
    EditorTheme {
        name: "Catppuccin Mocha",
        syntect_theme: "base16-eighties.dark",
        bg: Rgb(30, 30, 46),
        gutter_bg: Rgb(24, 24, 37),
        gutter_fg: Rgb(108, 112, 134),
        gutter_active_fg: Rgb(203, 166, 247),
        text_fg: Rgb(205, 214, 244),
        cursor: Rgb(245, 224, 220),
        selection_bg: Rgb(69, 71, 90),
        active_line_bg: Rgb(38, 38, 56),
        indent_guide: Rgb(49, 50, 68),
        scrollbar_track: Rgb(24, 24, 37),
        scrollbar_thumb: Rgb(69, 71, 90),
        scrollbar_hover: Rgb(203, 166, 247),
        tab_bar_bg: Rgb(17, 17, 27),
        status_bg: Rgb(24, 24, 37),
        status_fg: Rgb(205, 214, 244),
        accent: Rgb(203, 166, 247),
        bracket_match_bg: Rgb(69, 71, 90),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 4. Catppuccin Macchiato
    EditorTheme {
        name: "Catppuccin Macchiato",
        syntect_theme: "base16-eighties.dark",
        bg: Rgb(36, 39, 58),
        gutter_bg: Rgb(30, 32, 48),
        gutter_fg: Rgb(110, 115, 141),
        gutter_active_fg: Rgb(198, 160, 246),
        text_fg: Rgb(202, 211, 245),
        cursor: Rgb(244, 219, 214),
        selection_bg: Rgb(73, 77, 100),
        active_line_bg: Rgb(44, 48, 70),
        indent_guide: Rgb(54, 58, 79),
        scrollbar_track: Rgb(30, 32, 48),
        scrollbar_thumb: Rgb(73, 77, 100),
        scrollbar_hover: Rgb(198, 160, 246),
        tab_bar_bg: Rgb(24, 25, 38),
        status_bg: Rgb(30, 32, 48),
        status_fg: Rgb(202, 211, 245),
        accent: Rgb(198, 160, 246),
        bracket_match_bg: Rgb(73, 77, 100),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 5. Catppuccin Frappe
    EditorTheme {
        name: "Catppuccin Frappe",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(48, 52, 70),
        gutter_bg: Rgb(41, 44, 60),
        gutter_fg: Rgb(115, 121, 148),
        gutter_active_fg: Rgb(202, 158, 230),
        text_fg: Rgb(198, 208, 245),
        cursor: Rgb(242, 213, 207),
        selection_bg: Rgb(81, 87, 109),
        active_line_bg: Rgb(56, 60, 80),
        indent_guide: Rgb(65, 69, 89),
        scrollbar_track: Rgb(41, 44, 60),
        scrollbar_thumb: Rgb(81, 87, 109),
        scrollbar_hover: Rgb(202, 158, 230),
        tab_bar_bg: Rgb(35, 38, 52),
        status_bg: Rgb(41, 44, 60),
        status_fg: Rgb(198, 208, 245),
        accent: Rgb(202, 158, 230),
        bracket_match_bg: Rgb(81, 87, 109),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 6. Catppuccin Latte
    EditorTheme {
        name: "Catppuccin Latte",
        syntect_theme: "InspiredGitHub",
        bg: Rgb(239, 241, 245),
        gutter_bg: Rgb(230, 233, 239),
        gutter_fg: Rgb(140, 143, 161),
        gutter_active_fg: Rgb(136, 57, 239),
        text_fg: Rgb(76, 79, 105),
        cursor: Rgb(220, 138, 120),
        selection_bg: Rgb(204, 208, 218),
        active_line_bg: Rgb(230, 233, 239),
        indent_guide: Rgb(214, 218, 228),
        scrollbar_track: Rgb(230, 233, 239),
        scrollbar_thumb: Rgb(188, 192, 204),
        scrollbar_hover: Rgb(136, 57, 239),
        tab_bar_bg: Rgb(220, 224, 232),
        status_bg: Rgb(230, 233, 239),
        status_fg: Rgb(76, 79, 105),
        accent: Rgb(136, 57, 239),
        bracket_match_bg: Rgb(198, 202, 214),
        rainbow: DEFAULT_RAINBOW_LIGHT,
    },
    // 7. Nord
    EditorTheme {
        name: "Nord",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(46, 52, 64),
        gutter_bg: Rgb(39, 44, 54),
        gutter_fg: Rgb(97, 110, 136),
        gutter_active_fg: Rgb(136, 192, 208),
        text_fg: Rgb(216, 222, 233),
        cursor: Rgb(136, 192, 208),
        selection_bg: Rgb(67, 76, 94),
        active_line_bg: Rgb(59, 66, 82),
        indent_guide: Rgb(62, 70, 86),
        scrollbar_track: Rgb(39, 44, 54),
        scrollbar_thumb: Rgb(76, 86, 106),
        scrollbar_hover: Rgb(136, 192, 208),
        tab_bar_bg: Rgb(34, 39, 48),
        status_bg: Rgb(39, 44, 54),
        status_fg: Rgb(216, 222, 233),
        accent: Rgb(136, 192, 208),
        bracket_match_bg: Rgb(76, 86, 106),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 8. Gruvbox Dark
    EditorTheme {
        name: "Gruvbox Dark",
        syntect_theme: "base16-eighties.dark",
        bg: Rgb(40, 40, 40),
        gutter_bg: Rgb(29, 32, 33),
        gutter_fg: Rgb(124, 111, 100),
        gutter_active_fg: Rgb(254, 128, 25),
        text_fg: Rgb(235, 219, 178),
        cursor: Rgb(254, 128, 25),
        selection_bg: Rgb(80, 73, 69),
        active_line_bg: Rgb(50, 48, 47),
        indent_guide: Rgb(60, 56, 54),
        scrollbar_track: Rgb(29, 32, 33),
        scrollbar_thumb: Rgb(102, 92, 84),
        scrollbar_hover: Rgb(254, 128, 25),
        tab_bar_bg: Rgb(24, 26, 27),
        status_bg: Rgb(29, 32, 33),
        status_fg: Rgb(235, 219, 178),
        accent: Rgb(254, 128, 25),
        bracket_match_bg: Rgb(80, 73, 69),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 9. Gruvbox Light
    EditorTheme {
        name: "Gruvbox Light",
        syntect_theme: "Solarized (light)",
        bg: Rgb(251, 241, 199),
        gutter_bg: Rgb(242, 229, 188),
        gutter_fg: Rgb(146, 131, 116),
        gutter_active_fg: Rgb(175, 58, 3),
        text_fg: Rgb(60, 56, 54),
        cursor: Rgb(175, 58, 3),
        selection_bg: Rgb(213, 196, 161),
        active_line_bg: Rgb(235, 219, 178),
        indent_guide: Rgb(220, 206, 170),
        scrollbar_track: Rgb(242, 229, 188),
        scrollbar_thumb: Rgb(189, 174, 147),
        scrollbar_hover: Rgb(175, 58, 3),
        tab_bar_bg: Rgb(235, 219, 178),
        status_bg: Rgb(242, 229, 188),
        status_fg: Rgb(60, 56, 54),
        accent: Rgb(175, 58, 3),
        bracket_match_bg: Rgb(213, 196, 161),
        rainbow: DEFAULT_RAINBOW_LIGHT,
    },
    // 10. Solarized Dark
    EditorTheme {
        name: "Solarized Dark",
        syntect_theme: "Solarized (dark)",
        bg: Rgb(0, 43, 54),
        gutter_bg: Rgb(7, 54, 66),
        gutter_fg: Rgb(88, 110, 117),
        gutter_active_fg: Rgb(42, 161, 152),
        text_fg: Rgb(147, 161, 161),
        cursor: Rgb(38, 139, 210),
        selection_bg: Rgb(18, 75, 92),
        active_line_bg: Rgb(7, 54, 66),
        indent_guide: Rgb(18, 68, 82),
        scrollbar_track: Rgb(0, 35, 45),
        scrollbar_thumb: Rgb(30, 85, 100),
        scrollbar_hover: Rgb(42, 161, 152),
        tab_bar_bg: Rgb(0, 33, 42),
        status_bg: Rgb(7, 54, 66),
        status_fg: Rgb(147, 161, 161),
        accent: Rgb(38, 139, 210),
        bracket_match_bg: Rgb(22, 85, 102),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 11. Solarized Light
    EditorTheme {
        name: "Solarized Light",
        syntect_theme: "Solarized (light)",
        bg: Rgb(253, 246, 227),
        gutter_bg: Rgb(238, 232, 213),
        gutter_fg: Rgb(147, 161, 161),
        gutter_active_fg: Rgb(38, 139, 210),
        text_fg: Rgb(88, 110, 117),
        cursor: Rgb(38, 139, 210),
        selection_bg: Rgb(216, 208, 184),
        active_line_bg: Rgb(244, 237, 218),
        indent_guide: Rgb(226, 219, 198),
        scrollbar_track: Rgb(238, 232, 213),
        scrollbar_thumb: Rgb(185, 178, 158),
        scrollbar_hover: Rgb(38, 139, 210),
        tab_bar_bg: Rgb(230, 223, 202),
        status_bg: Rgb(238, 232, 213),
        status_fg: Rgb(88, 110, 117),
        accent: Rgb(38, 139, 210),
        bracket_match_bg: Rgb(215, 205, 178),
        rainbow: DEFAULT_RAINBOW_LIGHT,
    },
    // 12. GitHub Dark
    EditorTheme {
        name: "GitHub Dark",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(13, 17, 23),
        gutter_bg: Rgb(9, 13, 19),
        gutter_fg: Rgb(110, 118, 129),
        gutter_active_fg: Rgb(88, 166, 255),
        text_fg: Rgb(201, 209, 217),
        cursor: Rgb(88, 166, 255),
        selection_bg: Rgb(31, 61, 102),
        active_line_bg: Rgb(22, 27, 34),
        indent_guide: Rgb(33, 38, 45),
        scrollbar_track: Rgb(9, 13, 19),
        scrollbar_thumb: Rgb(48, 54, 61),
        scrollbar_hover: Rgb(88, 166, 255),
        tab_bar_bg: Rgb(6, 9, 15),
        status_bg: Rgb(9, 13, 19),
        status_fg: Rgb(201, 209, 217),
        accent: Rgb(88, 166, 255),
        bracket_match_bg: Rgb(48, 54, 61),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 13. GitHub Light
    EditorTheme {
        name: "GitHub Light",
        syntect_theme: "InspiredGitHub",
        bg: Rgb(255, 255, 255),
        gutter_bg: Rgb(246, 248, 250),
        gutter_fg: Rgb(140, 149, 159),
        gutter_active_fg: Rgb(9, 105, 218),
        text_fg: Rgb(31, 35, 40),
        cursor: Rgb(9, 105, 218),
        selection_bg: Rgb(218, 234, 254),
        active_line_bg: Rgb(246, 248, 250),
        indent_guide: Rgb(230, 234, 238),
        scrollbar_track: Rgb(246, 248, 250),
        scrollbar_thumb: Rgb(200, 206, 214),
        scrollbar_hover: Rgb(9, 105, 218),
        tab_bar_bg: Rgb(238, 241, 244),
        status_bg: Rgb(246, 248, 250),
        status_fg: Rgb(31, 35, 40),
        accent: Rgb(9, 105, 218),
        bracket_match_bg: Rgb(210, 228, 252),
        rainbow: DEFAULT_RAINBOW_LIGHT,
    },
    // 14. One Dark Pro
    EditorTheme {
        name: "One Dark Pro",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(40, 44, 52),
        gutter_bg: Rgb(33, 37, 43),
        gutter_fg: Rgb(92, 99, 112),
        gutter_active_fg: Rgb(97, 175, 239),
        text_fg: Rgb(171, 178, 191),
        cursor: Rgb(82, 139, 255),
        selection_bg: Rgb(62, 68, 81),
        active_line_bg: Rgb(44, 49, 60),
        indent_guide: Rgb(55, 60, 72),
        scrollbar_track: Rgb(33, 37, 43),
        scrollbar_thumb: Rgb(75, 82, 99),
        scrollbar_hover: Rgb(97, 175, 239),
        tab_bar_bg: Rgb(28, 31, 36),
        status_bg: Rgb(33, 37, 43),
        status_fg: Rgb(171, 178, 191),
        accent: Rgb(97, 175, 239),
        bracket_match_bg: Rgb(62, 68, 81),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 15. Monokai Pro
    EditorTheme {
        name: "Monokai Pro",
        syntect_theme: "base16-mocha.dark",
        bg: Rgb(39, 40, 34),
        gutter_bg: Rgb(31, 32, 27),
        gutter_fg: Rgb(117, 113, 94),
        gutter_active_fg: Rgb(166, 226, 46),
        text_fg: Rgb(248, 248, 242),
        cursor: Rgb(249, 38, 114),
        selection_bg: Rgb(73, 72, 62),
        active_line_bg: Rgb(49, 50, 42),
        indent_guide: Rgb(60, 61, 52),
        scrollbar_track: Rgb(31, 32, 27),
        scrollbar_thumb: Rgb(90, 88, 75),
        scrollbar_hover: Rgb(166, 226, 46),
        tab_bar_bg: Rgb(25, 26, 22),
        status_bg: Rgb(31, 32, 27),
        status_fg: Rgb(248, 248, 242),
        accent: Rgb(166, 226, 46),
        bracket_match_bg: Rgb(73, 72, 62),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 16. Cyberpunk Neon
    EditorTheme {
        name: "Cyberpunk Neon",
        syntect_theme: "base16-eighties.dark",
        bg: Rgb(13, 12, 29),
        gutter_bg: Rgb(9, 8, 22),
        gutter_fg: Rgb(96, 86, 148),
        gutter_active_fg: Rgb(0, 240, 255),
        text_fg: Rgb(230, 245, 255),
        cursor: Rgb(255, 0, 128),
        selection_bg: Rgb(54, 24, 92),
        active_line_bg: Rgb(22, 18, 48),
        indent_guide: Rgb(38, 30, 74),
        scrollbar_track: Rgb(9, 8, 22),
        scrollbar_thumb: Rgb(74, 42, 124),
        scrollbar_hover: Rgb(0, 240, 255),
        tab_bar_bg: Rgb(7, 6, 16),
        status_bg: Rgb(15, 12, 34),
        status_fg: Rgb(0, 240, 255),
        accent: Rgb(0, 240, 255),
        bracket_match_bg: Rgb(68, 30, 112),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 17. Matrix Emerald
    EditorTheme {
        name: "Matrix Emerald",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(11, 21, 16),
        gutter_bg: Rgb(8, 16, 12),
        gutter_fg: Rgb(62, 108, 84),
        gutter_active_fg: Rgb(16, 185, 129),
        text_fg: Rgb(209, 250, 229),
        cursor: Rgb(16, 185, 129),
        selection_bg: Rgb(20, 68, 48),
        active_line_bg: Rgb(16, 32, 24),
        indent_guide: Rgb(24, 48, 36),
        scrollbar_track: Rgb(8, 16, 12),
        scrollbar_thumb: Rgb(34, 84, 60),
        scrollbar_hover: Rgb(16, 185, 129),
        tab_bar_bg: Rgb(6, 12, 9),
        status_bg: Rgb(8, 16, 12),
        status_fg: Rgb(167, 243, 208),
        accent: Rgb(16, 185, 129),
        bracket_match_bg: Rgb(26, 78, 56),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 18. Kanagawa Wave
    EditorTheme {
        name: "Kanagawa Wave",
        syntect_theme: "base16-eighties.dark",
        bg: Rgb(31, 31, 40),
        gutter_bg: Rgb(22, 22, 29),
        gutter_fg: Rgb(84, 84, 109),
        gutter_active_fg: Rgb(230, 195, 132),
        text_fg: Rgb(220, 215, 186),
        cursor: Rgb(230, 195, 132),
        selection_bg: Rgb(45, 79, 103),
        active_line_bg: Rgb(42, 42, 55),
        indent_guide: Rgb(54, 54, 70),
        scrollbar_track: Rgb(22, 22, 29),
        scrollbar_thumb: Rgb(84, 84, 109),
        scrollbar_hover: Rgb(126, 156, 216),
        tab_bar_bg: Rgb(18, 18, 24),
        status_bg: Rgb(22, 22, 29),
        status_fg: Rgb(220, 215, 186),
        accent: Rgb(126, 156, 216),
        bracket_match_bg: Rgb(54, 54, 70),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 19. Rose Pine
    EditorTheme {
        name: "Rose Pine",
        syntect_theme: "base16-mocha.dark",
        bg: Rgb(25, 23, 36),
        gutter_bg: Rgb(31, 29, 46),
        gutter_fg: Rgb(110, 106, 134),
        gutter_active_fg: Rgb(235, 188, 186),
        text_fg: Rgb(224, 222, 244),
        cursor: Rgb(235, 111, 146),
        selection_bg: Rgb(64, 61, 82),
        active_line_bg: Rgb(38, 35, 58),
        indent_guide: Rgb(50, 46, 70),
        scrollbar_track: Rgb(31, 29, 46),
        scrollbar_thumb: Rgb(82, 79, 103),
        scrollbar_hover: Rgb(196, 167, 231),
        tab_bar_bg: Rgb(20, 18, 30),
        status_bg: Rgb(31, 29, 46),
        status_fg: Rgb(224, 222, 244),
        accent: Rgb(196, 167, 231),
        bracket_match_bg: Rgb(64, 61, 82),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 20. Rose Pine Dawn
    EditorTheme {
        name: "Rose Pine Dawn",
        syntect_theme: "Solarized (light)",
        bg: Rgb(250, 244, 237),
        gutter_bg: Rgb(242, 233, 222),
        gutter_fg: Rgb(152, 147, 165),
        gutter_active_fg: Rgb(144, 122, 169),
        text_fg: Rgb(87, 82, 121),
        cursor: Rgb(180, 99, 122),
        selection_bg: Rgb(223, 218, 217),
        active_line_bg: Rgb(244, 237, 232),
        indent_guide: Rgb(230, 222, 214),
        scrollbar_track: Rgb(242, 233, 222),
        scrollbar_thumb: Rgb(206, 202, 205),
        scrollbar_hover: Rgb(144, 122, 169),
        tab_bar_bg: Rgb(236, 226, 214),
        status_bg: Rgb(242, 233, 222),
        status_fg: Rgb(87, 82, 121),
        accent: Rgb(144, 122, 169),
        bracket_match_bg: Rgb(215, 208, 206),
        rainbow: DEFAULT_RAINBOW_LIGHT,
    },
    // 21. Nightfox
    EditorTheme {
        name: "Nightfox",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(25, 35, 48),
        gutter_bg: Rgb(19, 26, 36),
        gutter_fg: Rgb(113, 131, 155),
        gutter_active_fg: Rgb(130, 170, 255),
        text_fg: Rgb(205, 206, 207),
        cursor: Rgb(130, 170, 255),
        selection_bg: Rgb(43, 63, 92),
        active_line_bg: Rgb(33, 46, 63),
        indent_guide: Rgb(41, 57, 78),
        scrollbar_track: Rgb(19, 26, 36),
        scrollbar_thumb: Rgb(57, 80, 109),
        scrollbar_hover: Rgb(130, 170, 255),
        tab_bar_bg: Rgb(15, 21, 29),
        status_bg: Rgb(19, 26, 36),
        status_fg: Rgb(205, 206, 207),
        accent: Rgb(130, 170, 255),
        bracket_match_bg: Rgb(57, 80, 109),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 22. Ayu Mirage
    EditorTheme {
        name: "Ayu Mirage",
        syntect_theme: "base16-eighties.dark",
        bg: Rgb(31, 36, 48),
        gutter_bg: Rgb(23, 27, 36),
        gutter_fg: Rgb(112, 122, 140),
        gutter_active_fg: Rgb(255, 204, 102),
        text_fg: Rgb(204, 202, 194),
        cursor: Rgb(255, 204, 102),
        selection_bg: Rgb(52, 69, 90),
        active_line_bg: Rgb(38, 44, 58),
        indent_guide: Rgb(46, 53, 70),
        scrollbar_track: Rgb(23, 27, 36),
        scrollbar_thumb: Rgb(70, 80, 100),
        scrollbar_hover: Rgb(255, 204, 102),
        tab_bar_bg: Rgb(19, 23, 31),
        status_bg: Rgb(23, 27, 36),
        status_fg: Rgb(204, 202, 194),
        accent: Rgb(255, 204, 102),
        bracket_match_bg: Rgb(58, 72, 92),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 23. Everforest Dark
    EditorTheme {
        name: "Everforest Dark",
        syntect_theme: "base16-ocean.dark",
        bg: Rgb(45, 53, 59),
        gutter_bg: Rgb(35, 42, 46),
        gutter_fg: Rgb(122, 132, 120),
        gutter_active_fg: Rgb(167, 192, 128),
        text_fg: Rgb(211, 198, 170),
        cursor: Rgb(167, 192, 128),
        selection_bg: Rgb(71, 82, 88),
        active_line_bg: Rgb(52, 63, 68),
        indent_guide: Rgb(61, 72, 77),
        scrollbar_track: Rgb(35, 42, 46),
        scrollbar_thumb: Rgb(86, 99, 95),
        scrollbar_hover: Rgb(167, 192, 128),
        tab_bar_bg: Rgb(30, 36, 40),
        status_bg: Rgb(35, 42, 46),
        status_fg: Rgb(211, 198, 170),
        accent: Rgb(167, 192, 128),
        bracket_match_bg: Rgb(71, 82, 88),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
    // 24. Oxocarbon Dark
    EditorTheme {
        name: "Oxocarbon Dark",
        syntect_theme: "base16-mocha.dark",
        bg: Rgb(22, 22, 22),
        gutter_bg: Rgb(15, 15, 15),
        gutter_fg: Rgb(82, 82, 82),
        gutter_active_fg: Rgb(255, 126, 182),
        text_fg: Rgb(242, 244, 248),
        cursor: Rgb(255, 126, 182),
        selection_bg: Rgb(57, 57, 57),
        active_line_bg: Rgb(32, 32, 32),
        indent_guide: Rgb(42, 42, 42),
        scrollbar_track: Rgb(15, 15, 15),
        scrollbar_thumb: Rgb(72, 72, 72),
        scrollbar_hover: Rgb(66, 190, 101),
        tab_bar_bg: Rgb(11, 11, 11),
        status_bg: Rgb(15, 15, 15),
        status_fg: Rgb(242, 244, 248),
        accent: Rgb(255, 126, 182),
        bracket_match_bg: Rgb(57, 57, 57),
        rainbow: DEFAULT_RAINBOW_DARK,
    },
];
