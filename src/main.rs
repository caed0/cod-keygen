#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use eframe::egui;
use std::io::{self, Write};
use std::time::{Duration, Instant};

const TITLE: &str = "CoD Keygen";
const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const CONTROL_HEIGHT: f32 = 40.0;
const PICKER_FIELD_HEIGHT: f32 = 62.0;
const FIELD_LABEL_HEIGHT: f32 = 14.0;
const KEY_CONTENT_HEIGHT: f32 = 34.0;
const BACKGROUND: egui::Color32 = egui::Color32::from_rgb(15, 19, 25);
const SURFACE: egui::Color32 = egui::Color32::from_rgb(25, 31, 40);
const CONTROL: egui::Color32 = egui::Color32::from_rgb(19, 24, 32);
const BORDER: egui::Color32 = egui::Color32::from_rgb(46, 56, 69);
const ACCENT: egui::Color32 = egui::Color32::from_rgb(239, 153, 77);
const ACCENT_HOVER: egui::Color32 = egui::Color32::from_rgb(248, 171, 96);
const TEXT: egui::Color32 = egui::Color32::from_rgb(240, 242, 245);
const MUTED: egui::Color32 = egui::Color32::from_rgb(151, 162, 176);
const SUCCESS: egui::Color32 = egui::Color32::from_rgb(116, 207, 153);
const DANGER: egui::Color32 = egui::Color32::from_rgb(235, 133, 126);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
enum Game {
    #[default]
    Cod,
    UnitedOffensive,
    Cod2,
    ModernWarfare,
    WorldAtWar,
}

impl Game {
    const ALL: [Self; 5] = [
        Self::Cod,
        Self::UnitedOffensive,
        Self::Cod2,
        Self::ModernWarfare,
        Self::WorldAtWar,
    ];

    fn name(self) -> &'static str {
        match self {
            Self::Cod => "Call of Duty",
            Self::UnitedOffensive => "Call of Duty: United Offensive",
            Self::Cod2 => "Call of Duty 2",
            Self::ModernWarfare => "Call of Duty 4: Modern Warfare",
            Self::WorldAtWar => "Call of Duty: World at War",
        }
    }

    fn title_name(self) -> &'static str {
        match self {
            Self::Cod => "CoD",
            Self::UnitedOffensive => "CoD: UO",
            Self::Cod2 => "CoD 2",
            Self::ModernWarfare => "CoD 4: MW",
            Self::WorldAtWar => "CoD: WaW",
        }
    }

    fn versions(self) -> &'static [&'static str] {
        match self {
            Self::Cod => &["1.1", "1.2", "1.3", "1.4", "1.5"],
            Self::UnitedOffensive => &["1.41", "1.51"],
            Self::Cod2 => &["1.0", "1.01", "1.2", "1.3"],
            Self::ModernWarfare => &["1.0", "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7"],
            Self::WorldAtWar => &["1.0", "1.1", "1.2", "1.3", "1.4", "1.5", "1.6", "1.7"],
        }
    }

    fn icon_bytes(self) -> &'static [u8] {
        match self {
            Self::Cod => include_bytes!("../assets/cod.png"),
            Self::UnitedOffensive => include_bytes!("../assets/uo.png"),
            Self::Cod2 => include_bytes!("../assets/cod2.png"),
            Self::ModernWarfare => include_bytes!("../assets/cod4.png"),
            Self::WorldAtWar => include_bytes!("../assets/waw.png"),
        }
    }

    fn cli_id(self) -> &'static str {
        match self {
            Self::Cod => "cod",
            Self::UnitedOffensive => "uo",
            Self::Cod2 => "cod2",
            Self::ModernWarfare => "cod4",
            Self::WorldAtWar => "waw",
        }
    }

    fn alphabet(self) -> &'static [u8; 16] {
        match self {
            Self::Cod => b"2348DEGHKPSTUWXY",
            Self::UnitedOffensive => b"347BDGHJKNRTUWXZ",
            Self::Cod2 => b"3567AEGHJLPQUWXZ",
            Self::ModernWarfare => b"248DEGJLMPQSTUWY",
            Self::WorldAtWar => b"12578CDEHLMPTUWX",
        }
    }

    fn min_crc(self) -> u16 {
        // The original game's 1.3 and 1.4 patch installers reject leading zeroes.
        if self == Self::Cod {
            0x1000
        } else {
            0
        }
    }
}

