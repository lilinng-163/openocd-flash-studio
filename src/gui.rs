#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod session;
mod state;
mod widgets;
mod window;
use clap::ValueEnum;
use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, RichText, Stroke, TextEdit};
use openocd_flash_studio::{
    ACTIONS, Action, Bundle, Catalog, LINUX, Options, POWERSHELL, PYTHON, Transport, WINDOWS,
    file_names, key, render_template,
};
use rfd::FileDialog;
use session::Session;
use state::SavedState;
use std::path::{Path, PathBuf};
use widgets::{SearchList, Tone, button, code_preview};

#[derive(Clone, Copy)]
pub(crate) struct Palette {
    pub ink: Color32,
    pub muted: Color32,
    pub paper: Color32,
    pub surface: Color32,
    pub input_bg: Color32,
    pub line: Color32,
    pub accent: Color32,
    pub accent_hover: Color32,
    pub mint: Color32,
    pub selection: Color32,
    pub popup_selection: Color32,
    pub btn_base: Color32,
    pub btn_hover: Color32,
    pub terminal: Color32,
    pub terminal_input: Color32,
    pub terminal_text: Color32,
    pub terminal_border: Color32,
    pub terminal_gutter: Color32,
    pub terminal_btn_hover: Color32,
}

impl Palette {
    pub const LIGHT: Self = Self {
        ink: Color32::from_rgb(27, 39, 45),
        muted: Color32::from_rgb(80, 99, 103),
        paper: Color32::from_rgb(241, 244, 241),
        surface: Color32::WHITE,
        input_bg: Color32::WHITE,
        line: Color32::from_rgb(202, 213, 208),
        accent: Color32::from_rgb(0, 105, 84),
        accent_hover: Color32::from_rgb(0, 131, 101),
        mint: Color32::from_rgb(135, 226, 187),
        selection: Color32::from_rgb(184, 224, 207),
        popup_selection: Color32::from_rgb(213, 236, 222),
        btn_base: Color32::from_rgb(246, 249, 247),
        btn_hover: Color32::from_rgb(217, 238, 226),
        terminal: Color32::from_rgb(24, 38, 39),
        terminal_input: Color32::from_rgb(46, 66, 62),
        terminal_text: Color32::from_rgb(220, 235, 227),
        terminal_border: Color32::from_rgb(76, 101, 92),
        terminal_gutter: Color32::from_rgb(145, 165, 155),
        terminal_btn_hover: Color32::from_rgb(43, 77, 68),
    };

    pub const DARK: Self = Self {
        ink: Color32::from_rgb(226, 238, 232),
        muted: Color32::from_rgb(142, 166, 158),
        paper: Color32::from_rgb(18, 25, 26),
        surface: Color32::from_rgb(26, 36, 37),
        input_bg: Color32::from_rgb(20, 29, 30),
        line: Color32::from_rgb(48, 66, 64),
        accent: Color32::from_rgb(18, 148, 118),
        accent_hover: Color32::from_rgb(28, 174, 140),
        mint: Color32::from_rgb(135, 226, 187),
        selection: Color32::from_rgb(31, 78, 66),
        popup_selection: Color32::from_rgb(34, 84, 70),
        btn_base: Color32::from_rgb(33, 46, 47),
        btn_hover: Color32::from_rgb(42, 68, 63),
        terminal: Color32::from_rgb(13, 20, 21),
        terminal_input: Color32::from_rgb(24, 36, 37),
        terminal_text: Color32::from_rgb(220, 235, 227),
        terminal_border: Color32::from_rgb(54, 76, 72),
        terminal_gutter: Color32::from_rgb(115, 138, 130),
        terminal_btn_hover: Color32::from_rgb(36, 64, 58),
    };

    pub const fn of(dark: bool) -> Self {
        if dark { Self::DARK } else { Self::LIGHT }
    }
}