fn parse_game(value: &str) -> Option<Game> {
    let normalized: String = value
        .chars()
        .filter(|character| character.is_ascii_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect();

    match normalized.as_str() {
        "cod" | "iw1" | "callofduty" => Some(Game::Cod),
        "uo" | "iw1e" | "coduo" | "unitedoffensive" | "callofdutyunitedoffensive" => {
            Some(Game::UnitedOffensive)
        }
        "cod2" | "iw2" | "callofduty2" => Some(Game::Cod2),
        "cod4" | "iw3" | "modernwarfare" | "callofduty4modernwarfare" => Some(Game::ModernWarfare),
        "waw" | "t4" | "codwaw" | "worldatwar" | "callofdutyworldatwar" => Some(Game::WorldAtWar),
        _ => None,
    }
}

enum CliCommand {
    Help,
    ListGames,
    ListVersions(Game),
    Generate { game: Game, version: &'static str },
}

fn parse_cli_args(args: &[String]) -> Result<CliCommand, String> {
    let mut game = None;
    let mut version = None;
    let mut list_games = false;
    let mut list_versions = false;
    let mut show_help = false;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--help" | "-h" => show_help = true,
            "--list-games" => list_games = true,
            "--list-versions" | "--list-version" => list_versions = true,
            "--game" | "-g" => {
                index += 1;
                let value = args
                    .get(index)
                    .ok_or_else(|| "Missing game name after --game.".to_owned())?;
                game = Some(
                    parse_game(value)
                        .ok_or_else(|| format!("Unknown game '{value}'. Use --list-games."))?,
                );
            }
            "--version" | "-V" => {
                index += 1;
                version = Some(
                    args.get(index)
                        .ok_or_else(|| "Missing version after --version.".to_owned())?
                        .as_str(),
                );
            }
            option if option.starts_with("--game=") => {
                let value = &option["--game=".len()..];
                game = Some(
                    parse_game(value)
                        .ok_or_else(|| format!("Unknown game '{value}'. Use --list-games."))?,
                );
            }
            option if option.starts_with("--version=") => {
                version = Some(&option["--version=".len()..]);
            }
            option => return Err(format!("Unknown option '{option}'. Use --help.")),
        }
        index += 1;
    }

    if show_help {
        return Ok(CliCommand::Help);
    }
    if list_games {
        if game.is_some() || list_versions || version.is_some() {
            return Err("--list-games cannot be combined with game or version options.".to_owned());
        }
        return Ok(CliCommand::ListGames);
    }
    let game = game.ok_or_else(|| {
        if list_versions {
            "Choose a game with --game <name> to list its versions.".to_owned()
        } else {
            "Choose a game with --game <name>. Use --list-games to see options.".to_owned()
        }
    })?;
    if list_versions {
        if version.is_some() {
            return Err("--list-versions cannot be combined with --version.".to_owned());
        }
        return Ok(CliCommand::ListVersions(game));
    }

    let version = match version {
        Some(value) => game
            .versions()
            .iter()
            .copied()
            .find(|supported| *supported == value)
            .ok_or_else(|| {
                format!(
                    "Unknown version '{value}' for {}. Use --list-versions --game {}.",
                    game.name(),
                    game.cli_id()
                )
            })?,
        None => game.versions()[0],
    };
    Ok(CliCommand::Generate { game, version })
}

fn execute_cli(args: &[String], output: &mut impl Write) -> Result<(), String> {
    match parse_cli_args(args)? {
        CliCommand::Help => writeln!(
            output,
            "CoD Keygen\n\
                 Generate a key in the command line.\n\n\
                 Usage:\n\
                   cod-keygen --game <name> [--version <version>]\n\
                   cod-keygen --list-versions --game <name>\n\
                   cod-keygen --list-games\n\
                   cod-keygen --help\n\n\
                 Options:\n\
                   -g, --game <name>  Game short name or game ID\n\
                   -V, --version <version>  Supported patch version (defaults to first)\n\
                       --list-versions      List versions (requires --game)\n\
                       --list-games         List supported games\n\
                   -h, --help               Show this help"
        )
        .map_err(|error| format!("Could not write help text: {error}")),
        CliCommand::ListGames => {
            for game in Game::ALL {
                writeln!(
                    output,
                    "{}\t{}\t{}",
                    game.cli_id(),
                    game.name(),
                    game_id(game)
                )
                .map_err(|error| format!("Could not list games: {error}"))?;
            }
            Ok(())
        }
        CliCommand::ListVersions(game) => {
            for version in game.versions() {
                writeln!(output, "{version}").map_err(|error| {
                    format!("Could not list versions for {}: {error}", game.name())
                })?;
            }
            Ok(())
        }
        CliCommand::Generate {
            game,
            version: _version,
        } => {
            let key = generate_key_with(game, getrandom::fill)
                .map_err(|error| format!("Could not generate a key: {error}"))?;
            writeln!(output, "{key}").map_err(|error| format!("Could not write key: {error}"))
        }
    }
}

fn game_id(game: Game) -> &'static str {
    match game {
        Game::Cod => "IW1",
        Game::UnitedOffensive => "IW1E",
        Game::Cod2 => "IW2",
        Game::ModernWarfare => "IW3",
        Game::WorldAtWar => "T4",
    }
}

fn crc16(bytes: &[u8]) -> u16 {
    let mut crc = 0u16;
    for &byte in bytes {
        crc ^= u16::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xA001
            } else {
                crc >> 1
            };
        }
    }
    crc
}

fn generate_key_with<E>(
    game: Game,
    mut fill_random: impl FnMut(&mut [u8]) -> Result<(), E>,
) -> Result<String, E> {
    loop {
        let mut bytes = [0u8; 16];
        fill_random(&mut bytes)?;
        let mut body = [0u8; 16];
        for (symbol, random) in body.iter_mut().zip(bytes) {
            *symbol = game.alphabet()[usize::from(random & 15)];
        }
        let crc = crc16(&body);
        if crc >= game.min_crc() {
            return Ok(format!(
                "{}-{}-{}-{}-{crc:04X}",
                std::str::from_utf8(&body[0..4]).expect("game alphabet is ASCII"),
                std::str::from_utf8(&body[4..8]).expect("game alphabet is ASCII"),
                std::str::from_utf8(&body[8..12]).expect("game alphabet is ASCII"),
                std::str::from_utf8(&body[12..16]).expect("game alphabet is ASCII"),
            ));
        }
    }
}

struct App {
    game: Game,
    version: String,
    key: String,
    status: String,
    status_expires_at: Option<Instant>,
    clipboard: Option<arboard::Clipboard>,
    game_dropdown_open: bool,
    version_dropdown_open: bool,
    game_icon: Option<(Game, egui::TextureHandle)>,
    game_icon_error: Option<(Game, String)>,
}

impl Default for App {
    fn default() -> Self {
        Self {
            game: Game::default(),
            version: "1.1".to_owned(),
            key: String::new(),
            status: String::new(),
            status_expires_at: None,
            clipboard: None,
            game_dropdown_open: false,
            version_dropdown_open: false,
            game_icon: None,
            game_icon_error: None,
        }
    }
}

impl App {
    fn ensure_game_icon(&mut self, ctx: &egui::Context) {
        if self
            .game_icon
            .as_ref()
            .is_some_and(|(game, _)| *game == self.game)
            || self
                .game_icon_error
                .as_ref()
                .is_some_and(|(game, _)| *game == self.game)
        {
            return;
        }

        match load_game_icon(ctx, self.game) {
            Ok(icon) => {
                self.game_icon = Some((self.game, icon));
                self.game_icon_error = None;
            }
            Err(error) => {
                let message = format!("Could not load game icon: {error}");
                self.game_icon_error = Some((self.game, message.clone()));
                self.status = message;
                self.status_expires_at = None;
            }
        }
    }

    fn status_repaint_delay(&mut self, now: Instant) -> Option<Duration> {
        let expires_at = self.status_expires_at?;
        if now >= expires_at {
            self.status.clear();
            self.status_expires_at = None;
            None
        } else {
            Some(expires_at - now)
        }
    }

    fn select_game(&mut self, game: Game) {
        if self.game != game {
            if !game.versions().contains(&self.version.as_str()) {
                self.version = game.versions()[0].to_owned();
            }
            self.game = game;
            self.key.clear();
            self.game_icon = None;
            self.game_icon_error = None;
            self.status.clear();
            self.status_expires_at = None;
        }
        self.game_dropdown_open = false;
        self.version_dropdown_open = false;
    }

    fn select_version(&mut self, version: &str) {
        if self.game.versions().contains(&version) {
            self.version = version.to_owned();
            self.version_dropdown_open = false;
        }
    }

    fn clear(&mut self) {
        self.key.clear();
        self.status.clear();
        self.status_expires_at = None;
    }

    fn generate(&mut self) {
        match generate_key_with(self.game, getrandom::fill) {
            Ok(key) => {
                self.key = key;
                self.status.clear();
                self.status_expires_at = None;
            }
            Err(error) => {
                self.key.clear();
                self.status = format!("Could not generate a key: {error}");
                self.status_expires_at = None;
            }
        }
    }

    fn copy(&mut self) {
        let result = (|| {
            if self.clipboard.is_none() {
                self.clipboard = Some(arboard::Clipboard::new()?);
            }
            self.clipboard
                .as_mut()
                .expect("clipboard was initialized")
                .set_text(&self.key)
        })();
        let copied = result.is_ok();
        self.status = match result {
            Ok(()) => "Copied to clipboard.".to_owned(),
            Err(error) => format!("Could not copy to clipboard: {error}"),
        };
        self.status_expires_at = copied.then(|| Instant::now() + Duration::from_secs(3));
    }
}

fn picker_button(
    ui: &mut egui::Ui,
    text: &str,
    width: f32,
    id: egui::Id,
    expanded: bool,
) -> egui::Response {
    let (widget_id, rect) = ui.allocate_space(egui::vec2(width, CONTROL_HEIGHT));
    let fill = if ui.rect_contains_pointer(rect) {
        SURFACE
    } else {
        CONTROL
    };
    ui.painter()
        .rect_filled(rect, egui::CornerRadius::same(9), fill);
    ui.painter().rect_stroke(
        rect,
        egui::CornerRadius::same(9),
        egui::Stroke::new(1.0_f32, BORDER),
        egui::StrokeKind::Inside,
    );

    let text_rect = egui::Rect::from_min_max(
        rect.min + egui::vec2(11.0, 0.0),
        rect.max - egui::vec2(27.0, 0.0),
    );
    ui.put(
        text_rect,
        egui::Label::new(egui::RichText::new(text).size(13.0).color(TEXT))
            .halign(egui::Align::LEFT)
            .truncate(),
    );

    let arrow_center = egui::pos2(rect.right() - 15.0, rect.center().y);
    let direction = if expanded { -1.0 } else { 1.0 };
    ui.painter().line_segment(
        [
            arrow_center + egui::vec2(-4.0, -2.0 * direction),
            arrow_center,
        ],
        egui::Stroke::new(1.5_f32, MUTED),
    );
    ui.painter().line_segment(
        [
            arrow_center,
            arrow_center + egui::vec2(4.0, -2.0 * direction),
        ],
        egui::Stroke::new(1.5_f32, MUTED),
    );

    ui.interact(rect, widget_id.with(id), egui::Sense::click())
}

fn picker_field(
    ui: &mut egui::Ui,
    label: &str,
    text: &str,
    width: f32,
    id: egui::Id,
    expanded: bool,
) -> egui::Response {
    ui.allocate_ui_with_layout(
        egui::vec2(width, PICKER_FIELD_HEIGHT),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_height(PICKER_FIELD_HEIGHT);
            field_label(ui, label, width);
            ui.add_space(6.0);
            picker_button(ui, text, width, id, expanded)
        },
    )
    .inner
}