fn load_fonts(ctx: &egui::Context) {
    let windows = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_default();
    for path in [
        windows.join("Fonts/msyh.ttc"),
        windows.join("Fonts/simhei.ttf"),
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc".into(),
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc".into(),
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc".into(),
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc".into(),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            let mut fonts = egui::FontDefinitions::default();
            fonts
                .font_data
                .insert("ui".into(), egui::FontData::from_owned(bytes).into());
            fonts
                .families
                .get_mut(&FontFamily::Proportional)
                .unwrap()
                .insert(0, "ui".into());
            fonts
                .families
                .get_mut(&FontFamily::Monospace)
                .unwrap()
                .push("ui".into());
            ctx.set_fonts(fonts);
            break;
        }
    }
}

fn apply_visuals(ctx: &egui::Context, dark: bool) {
    let p = Palette::of(dark);
    let mut v = if dark {
        egui::Visuals::dark()
    } else {
        egui::Visuals::light()
    };
    v.panel_fill = p.paper;
    v.window_fill = p.surface;
    v.window_stroke = Stroke::new(1., p.line);
    v.extreme_bg_color = p.input_bg;
    v.faint_bg_color = p.paper;
    v.selection.bg_fill = p.selection;
    v.selection.stroke = Stroke::new(1., if dark { p.mint } else { p.accent });
    v.widgets.inactive.weak_bg_fill = p.btn_base;
    v.widgets.inactive.bg_fill = p.btn_base;
    v.widgets.inactive.bg_stroke = Stroke::new(1., p.line);
    v.widgets.inactive.fg_stroke = Stroke::new(1., p.ink);
    v.widgets.inactive.corner_radius = egui::CornerRadius::same(7);
    v.widgets.hovered.weak_bg_fill = p.btn_hover;
    v.widgets.hovered.bg_fill = p.btn_hover;
    v.widgets.hovered.bg_stroke = Stroke::new(1., if dark { p.mint } else { p.accent });
    v.widgets.hovered.fg_stroke = Stroke::new(1., p.ink);
    v.widgets.hovered.corner_radius = egui::CornerRadius::same(7);
    v.widgets.active.bg_fill = p.btn_hover;
    v.widgets.active.bg_stroke = Stroke::new(1., if dark { p.mint } else { p.accent });
    v.widgets.active.fg_stroke = Stroke::new(1., p.ink);
    v.widgets.active.corner_radius = egui::CornerRadius::same(7);
    v.widgets.open.bg_fill = p.btn_hover;
    v.widgets.open.corner_radius = egui::CornerRadius::same(7);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1., p.ink);
    v.widgets.noninteractive.bg_stroke = Stroke::new(1., p.line);
    v.window_corner_radius = egui::CornerRadius::same(10);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8., 8.);
        s.spacing.button_padding = egui::vec2(10., 5.);
        s.spacing.interact_size.y = 32.;
        s.spacing.scroll = egui::style::ScrollStyle {
            floating: true,
            bar_width: 6.,
            floating_width: 3.,
            floating_allocated_width: 0.,
            bar_inner_margin: 4.,
            bar_outer_margin: 2.,
            ..egui::style::ScrollStyle::floating()
        };
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(13.));
    });
}