fn field_label(ui: &mut egui::Ui, text: &str, width: f32) {
    ui.allocate_ui_with_layout(
        egui::vec2(width, FIELD_LABEL_HEIGHT),
        egui::Layout::top_down(egui::Align::Min),
        |ui| {
            ui.set_min_width(width);
            ui.set_min_height(FIELD_LABEL_HEIGHT);
            ui.label(egui::RichText::new(text).size(11.0).strong().color(MUTED));
        },
    );
}

fn show_dropdown<T: Copy + PartialEq>(
    ctx: &egui::Context,
    id: egui::Id,
    anchor: egui::Rect,
    options: &[(T, &str)],
    selected: T,
) -> (Option<T>, bool) {
    let mut selection = None;
    let area = egui::Area::new(id)
        .order(egui::Order::Foreground)
        .fixed_pos(egui::pos2(anchor.left(), anchor.bottom() + 6.0))
        .constrain(true)
        .show(ctx, |ui| {
            egui::Frame::new()
                .fill(SURFACE)
                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                .corner_radius(egui::CornerRadius::same(10))
                .inner_margin(egui::Margin::same(5))
                .show(ui, |ui| {
                    ui.set_width((anchor.width() - 12.0).max(60.0));
                    egui::ScrollArea::vertical()
                        .max_height(160.0)
                        .auto_shrink([false, false])
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 2.0;
                            for (value, label) in options {
                                let is_selected = *value == selected;
                                let (widget_id, rect) =
                                    ui.allocate_space(egui::vec2(ui.available_width(), 36.0));
                                let fill = if is_selected {
                                    egui::Color32::from_rgb(57, 42, 33)
                                } else if ui.rect_contains_pointer(rect) {
                                    CONTROL
                                } else {
                                    SURFACE
                                };
                                let text_color = if is_selected { ACCENT } else { TEXT };
                                ui.painter()
                                    .rect_filled(rect, egui::CornerRadius::same(6), fill);
                                ui.put(
                                    rect.shrink2(egui::vec2(10.0, 0.0)),
                                    egui::Label::new(
                                        egui::RichText::new(*label).size(12.0).color(text_color),
                                    )
                                    .halign(egui::Align::LEFT)
                                    .truncate(),
                                );
                                if ui.interact(rect, widget_id, egui::Sense::click()).clicked() {
                                    selection = Some(*value);
                                }
                            }
                        });
                });
        });
    let popup_rect = area.response.rect;
    let close = ctx.input(|input| {
        input.key_pressed(egui::Key::Escape)
            || input.pointer.any_click()
                && input.pointer.interact_pos().is_some_and(|position| {
                    !popup_rect.contains(position) && !anchor.contains(position)
                })
    });
    (selection, close)
}

fn load_game_icon(
    ctx: &egui::Context,
    game: Game,
) -> Result<egui::TextureHandle, image::ImageError> {
    let decoded = image::load_from_memory(game.icon_bytes())?.to_rgba8();
    let image = egui::ColorImage::from_rgba_unmultiplied(
        [decoded.width() as usize, decoded.height() as usize],
        decoded.as_raw(),
    );
    Ok(ctx.load_texture(
        format!("game-icon-{}", game_id(game)),
        image,
        egui::TextureOptions::LINEAR,
    ))
}

fn window_control(ui: &mut egui::Ui, close: bool) -> bool {
    let (rect, response) = ui.allocate_exact_size(egui::vec2(26.0, 26.0), egui::Sense::click());
    if response.hovered() {
        let fill = if close {
            egui::Color32::from_rgb(182, 54, 54)
        } else {
            CONTROL
        };
        ui.painter()
            .rect_filled(rect, egui::CornerRadius::same(6), fill);
    }

    let color = if close && response.hovered() {
        TEXT
    } else {
        MUTED
    };
    let center = rect.center();
    if close {
        let half = 4.0;
        ui.painter().line_segment(
            [
                center + egui::vec2(-half, -half),
                center + egui::vec2(half, half),
            ],
            egui::Stroke::new(1.5_f32, color),
        );
        ui.painter().line_segment(
            [
                center + egui::vec2(half, -half),
                center + egui::vec2(-half, half),
            ],
            egui::Stroke::new(1.5_f32, color),
        );
    } else {
        ui.painter().line_segment(
            [
                center + egui::vec2(-5.0, 2.0),
                center + egui::vec2(5.0, 2.0),
            ],
            egui::Stroke::new(1.5_f32, color),
        );
    }

    response
        .on_hover_text(if close { "Close" } else { "Minimize" })
        .clicked()
}

fn start_window_drag(ctx: &egui::Context, response: &egui::Response) {
    let primary_pressed =
        ctx.input(|input| input.pointer.button_pressed(egui::PointerButton::Primary));
    if response.drag_started() || (primary_pressed && response.is_pointer_button_down_on()) {
        ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
    }
}

fn copy_control(ui: &mut egui::Ui, rect: egui::Rect, enabled: bool) -> bool {
    let sense = if enabled {
        egui::Sense::click()
    } else {
        egui::Sense::hover()
    };
    let response = ui.interact(rect, ui.make_persistent_id("copy-key"), sense);
    let color = if !enabled {
        MUTED.gamma_multiply(0.45)
    } else if response.hovered() {
        ACCENT
    } else {
        MUTED
    };
    for (offset, size) in [
        (egui::vec2(13.0, 9.0), egui::vec2(12.0, 14.0)),
        (egui::vec2(9.0, 12.0), egui::vec2(12.0, 14.0)),
    ] {
        let paper = egui::Rect::from_min_size(rect.min + offset, size);
        ui.painter()
            .rect_filled(paper, egui::CornerRadius::same(2), CONTROL);
        ui.painter().rect_stroke(
            paper,
            egui::CornerRadius::same(2),
            egui::Stroke::new(1.5_f32, color),
            egui::StrokeKind::Inside,
        );
    }

    response.on_hover_text("Copy key").clicked()
}

fn configure_style(ctx: &egui::Context) {
    let mut style = egui::Style::default();
    style.spacing.item_spacing = egui::vec2(10.0, 6.0);
    style.spacing.button_padding = egui::vec2(14.0, 9.0);
    style.spacing.interact_size.y = CONTROL_HEIGHT;
    style.visuals = egui::Visuals::dark();
    style.visuals.panel_fill = BACKGROUND;
    style.visuals.window_fill = BACKGROUND;
    style.visuals.override_text_color = Some(TEXT);
    style.visuals.weak_text_color = Some(MUTED);
    style.visuals.extreme_bg_color = CONTROL;
    style.visuals.text_edit_bg_color = Some(CONTROL);
    style.visuals.selection.bg_fill = egui::Color32::from_rgb(57, 42, 33);
    style.visuals.selection.stroke = egui::Stroke::new(1.0_f32, ACCENT);
    style.visuals.window_corner_radius = egui::CornerRadius::same(12);
    style.visuals.window_stroke = egui::Stroke::new(1.0_f32, BORDER);

    for (widget, fill, foreground) in [
        (&mut style.visuals.widgets.noninteractive, BACKGROUND, TEXT),
        (&mut style.visuals.widgets.inactive, CONTROL, TEXT),
        (&mut style.visuals.widgets.hovered, SURFACE, ACCENT_HOVER),
        (&mut style.visuals.widgets.active, SURFACE, ACCENT),
        (&mut style.visuals.widgets.open, SURFACE, ACCENT),
    ] {
        widget.bg_fill = fill;
        widget.weak_bg_fill = fill;
        widget.bg_stroke = egui::Stroke::new(1.0_f32, BORDER);
        widget.fg_stroke = egui::Stroke::new(1.0_f32, foreground);
        widget.corner_radius = egui::CornerRadius::same(8);
    }

    ctx.set_style(style);
}

impl eframe::App for App {
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Color32::TRANSPARENT.to_normalized_gamma_f32()
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if let Some(delay) = self.status_repaint_delay(Instant::now()) {
            ctx.request_repaint_after(delay);
        }

        self.ensure_game_icon(ctx);
        let selected_game = self.game;
        let selected_version = self.version.clone();
        let key = self.key.clone();
        let status = self.status.clone();
        let game_icon = self
            .game_icon
            .as_ref()
            .filter(|(game, _)| *game == selected_game)
            .map(|(_, texture)| texture.clone());
        let mut game_anchor = None;
        let mut version_anchor = None;

        egui::CentralPanel::default()
            .frame(
                egui::Frame::new()
                    .fill(SURFACE)
                    .stroke(egui::Stroke::new(1.0_f32, BORDER))
                    .corner_radius(egui::CornerRadius::same(14))
                    .inner_margin(egui::Margin {
                        left: 22,
                        right: 22,
                        top: 0,
                        bottom: 22,
                    }),
            )
            .show(ctx, |ui| {
                ui.with_layout(egui::Layout::top_down(egui::Align::Center), |ui| {
                    egui::Frame::new()
                        .inner_margin(egui::Margin::ZERO)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            ui.spacing_mut().item_spacing.y = 0.0;
                            let top_drag_response = ui.allocate_response(
                                egui::vec2(ui.available_width(), 22.0),
                                egui::Sense::click_and_drag(),
                            );
                            start_window_drag(ctx, &top_drag_response);
                            let header = ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                if let Some(icon) = &game_icon {
                                    let icon_response = ui.add(
                                        egui::Image::from_texture(icon)
                                            .fit_to_exact_size(egui::vec2(34.0, 34.0)),
                                    );
                                    start_window_drag(
                                        ctx,
                                        &icon_response.interact(egui::Sense::click_and_drag()),
                                    );
                                    ui.add_space(12.0);
                                }
                                let title = ui.vertical(|ui| {
                                    ui.spacing_mut().item_spacing.y = 4.0;
                                    ui.label(
                                        egui::RichText::new(format!(
                                            "{} {} Keygen",
                                            selected_game.title_name(),
                                            selected_version
                                        ))
                                        .size(17.0)
                                        .strong()
                                        .color(TEXT),
                                    );
                                    ui.label(
                                        egui::RichText::new("Generate a valid key for your game")
                                            .size(12.0)
                                            .color(MUTED),
                                    );
                                });
                                start_window_drag(
                                    ctx,
                                    &title.response.interact(egui::Sense::click_and_drag()),
                                );

                                let drag_width = (ui.available_width() - 62.0).max(0.0);
                                let drag_response = ui.allocate_response(
                                    egui::vec2(drag_width, CONTROL_HEIGHT),
                                    egui::Sense::click_and_drag(),
                                );
                                start_window_drag(ctx, &drag_response);
                                ui.add_space(6.0);
                                if window_control(ui, false) {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                                }
                                ui.add_space(4.0);
                                if window_control(ui, true) {
                                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                                }
                            });
                            let drag_rect = egui::Rect::from_min_max(
                                header.response.rect.min,
                                egui::pos2(
                                    (header.response.rect.right() - 62.0)
                                        .max(header.response.rect.left()),
                                    header.response.rect.bottom(),
                                ),
                            );
                            let drag_response = ui.interact(
                                drag_rect,
                                ui.make_persistent_id("window-titlebar-drag"),
                                egui::Sense::click_and_drag(),
                            );
                            start_window_drag(ctx, &drag_response);

                            ui.add_space(12.0);
                            let fields_width = ui.available_width();
                            let game_width = (fields_width - 10.0) * (2.0 / 3.0);
                            let version_width = fields_width - game_width - 10.0;
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                let response = picker_field(
                                    ui,
                                    "Game",
                                    selected_game.name(),
                                    game_width,
                                    egui::Id::new("game-picker"),
                                    self.game_dropdown_open,
                                );
                                if response.clicked() {
                                    self.game_dropdown_open = !self.game_dropdown_open;
                                    self.version_dropdown_open = false;
                                }
                                if self.game_dropdown_open {
                                    game_anchor = Some(response.rect);
                                }
                                ui.add_space(10.0);
                                let response = picker_field(
                                    ui,
                                    "Version",
                                    &selected_version,
                                    version_width,
                                    egui::Id::new("version-picker"),
                                    self.version_dropdown_open,
                                );
                                if response.clicked() {
                                    self.version_dropdown_open = !self.version_dropdown_open;
                                    self.game_dropdown_open = false;
                                }
                                if self.version_dropdown_open {
                                    version_anchor = Some(response.rect);
                                }
                            });