fn section(ui: &mut egui::Ui, p: Palette, title: &str) {
    ui.add_space(3.);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(17.).strong().color(p.ink));
        let (r, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().max(0.), 1.),
            egui::Sense::hover(),
        );
        ui.painter()
            .line_segment([r.left_center(), r.right_center()], Stroke::new(1., p.line));
    });
}
fn row(ui: &mut egui::Ui, p: Palette, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.push_id(title, |ui| {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(80., 32.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(80.);
                    ui.label(RichText::new(title).size(14.).color(p.muted));
                },
            );
            ui.allocate_ui_with_layout(
                egui::vec2(ui.available_width(), 32.),
                Layout::left_to_right(Align::Center),
                add,
            );
        })
    });
}
fn field(ui: &mut egui::Ui, text: &mut String, hint: &str, width: f32) {
    ui.add_sized(
        [width.max(20.), 32.],
        TextEdit::singleline(text)
            .hint_text(hint)
            .margin(egui::vec2(8., 4.))
            .vertical_align(Align::Center),
    );
}
fn path_field(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    pick: impl FnOnce() -> Option<PathBuf>,
) {
    field(ui, value, hint, ui.available_width() - 68.);
    if ui
        .add_sized([60., 32.], button("浏览…", Tone::Plain))
        .clicked()
        && let Some(p) = pick()
    {
        *value = p.display().to_string();
    }
}
fn select<T: ValueEnum + Copy + PartialEq>(
    ui: &mut egui::Ui,
    list: &mut SearchList,
    value: &mut T,
    label: impl Fn(T) -> String,
) {
    let variants = T::value_variants();
    let labels: Vec<_> = variants.iter().map(|v| (label(*v), key(v))).collect();
    if let Some(index) = list.show(
        ui,
        "enum",
        &label(*value),
        "输入名称筛选",
        labels
            .iter()
            .map(|(name, alias)| (name.as_str(), alias.as_str())),
    ) {
        *value = variants[index];
    }
}

fn picker(
    ui: &mut egui::Ui,
    selected: &mut String,
    list: &mut SearchList,
    choices: &[String],
    hint: &str,
) {
    if let Some(index) = list.show(
        ui,
        "config",
        selected,
        hint,
        choices.iter().map(|name| (name.as_str(), "")),
    ) {
        selected.clone_from(&choices[index]);
    }
}
fn optional_path(text: &str) -> Option<PathBuf> {
    (!text.is_empty()).then(|| text.into())
}