                            ui.add_space(10.0);
                            let key_label_width = ui.available_width();
                            field_label(ui, "Key", key_label_width);
                            ui.add_space(6.0);
                            egui::Frame::new()
                                .fill(CONTROL)
                                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                                .corner_radius(egui::CornerRadius::same(9))
                                .inner_margin(egui::Margin::symmetric(7, 2))
                                .show(ui, |ui| {
                                    ui.set_min_height(KEY_CONTENT_HEIGHT);
                                    let row_width = ui.available_width();
                                    ui.allocate_ui_with_layout(
                                        egui::vec2(row_width, KEY_CONTENT_HEIGHT),
                                        egui::Layout::left_to_right(egui::Align::Center),
                                        |ui| {
                                            ui.spacing_mut().item_spacing.x = 2.0;
                                            let block_width =
                                                (row_width - 32.0 - 4.0 * 8.0 - 9.0 * 2.0) / 5.0;
                                            let parts: Vec<_> = if key.is_empty() {
                                                vec!["····"; 5]
                                            } else {
                                                key.split('-').collect()
                                            };
                                            for (index, part) in parts.iter().enumerate() {
                                                ui.add_sized(
                                                    [block_width, KEY_CONTENT_HEIGHT],
                                                    egui::Label::new(
                                                        egui::RichText::new(*part)
                                                            .font(egui::FontId::monospace(12.0))
                                                            .color(if key.is_empty() {
                                                                MUTED
                                                            } else {
                                                                TEXT
                                                            }),
                                                    )
                                                    .halign(egui::Align::Center)
                                                    .truncate(),
                                                );
                                                if index < 4 {
                                                    ui.add_sized(
                                                        [8.0, KEY_CONTENT_HEIGHT],
                                                        egui::Label::new(
                                                            egui::RichText::new("–")
                                                                .size(11.0)
                                                                .color(MUTED),
                                                        )
                                                        .halign(egui::Align::Center),
                                                    );
                                                }
                                            }
                                            let (copy_rect, _) = ui.allocate_exact_size(
                                                egui::vec2(32.0, KEY_CONTENT_HEIGHT),
                                                egui::Sense::hover(),
                                            );
                                            if copy_control(ui, copy_rect, !key.is_empty()) {
                                                self.copy();
                                            }
                                        },
                                    );
                                });

                            ui.add_space(10.0);
                            let actions_width = ui.available_width();
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing.x = 0.0;
                                let generate = egui::Button::new(
                                    egui::RichText::new("Generate")
                                        .size(14.0)
                                        .strong()
                                        .color(egui::Color32::from_rgb(31, 25, 21)),
                                )
                                .fill(ACCENT)
                                .stroke(egui::Stroke::NONE)
                                .corner_radius(egui::CornerRadius::same(9));
                                if ui
                                    .add_sized([actions_width - 94.0, CONTROL_HEIGHT], generate)
                                    .clicked()
                                {
                                    self.generate();
                                }
                                ui.add_space(10.0);
                                let clear = egui::Button::new(
                                    egui::RichText::new("Clear").size(14.0).color(TEXT),
                                )
                                .fill(CONTROL)
                                .stroke(egui::Stroke::new(1.0_f32, BORDER))
                                .corner_radius(egui::CornerRadius::same(9));
                                if ui.add_sized([84.0, CONTROL_HEIGHT], clear).clicked() {
                                    self.clear();
                                }
                            });

                            ui.add_space(4.0);
                            let (status_color, status_text) = if status.is_empty() {
                                (MUTED, "")
                            } else if status.starts_with("Could not") {
                                (DANGER, status.as_str())
                            } else {
                                (SUCCESS, status.as_str())
                            };
                            ui.add_sized(
                                [ui.available_width(), 16.0],
                                egui::Label::new(
                                    egui::RichText::new(status_text)
                                        .size(11.0)
                                        .color(status_color),
                                )
                                .halign(egui::Align::Center)
                                .truncate(),
                            );
                            ui.add_space(2.0);
                            ui.add_sized(
                                [ui.available_width(), 16.0],
                                egui::Label::new(
                                    egui::RichText::new(format!("v{APP_VERSION}"))
                                        .size(11.0)
                                        .color(MUTED),
                                )
                                .halign(egui::Align::Center),
                            );
                        });
                });
            });

        if self.game_dropdown_open {
            if let Some(anchor) = game_anchor {
                let options: Vec<_> = Game::ALL.map(|game| (game, game.name())).into();
                let (selection, close) = show_dropdown(
                    ctx,
                    egui::Id::new("game-dropdown"),
                    anchor,
                    &options,
                    self.game,
                );
                if let Some(game) = selection {
                    self.select_game(game);
                } else if close {
                    self.game_dropdown_open = false;
                }
            }
        }

        if self.version_dropdown_open {
            if let Some(anchor) = version_anchor {
                let options: Vec<_> = self
                    .game
                    .versions()
                    .iter()
                    .copied()
                    .map(|version| (version, version))
                    .collect();
                let (selection, close) = show_dropdown(
                    ctx,
                    egui::Id::new("version-dropdown"),
                    anchor,
                    &options,
                    selected_version.as_str(),
                );
                if let Some(version) = selection {
                    self.select_version(version);
                } else if close {
                    self.version_dropdown_open = false;
                }
            }
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        if let Err(error) = run_gui() {
            eprintln!("Could not start the GUI: {error}");
            std::process::exit(1);
        }
        return;
    }

    #[cfg(windows)]
    if let Err(error) = attach_parent_console() {
        eprintln!("Could not attach to the command prompt: {error}");
        std::process::exit(1);
    }

    if let Err(error) = execute_cli(&args, &mut io::stdout()) {
        eprintln!("{error}");
        std::process::exit(2);
    }
}

#[cfg(windows)]
fn attach_parent_console() -> io::Result<()> {
    const ATTACH_PARENT_PROCESS: u32 = u32::MAX;
    const ERROR_ACCESS_DENIED: i32 = 5;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn AttachConsole(process_id: u32) -> i32;
    }

    // ERROR_ACCESS_DENIED means the process already has a console attached.
    if unsafe { AttachConsole(ATTACH_PARENT_PROCESS) } != 0 {
        return Ok(());
    }
    let error = io::Error::last_os_error();
    if error.raw_os_error() == Some(ERROR_ACCESS_DENIED) {
        Ok(())
    } else {
        Err(error)
    }
}

fn run_gui() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([390.0, 318.0])
            .with_min_inner_size([390.0, 318.0])
            .with_resizable(false)
            .with_decorations(false)
            .with_transparent(true),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|creation_context| {
            configure_style(&creation_context.egui_ctx);
            Ok(Box::<App>::default())
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crc_matches_reference_vectors() {
        assert_eq!(crc16(b"123456789"), 0xBB3D);
        assert_eq!(crc16(b"ELWWAP3W5L7WJEEU"), 0x2E3E);
    }

    #[test]
    fn frameless_window_uses_a_transparent_clear_color() {
        let clear_color =
            <App as eframe::App>::clear_color(&App::default(), &egui::Visuals::dark());
        assert_eq!(clear_color[3], 0.0);
    }

    #[test]
    fn generated_keys_match_each_games_format() {
        for game in Game::ALL {
            for _ in 0..128 {
                let key = generate_key_with(game, getrandom::fill).unwrap();
                let parts: Vec<_> = key.split('-').collect();
                assert_eq!(parts.len(), 5);
                assert!(parts.iter().all(|part| part.len() == 4));
                let body = parts[..4].join("");
                assert!(body.bytes().all(|b| game.alphabet().contains(&b)));
                let crc = u16::from_str_radix(parts[4], 16).unwrap();
                assert_eq!(crc, crc16(body.as_bytes()));
                assert!(crc >= game.min_crc());
                assert_eq!(parts[4], format!("{crc:04X}"));
            }
        }
    }

    #[test]
    fn original_game_retries_low_checksums() {
        let mut calls = 0;
        let key = generate_key_with(Game::Cod, |bytes| {
            calls += 1;
            if calls == 1 {
                // 2X3X3TDH2PEPEP2D has checksum 0x0C78.
                bytes.copy_from_slice(&[0, 14, 1, 14, 1, 11, 4, 7, 0, 9, 5, 9, 5, 9, 0, 4]);
            } else {
                bytes.fill(0);
            }
            Ok::<_, ()>(())
        })
        .unwrap();
        assert_eq!(calls, 2);
        assert_eq!(&key[..19], "2222-2222-2222-2222");
    }

    #[test]
    fn random_failures_are_reported() {
        let result = generate_key_with(Game::Cod2, |_| Err("random source unavailable"));
        assert_eq!(result, Err("random source unavailable"));
    }

    #[test]
    fn changing_games_clears_the_old_key() {
        let mut app = App {
            key: "old key".to_owned(),
            status: "old status".to_owned(),
            ..Default::default()
        };
        app.select_game(Game::Cod);
        assert_eq!(app.key, "old key");
        app.select_game(Game::Cod2);
        assert!(app.key.is_empty());
        assert!(app.status.is_empty());
        assert_eq!(app.status_expires_at, None);
        assert_eq!(app.version, "1.0");
    }

    #[test]
    fn clearing_a_key_does_not_set_a_status_message() {
        let mut app = App {
            key: "ABCD-EFGH-JKLM-NPQR-1234".to_owned(),
            status: "Copied to clipboard.".to_owned(),
            status_expires_at: Some(Instant::now() + Duration::from_secs(3)),
            ..Default::default()
        };

        app.clear();

        assert!(app.key.is_empty());
        assert!(app.status.is_empty());
        assert_eq!(app.status_expires_at, None);
    }

    #[test]
    fn game_change_preserves_supported_version_or_uses_first_version() {
        let mut app = App {
            version: "1.2".to_owned(),
            ..Default::default()
        };
        app.select_game(Game::Cod2);
        assert_eq!(app.version, "1.2");
        app.select_game(Game::UnitedOffensive);
        assert_eq!(app.version, "1.41");
    }

    #[test]
    fn version_change_keeps_the_current_key() {
        let mut app = App {
            key: "ABCD-EFGH-JKLM-NPQR-1234".to_owned(),
            ..Default::default()
        };
        app.select_version("1.5");
        assert_eq!(app.version, "1.5");
        assert_eq!(app.key, "ABCD-EFGH-JKLM-NPQR-1234");
        app.select_version("9.9");
        assert_eq!(app.version, "1.5");
    }

    #[test]
    fn embedded_game_icons_are_valid_32_pixel_pngs() {
        for game in Game::ALL {
            let icon = image::load_from_memory(game.icon_bytes()).unwrap();
            assert_eq!((icon.width(), icon.height()), (32, 32));
        }
    }

    #[test]
    fn copied_status_expires_and_restores_the_default_heading() {
        let now = Instant::now();
        let mut app = App {
            status: "Copied to clipboard.".to_owned(),
            status_expires_at: Some(now + Duration::from_secs(3)),
            ..Default::default()
        };

        assert_eq!(
            app.status_repaint_delay(now + Duration::from_secs(2)),
            Some(Duration::from_secs(1))
        );
        assert_eq!(app.status, "Copied to clipboard.");

        assert_eq!(app.status_repaint_delay(now + Duration::from_secs(3)), None);
        assert!(app.status.is_empty());
        assert_eq!(app.status_expires_at, None);
    }

    #[test]
    fn cli_accepts_game_aliases_and_ids() {
        for (name, expected) in [
            ("cod", Game::Cod),
            ("IW1", Game::Cod),
            ("United Offensive", Game::UnitedOffensive),
            ("cod2", Game::Cod2),
            ("Call of Duty 4: Modern Warfare", Game::ModernWarfare),
            ("T4", Game::WorldAtWar),
            ("Call of Duty: World at War", Game::WorldAtWar),
        ] {
            assert_eq!(parse_game(name), Some(expected), "{name}");
        }
    }

    #[test]
    fn cli_selects_supported_versions_and_defaults_to_the_first() {
        match parse_cli_args(&[
            "--version=1.2".to_owned(),
            "--game".to_owned(),
            "cod2".to_owned(),
        ])
        .unwrap()
        {
            CliCommand::Generate { game, version } => {
                assert_eq!(game, Game::Cod2);
                assert_eq!(version, "1.2");
            }
            _ => panic!("Expected a key-generation command"),
        }

        match parse_cli_args(&["--game".to_owned(), "cod2".to_owned()]).unwrap() {
            CliCommand::Generate { game, version } => {
                assert_eq!(game, Game::Cod2);
                assert_eq!(version, "1.0");
            }
            _ => panic!("Expected a key-generation command"),
        }
    }

    #[test]
    fn cli_lists_versions_for_a_required_game() {
        let args = vec![
            "--list-version".to_owned(),
            "--game".to_owned(),
            "cod2".to_owned(),
        ];
        let mut output = Vec::new();
        execute_cli(&args, &mut output).unwrap();
        assert_eq!(String::from_utf8(output).unwrap(), "1.0\n1.01\n1.2\n1.3\n");
        assert!(parse_cli_args(&["--list-versions".to_owned()]).is_err());
    }

    #[test]
    fn cli_rejects_unknown_or_incompatible_version_options() {
        assert!(parse_cli_args(&[
            "--game".to_owned(),
            "cod2".to_owned(),
            "--version".to_owned(),
            "9.9".to_owned(),
        ])
        .is_err());
        assert!(parse_cli_args(&[
            "--game".to_owned(),
            "cod2".to_owned(),
            "--list-versions".to_owned(),
            "--version".to_owned(),
            "1.2".to_owned(),
        ])
        .is_err());
    }

    #[test]
    fn cli_prints_a_single_valid_key() {
        let args = vec!["--game".to_owned(), "cod2".to_owned()];
        let mut output = Vec::new();
        execute_cli(&args, &mut output).unwrap();
        let output = String::from_utf8(output).unwrap();
        let key = output.trim_end();
        let parts: Vec<_> = key.split('-').collect();
        assert_eq!(parts.len(), 5);
        assert!(parts.iter().all(|part| part.len() == 4));
        let body = parts[..4].join("");
        assert!(body
            .bytes()
            .all(|byte| Game::Cod2.alphabet().contains(&byte)));
        assert_eq!(
            u16::from_str_radix(parts[4], 16).unwrap(),
            crc16(body.as_bytes())
        );
        assert!(output.ends_with('\n'));
    }

    #[test]
    fn cli_requires_a_supported_game() {
        assert!(parse_cli_args(&[]).is_err());
        assert!(parse_cli_args(&["--game".to_owned(), "unknown".to_owned()]).is_err());
        assert!(parse_cli_args(&["--version".to_owned(), "1.2".to_owned()]).is_err());
        assert!(parse_cli_args(&["--not-an-option".to_owned()]).is_err());
    }
}