#[derive(Default)]
struct Studio {
    dark: bool,
    logo: Option<egui::TextureHandle>,
    catalog: Option<Catalog>,
    status: String,
    options: Options,
    use_board: bool,
    board_query: SearchList,
    adapter_query: SearchList,
    target_query: SearchList,
    transport_query: SearchList,
    reset_mode_query: SearchList,
    action_query: SearchList,
    file_query: SearchList,
    firmware: String,
    read_file: String,
    commands: String,
    custom_file: String,
    before_target: String,
    output: String,
    notice: String,
    preview: usize,
    show_log: bool,
    session: Option<Session>,
    compact_tab: usize,
}
impl Studio {
    fn new(ctx: &egui::Context, icon: &egui::IconData) -> Self {
        window::apply_native_rounding();
        load_fonts(ctx);
        let saved = SavedState::load();
        let dark = match std::env::var("OFS_THEME") {
            Ok(v) if v.eq_ignore_ascii_case("dark") => true,
            Ok(v) if v.eq_ignore_ascii_case("light") => false,
            _ => saved.dark,
        };
        apply_visuals(ctx, dark);
        let options = Options {
            adapter: saved.adapter,
            target: saved.target,
            board: saved.board,
            action: saved.action,
            firmware: optional_path(&saved.firmware),
            address: saved.address,
            length: saved.length,
            read_output: optional_path(&saved.read_file),
            commands: if saved.commands.is_empty() {
                vec![]
            } else {
                vec![saved.commands.clone()]
            },
            script: optional_path(&saved.custom_file),
            before_target: saved.before_target.lines().map(String::from).collect(),
            transport: saved.transport,
            reset_mode: saved.reset_mode,
            speed: saved.speed,
            serial: saved.serial,
            verify: saved.verify,
            reset: saved.reset,
        };
        let mut s = Self {
            dark,
            logo: Some(ctx.load_texture(
                "Flash Studio logo",
                egui::ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                ),
                egui::TextureOptions::LINEAR,
            )),
            options,
            use_board: saved.use_board,
            firmware: saved.firmware,
            read_file: saved.read_file,
            commands: saved.commands,
            custom_file: saved.custom_file,
            before_target: saved.before_target,
            output: saved.output,
            preview: saved.preview.min(6),
            ..Default::default()
        };
        if !saved.scripts_dir.is_empty() {
            s.load(Some(Path::new(&saved.scripts_dir)));
        }
        if s.catalog.is_none() {
            s.load(None);
        }
        s
    }
    fn snapshot(&self) -> SavedState {
        SavedState {
            dark: self.dark,
            scripts_dir: self
                .catalog
                .as_ref()
                .map(|c| c.root.display().to_string())
                .unwrap_or_default(),
            use_board: self.use_board,
            board: self.options.board.clone(),
            adapter: self.options.adapter.clone(),
            target: self.options.target.clone(),
            transport: self.options.transport,
            reset_mode: self.options.reset_mode,
            speed: self.options.speed.clone(),
            serial: self.options.serial.clone(),
            before_target: self.before_target.clone(),
            action: self.options.action,
            firmware: self.firmware.clone(),
            address: self.options.address.clone(),
            length: self.options.length.clone(),
            read_file: self.read_file.clone(),
            verify: self.options.verify,
            reset: self.options.reset,
            custom_file: self.custom_file.clone(),
            commands: self.commands.clone(),
            output: self.output.clone(),
            preview: self.preview,
        }
    }
    fn save_state(&self) {
        self.snapshot().save();
    }
    fn load(&mut self, root: Option<&Path>) {
        match Catalog::discover(root) {
            Ok(c) => {
                self.status = format!(
                    "{} 调试器 / {} 芯片 / {} 开发板",
                    c.adapters.len(),
                    c.targets.len(),
                    c.boards.len()
                );
                if !c.adapters.contains(&self.options.adapter) {
                    self.options.adapter.clear();
                }
                if !c.targets.contains(&self.options.target) {
                    self.options.target.clear();
                }
                if !c.boards.contains(&self.options.board) {
                    self.options.board.clear();
                }
                self.catalog = Some(c);
            }
            Err(e) => {
                self.status = e;
                self.catalog = None;
            }
        }
    }
    fn build(&self) -> Result<Bundle, String> {
        let mut opts = self.options.clone();
        if !self.use_board {
            opts.board.clear();
        }
        opts.build(self.catalog.as_ref().ok_or("请选择 OpenOCD scripts 目录")?)
    }
    fn form(&mut self, ui: &mut egui::Ui, fill_height: Option<f32>) {
        let p = Palette::of(self.dark);
        egui::Frame::new()
            .fill(p.surface)
            .stroke(Stroke::new(1., p.line))
            .corner_radius(12)
            .inner_margin(18)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if let Some(h) = fill_height {
                    ui.set_min_height((h - 38.).max(200.));
                }
                let mut body = |ui: &mut egui::Ui| {
                    section(ui, p, "目标连接");
                    let (adapters, targets, boards) = self
                        .catalog
                        .as_ref()
                        .map(|c| {
                            (
                                c.adapters.as_slice(),
                                c.targets.as_slice(),
                                c.boards.as_slice(),
                            )
                        })
                        .unwrap_or_default();
                    row(ui, p, "配置方式", |ui| {
                        if ui
                            .add(button("调试器 + 芯片", Tone::Tab(!self.use_board)))
                            .clicked()
                        {
                            self.use_board = false;
                        }
                        if ui
                            .add(button("预设开发板", Tone::Tab(self.use_board)))
                            .clicked()
                        {
                            self.use_board = true;
                        }
                    });
                    if self.use_board {
                        row(ui, p, "开发板", |ui| {
                            picker(
                                ui,
                                &mut self.options.board,
                                &mut self.board_query,
                                boards,
                                "搜索开发板，如 nucleo / discovery / pico",
                            )
                        });
                    } else {
                        row(ui, p, "调试器", |ui| {
                            picker(
                                ui,
                                &mut self.options.adapter,
                                &mut self.adapter_query,
                                adapters,
                                "搜索调试器，如 ST-Link",
                            )
                        });
                        row(ui, p, "目标芯片", |ui| {
                            picker(
                                ui,
                                &mut self.options.target,
                                &mut self.target_query,
                                targets,
                                "搜索芯片，如 STM32H7",
                            )
                        });
                    }
                    row(ui, p, "复位模式", |ui| {
                        select(
                            ui,
                            &mut self.reset_mode_query,
                            &mut self.options.reset_mode,
                            |v| v.label().into(),
                        )
                    });
                    egui::CollapsingHeader::new("高级连接参数").show(ui, |ui| {
                        row(ui, p, "传输协议", |ui| {
                            select(
                                ui,
                                &mut self.transport_query,
                                &mut self.options.transport,
                                |v| {
                                    if v == Transport::Auto {
                                        "自动".into()
                                    } else {
                                        key(&v)
                                    }
                                },
                            )
                        });
                        row(ui, p, "时钟 kHz", |ui| {
                            field(
                                ui,
                                &mut self.options.speed,
                                "沿用芯片配置",
                                ui.available_width(),
                            )
                        });
                        row(ui, p, "序列号", |ui| {
                            field(
                                ui,
                                &mut self.options.serial,
                                "指定调试器序列号",
                                ui.available_width(),
                            )
                        });
                        ui.label("目标配置前的 Tcl");
                        ui.add(
                            TextEdit::multiline(&mut self.before_target)
                                .code_editor()
                                .desired_rows(2)
                                .desired_width(f32::INFINITY)
                                .hint_text("例如 set DUAL_BANK 1"),
                        );
                        self.options.before_target =
                            self.before_target.lines().map(String::from).collect();
                    });
                    section(ui, p, "操作设置");
                    row(ui, p, "操作", |ui| {
                        select(ui, &mut self.action_query, &mut self.options.action, |v| {
                            v.label().into()
                        })
                    });
                    let action = self.options.action;
                    if action.image() {
                        row(ui, p, "外部固件", |ui| {
                            path_field(
                                ui,
                                &mut self.firmware,
                                "可在运行脚本时指定",
                                || {
                                    FileDialog::new()
                                        .add_filter(
                                            "固件",
                                            &[
                                                "elf", "axf", "hex", "ihex", "s19", "srec", "mot",
                                                "bin",
                                            ],
                                        )
                                        .pick_file()
                                },
                            )
                        });
                        self.options.firmware = optional_path(&self.firmware);
                        if self.output.is_empty()
                            && let Some(path) = self
                                .options
                                .firmware
                                .as_ref()
                                .filter(|p| p.is_file())
                                .and_then(|p| p.parent())
                        {
                            self.output = path.join("openocd-scripts").display().to_string();
                        }
                    }
                    if action.range()
                        || (action.image()
                            && (self.firmware.is_empty()
                                || Path::new(&self.firmware)
                                    .extension()
                                    .is_some_and(|v| v.eq_ignore_ascii_case("bin"))))
                    {
                        row(
                            ui,
                            p,
                            if action.image() {
                                "BIN 地址"
                            } else {
                                "起始地址"
                            },
                            |ui| {
                                field(
                                    ui,
                                    &mut self.options.address,
                                    "0x08000000",
                                    ui.available_width(),
                                )
                            },
                        );
                    }
                    if action.range() {
                        row(ui, p, "字节数", |ui| {
                            field(
                                ui,
                                &mut self.options.length,
                                "例如 0x4000",
                                ui.available_width(),
                            )
                        });
                    }
                    if action == Action::Read {
                        row(ui, p, "回读文件", |ui| {
                            path_field(ui, &mut self.read_file, "选择新的 .bin 文件", || {
                                FileDialog::new().set_file_name("readback.bin").save_file()
                            })
                        });
                        self.options.read_output = optional_path(&self.read_file);
                    }
                    if action == Action::Flash {
                        row(ui, p, "写入后", |ui| {
                            ui.checkbox(&mut self.options.verify, "校验固件");
                            ui.checkbox(&mut self.options.reset, "复位运行");
                        });
                    }
                    if action == Action::Custom {
                        row(ui, p, "Tcl 文件", |ui| {
                            path_field(
                                ui,
                                &mut self.custom_file,
                                "可选，先执行此文件",
                                || {
                                    FileDialog::new()
                                        .add_filter("OpenOCD Tcl", &["tcl", "cfg"])
                                        .pick_file()
                                },
                            )
                        });
                        self.options.script = optional_path(&self.custom_file);
                        ui.label("OpenOCD Tcl 命令");
                        ui.add(
                            TextEdit::multiline(&mut self.commands)
                                .code_editor()
                                .desired_rows(4)
                                .desired_width(f32::INFINITY)
                                .hint_text("init\ntargets"),
                        );
                        self.options.commands = vec![self.commands.clone()];
                    }
                };
                if let Some(h) = fill_height {
                    egui::ScrollArea::vertical()
                        .id_salt("form-scroll")
                        .max_height((h - 38.).max(200.))
                        .auto_shrink([false, false])
                        .show(ui, body);
                } else {
                    body(ui);
                }
            });
    }
    fn inspector(&mut self, ui: &mut egui::Ui, fill_height: Option<f32>) {
        let p = Palette::of(self.dark);
        egui::Frame::new()
            .fill(p.terminal)
            .stroke(Stroke::new(1., p.terminal_border))
            .corner_radius(12)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if let Some(h) = fill_height {
                    ui.set_min_height((h - 34.).max(200.));
                }
                ui.visuals_mut().dark_mode = true;
                ui.visuals_mut().extreme_bg_color = p.terminal_input;
                ui.visuals_mut().override_text_color = Some(p.terminal_text);
                ui.visuals_mut().widgets.inactive.weak_bg_fill = p.terminal_input;
                ui.visuals_mut().widgets.inactive.bg_stroke = Stroke::new(1., p.terminal_border);
                ui.visuals_mut().widgets.hovered.weak_bg_fill = p.terminal_btn_hover;
                ui.visuals_mut().selection.bg_fill = Color32::from_rgb(50, 92, 78);
                ui.horizontal(|ui| {
                    if ui
                        .add(button("脚本预览", Tone::Tab(!self.show_log)))
                        .clicked()
                    {
                        self.show_log = false;
                    }
                    if ui
                        .add(button("运行日志", Tone::Tab(self.show_log)))
                        .clicked()
                    {
                        self.show_log = true;
                    }
                });
                if self.show_log {
                    let status = self
                        .session
                        .as_ref()
                        .map_or("等待执行", |s| s.status.as_str());
                    ui.label(RichText::new(status).color(p.mint));
                    let log_height = ui.available_height().max(200.);
                    egui::ScrollArea::both()
                        .id_salt("log")
                        .max_height(log_height)
                        .min_scrolled_height(log_height)
                        .auto_shrink([false, false])
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            if let Some(s) = &self.session {
                                for line in &s.log {
                                    ui.add(
                                        egui::Label::new(RichText::new(line).monospace())
                                            .extend()
                                            .selectable(true),
                                    );
                                }
                            }
                        });
                } else {
                    let sub = self.options.action.dir_name();
                    let names: [String; 7] = file_names(self.options.action)
                        .map(|name| format!("{sub}/{name}"));
                    let aliases = [
                        "默认参数",
                        "硬件配置",
                        "动作",
                        "PowerShell",
                        "Windows 批处理",
                        "Linux Shell",
                        "Python",
                    ];
                    if let Some(i) = self.file_query.show(
                        ui,
                        "file",
                        &names[self.preview],
                        "搜索脚本文件",
                        names.iter().map(String::as_str).zip(aliases),
                    ) {
                        self.preview = i;
                    }
                    let bundle = self.build();
                    let defaults = self.options.job_config();
                    let rendered = match self.preview {
                        3 => Some(render_template(POWERSHELL, self.options.action)),
                        4 => Some(render_template(WINDOWS, self.options.action)),
                        5 => Some(render_template(LINUX, self.options.action)),
                        6 => Some(render_template(PYTHON, self.options.action)),
                        _ => None,
                    };
                    let content = match self.preview {
                        0 => defaults.as_deref().unwrap_or_else(|error| error),
                        1 => bundle
                            .as_ref()
                            .map(|b| b.hardware.as_str())
                            .unwrap_or("# 请选择调试器和目标芯片"),
                        2 => ACTIONS,
                        _ => rendered.as_deref().unwrap_or(""),
                    };
                    code_preview(ui, content, self.preview);
                    if ui
                        .horizontal(|ui| ui.add(button("复制全文", Tone::Plain)))
                        .inner
                        .clicked()
                    {
                        ui.ctx().copy_text(content.to_string());
                    }
                }
            });
    }
    fn actions(&mut self, ui: &mut egui::Ui) {
        let p = Palette::of(self.dark);
        section(ui, p, "输出与执行");
        row(ui, p, "脚本目录", |ui| {
            path_field(ui, &mut self.output, "新建脚本目录", || {
                FileDialog::new()
                    .set_title("选择父目录")
                    .pick_folder()
                    .map(|p| p.join("openocd-scripts"))
            })
        });
        let bundle = self.build();
        let active = self.session.as_ref().is_some_and(|s| s.active);
        ui.horizontal_wrapped(|ui| {
            let primary = button("导出脚本", Tone::Primary);
            if ui
                .add_enabled(bundle.is_ok() && !self.output.is_empty(), primary)
                .clicked()
                && let Ok(b) = &bundle
            {
                self.save_state();
                self.notice = b.export(Path::new(&self.output)).map_or_else(
                    |e| e,
                    |dest| format!("已导出到 {}", dest.display()),
                );
            }
            if active {
                if ui.add(button("停止 OpenOCD", Tone::Plain)).clicked()
                    && let Some(s) = &mut self.session
                {
                    s.stop();
                }
            } else if ui
                .add_enabled(
                    bundle.is_ok(),
                    button(
                        &format!("执行 · {}", self.options.action.label()),
                        Tone::Plain,
                    ),
                )
                .clicked()
                && let (Ok(b), Some(c)) = (&bundle, &self.catalog)
            {
                self.save_state();
                match Session::start(b, c, ui.ctx()) {
                    Ok(s) => {
                        self.session = Some(s);
                        self.show_log = true;
                        self.compact_tab = 1;
                        self.notice.clear();
                    }
                    Err(e) => self.notice = format!("启动失败：{e}"),
                }
            }
            if !self.notice.is_empty() {
                ui.label(&self.notice);
            } else if let Err(e) = bundle {
                ui.weak(e);
            }
        });
    }
}
impl eframe::App for Studio {
    #[cfg(not(windows))]
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        egui::Rgba::TRANSPARENT.to_array()
    }
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(s) = &mut self.session {
            s.poll();
            if s.active {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
            }
        }
        let p = Palette::of(self.dark);
        let maximized = ctx.input(|i| {
            i.viewport().maximized.unwrap_or(false) || i.viewport().fullscreen.unwrap_or(false)
        });
        let radius: u8 = if cfg!(windows) || maximized { 0 } else { 14 };
        let mut toggle_theme = false;
        egui::TopBottomPanel::top("workspace-tools")
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.paper)
                    .corner_radius(egui::CornerRadius {
                        nw: radius,
                        ne: radius,
                        sw: 0,
                        se: 0,
                    })
                    .inner_margin(egui::Margin::symmetric(16, 10)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if let Some(logo) = &self.logo {
                        let icon = ui.add(
                            egui::Image::new((logo.id(), egui::vec2(32., 32.)))
                                .sense(egui::Sense::click_and_drag()),
                        );
                        window::drag_area(&icon, maximized);
                        icon.on_hover_text("OpenOCD Flash Studio");
                    }
                    let wide = ui.available_width() > 640.;
                    let status = ui.label(
                        RichText::new("配置库")
                            .strong()
                            .color(if self.dark { p.mint } else { p.accent }),
                    );
                    if !wide {
                        status.on_hover_text(&self.status);
                    }
                    if wide {
                        let caption = ui.add_sized(
                            [260., 32.],
                            egui::Label::new(RichText::new(&self.status).size(13.).color(p.muted))
                                .truncate(),
                        );
                        caption.on_hover_text(
                            self.catalog.as_ref().map_or_else(
                                || self.status.clone(),
                                |c| c.root.display().to_string(),
                            ),
                        );
                    }
                    if ui.add(button("选择目录", Tone::Plain)).clicked()
                        && let Some(p) = FileDialog::new().pick_folder()
                    {
                        self.load(Some(&p));
                        self.save_state();
                    }
                    if ui.add(button("自动查找", Tone::Plain)).clicked() {
                        self.load(None);
                        self.save_state();
                    }
                    let free =
                        (ui.available_width() - 156. - ui.spacing().item_spacing.x).max(1.);
                    let (_, drag) = ui
                        .allocate_exact_size(egui::vec2(free, 32.), egui::Sense::click_and_drag());
                    window::drag_area(&drag, maximized);
                    if window::theme_toggle(ui, self.dark) {
                        toggle_theme = true;
                    }
                    window::controls(ui, maximized);
                })
            });
        if toggle_theme {
            self.dark = !self.dark;
            apply_visuals(ctx, self.dark);
            self.save_state();
        }
        let p = Palette::of(self.dark);
        egui::TopBottomPanel::bottom("output")
            .exact_height(152.)
            .show_separator_line(false)
            .frame(
                egui::Frame::new()
                    .fill(p.surface)
                    .corner_radius(egui::CornerRadius {
                        nw: 0,
                        ne: 0,
                        sw: radius,
                        se: radius,
                    })
                    .inner_margin(egui::Margin::symmetric(20, 12)),
            )
            .show(ctx, |ui| self.actions(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(p.paper).inner_margin(20))
            .show(ctx, |ui| {
                if ui.available_width() >= 860. {
                    let width = ui.available_width();
                    let form_width = (width * 0.36).clamp(360., 520.);
                    let preview_width = width - form_width - ui.spacing().item_spacing.x;
                    let panel_height = ui.available_height().max(280.);
                    ui.horizontal_top(|ui| {
                        let layout = Layout::top_down(Align::Min);
                        ui.allocate_ui_with_layout(
                            egui::vec2(form_width, panel_height),
                            layout,
                            |ui| self.form(ui, Some(panel_height)),
                        );
                        ui.allocate_ui_with_layout(
                            egui::vec2(preview_width, panel_height),
                            layout,
                            |ui| self.inspector(ui, Some(panel_height)),
                        );
                    });
                } else {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        ui.horizontal(|ui| {
                            if ui
                                .add(button("任务配置", Tone::Tab(self.compact_tab == 0)))
                                .clicked()
                            {
                                self.compact_tab = 0;
                            }
                            if ui
                                .add(button("预览与日志", Tone::Tab(self.compact_tab == 1)))
                                .clicked()
                            {
                                self.compact_tab = 1;
                            }
                        });
                        if self.compact_tab == 0 {
                            self.form(ui, None);
                        } else {
                            self.inspector(ui, None);
                        }
                    });
                }
            });
        if !maximized && !cfg!(windows) {
            ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::new("window-outline"),
            ))
            .rect_stroke(
                ctx.screen_rect(),
                egui::CornerRadius::same(radius),
                Stroke::new(1., p.line),
                egui::StrokeKind::Inside,
            );
        }
        window::resize_edges(ctx);
    }
    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.save_state();
    }
}
fn main() -> eframe::Result {
    let icon = std::sync::Arc::new(
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/flash-studio.png"))
            .expect("valid embedded Flash Studio logo"),
    );
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_decorations(false)
            .with_transparent(!cfg!(windows))
            .with_icon(icon.clone())
            .with_inner_size([1120., 740.])
            .with_min_inner_size([520., 460.]),
        ..Default::default()
    };
    eframe::run_native(
        "OpenOCD Flash Studio",
        options,
        Box::new(move |cc| Ok(Box::new(Studio::new(&cc.egui_ctx, &icon)))),
    )
}
