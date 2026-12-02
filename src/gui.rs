#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod session;
mod widgets;
mod window;
use clap::ValueEnum;
use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, RichText, Stroke, TextEdit};
use openocd_flash_studio::{
    ACTIONS, Action, Bundle, Catalog, FILE_NAMES, LINUX, Options, POWERSHELL, PYTHON, Transport,
    WINDOWS, key,
};
use rfd::FileDialog;
use session::Session;
use std::path::{Path, PathBuf};
use widgets::{SearchList, Tone, button, code_preview};

const INK: Color32 = Color32::from_rgb(27, 39, 45);
const MUTED: Color32 = Color32::from_rgb(80, 99, 103);
const PAPER: Color32 = Color32::from_rgb(241, 244, 241);
const LINE: Color32 = Color32::from_rgb(202, 213, 208);
const TEAL: Color32 = Color32::from_rgb(0, 105, 84);
const MINT: Color32 = Color32::from_rgb(135, 226, 187);
const TERMINAL: Color32 = Color32::from_rgb(24, 38, 39);

fn style(ctx: &egui::Context) {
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
    let mut v = egui::Visuals::light();
    v.panel_fill = PAPER;
    v.window_fill = Color32::WHITE;
    v.extreme_bg_color = Color32::WHITE;
    v.selection.bg_fill = Color32::from_rgb(184, 224, 207);
    v.widgets.inactive.weak_bg_fill = Color32::from_rgb(243, 247, 244);
    v.widgets.inactive.bg_stroke = Stroke::new(1., LINE);
    v.widgets.hovered.bg_stroke = Stroke::new(1., TEAL);
    v.widgets.noninteractive.fg_stroke = Stroke::new(1., INK);
    ctx.set_visuals(v);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8., 8.);
        s.spacing.button_padding = egui::vec2(10., 5.);
        s.spacing.interact_size.y = 32.;
        s.text_styles
            .insert(egui::TextStyle::Body, FontId::proportional(15.));
        s.text_styles
            .insert(egui::TextStyle::Button, FontId::proportional(14.));
        s.text_styles
            .insert(egui::TextStyle::Monospace, FontId::monospace(13.));
    });
}
fn section(ui: &mut egui::Ui, title: &str) {
    ui.add_space(3.);
    ui.horizontal(|ui| {
        ui.label(RichText::new(title).size(17.).strong().color(INK));
        let (r, _) = ui.allocate_exact_size(
            egui::vec2(ui.available_width().max(0.), 1.),
            egui::Sense::hover(),
        );
        ui.painter()
            .line_segment([r.left_center(), r.right_center()], Stroke::new(1., LINE));
    });
}
fn row(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.push_id(title, |ui| {
        ui.horizontal(|ui| {
            ui.allocate_ui_with_layout(
                egui::vec2(80., 32.),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_min_width(80.);
                    ui.label(RichText::new(title).size(14.).color(MUTED));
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
    logo: Option<egui::TextureHandle>,
    catalog: Option<Catalog>,
    status: String,
    options: Options,
    adapter_query: SearchList,
    target_query: SearchList,
    transport_query: SearchList,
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
        style(ctx);
        let mut s = Self {
            logo: Some(ctx.load_texture(
                "Flash Studio logo",
                egui::ColorImage::from_rgba_unmultiplied(
                    [icon.width as usize, icon.height as usize],
                    &icon.rgba,
                ),
                egui::TextureOptions::LINEAR,
            )),
            preview: 0,
            ..Default::default()
        };
        s.load(None);
        s
    }
    fn load(&mut self, root: Option<&Path>) {
        match Catalog::discover(root) {
            Ok(c) => {
                self.status = format!(
                    "{} 个调试器  /  {} 个目标配置",
                    c.adapters.len(),
                    c.targets.len()
                );
                if !c.adapters.contains(&self.options.adapter) {
                    self.options.adapter.clear();
                }
                if !c.targets.contains(&self.options.target) {
                    self.options.target.clear();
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
        self.options
            .build(self.catalog.as_ref().ok_or("请选择 OpenOCD scripts 目录")?)
    }
    fn form(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(Color32::WHITE)
            .stroke(Stroke::new(1., LINE))
            .corner_radius(8)
            .inner_margin(18)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                section(ui, "目标连接");
                let (adapters, targets) = self
                    .catalog
                    .as_ref()
                    .map(|c| (c.adapters.as_slice(), c.targets.as_slice()))
                    .unwrap_or_default();
                row(ui, "调试器", |ui| {
                    picker(
                        ui,
                        &mut self.options.adapter,
                        &mut self.adapter_query,
                        adapters,
                        "搜索调试器，如 ST-Link",
                    )
                });
                row(ui, "目标芯片", |ui| {
                    picker(
                        ui,
                        &mut self.options.target,
                        &mut self.target_query,
                        targets,
                        "搜索芯片，如 STM32H7",
                    )
                });
                egui::CollapsingHeader::new("高级连接参数").show(ui, |ui| {
                    row(ui, "传输协议", |ui| {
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
                    row(ui, "时钟 kHz", |ui| {
                        field(
                            ui,
                            &mut self.options.speed,
                            "沿用芯片配置",
                            ui.available_width(),
                        )
                    });
                    row(ui, "序列号", |ui| {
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
                section(ui, "操作设置");
                row(ui, "操作", |ui| {
                    select(ui, &mut self.action_query, &mut self.options.action, |v| {
                        v.label().into()
                    })
                });
                let action = self.options.action;
                if action.image() {
                    row(ui, "外部固件", |ui| {
                        path_field(
                            ui,
                            &mut self.firmware,
                            "可在运行脚本时指定",
                            || {
                                FileDialog::new()
                                    .add_filter(
                                        "固件",
                                        &["elf", "axf", "hex", "ihex", "s19", "srec", "mot", "bin"],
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
                    row(ui, "字节数", |ui| {
                        field(
                            ui,
                            &mut self.options.length,
                            "例如 0x4000",
                            ui.available_width(),
                        )
                    });
                }
                if action == Action::Read {
                    row(ui, "回读文件", |ui| {
                        path_field(ui, &mut self.read_file, "选择新的 .bin 文件", || {
                            FileDialog::new().set_file_name("readback.bin").save_file()
                        })
                    });
                    self.options.read_output = optional_path(&self.read_file);
                }
                if action == Action::Flash {
                    row(ui, "写入后", |ui| {
                        ui.checkbox(&mut self.options.verify, "校验固件");
                        ui.checkbox(&mut self.options.reset, "复位运行");
                    });
                }
                if action == Action::Custom {
                    row(ui, "Tcl 文件", |ui| {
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
            });
    }
    fn inspector(&mut self, ui: &mut egui::Ui) {
        egui::Frame::new()
            .fill(TERMINAL)
            .corner_radius(8)
            .inner_margin(16)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.visuals_mut().dark_mode = true;
                ui.visuals_mut().extreme_bg_color = Color32::from_rgb(46, 66, 62);
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(220, 235, 227));
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_rgb(51, 70, 70);
                ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(70, 90, 88);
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
                    ui.label(RichText::new(status).color(MINT));
                    egui::ScrollArea::both()
                        .id_salt("log")
                        .max_height(340.)
                        .stick_to_bottom(true)
                        .show(ui, |ui| {
                            ui.set_min_height(210.);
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
                        FILE_NAMES[self.preview],
                        "搜索脚本文件",
                        FILE_NAMES.iter().copied().zip(aliases),
                    ) {
                        self.preview = i;
                    }
                    let bundle = self.build();
                    let defaults = self.options.job_config();
                    let content = match self.preview {
                        0 => defaults.as_deref().unwrap_or_else(|error| error),
                        1 => bundle
                            .as_ref()
                            .map(|b| b.hardware.as_str())
                            .unwrap_or("# 请选择调试器和目标芯片"),
                        2 => ACTIONS,
                        3 => POWERSHELL,
                        4 => WINDOWS,
                        5 => LINUX,
                        _ => PYTHON,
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
        section(ui, "输出与执行");
        row(ui, "脚本目录", |ui| {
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
                self.notice = b
                    .export(Path::new(&self.output))
                    .map_or_else(|e| e, |()| format!("已导出到 {}", self.output));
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
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        if let Some(s) = &mut self.session {
            s.poll();
            if s.active {
                ctx.request_repaint_after(std::time::Duration::from_millis(150));
            }
        }
        egui::TopBottomPanel::top("workspace-tools")
            .frame(
                egui::Frame::new()
                    .fill(PAPER)
                    .inner_margin(egui::Margin::symmetric(16, 8)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    let max = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                    if let Some(logo) = &self.logo {
                        let icon = ui.add(
                            egui::Image::new((logo.id(), egui::vec2(33., 33.)))
                                .sense(egui::Sense::click_and_drag()),
                        );
                        window::drag_area(&icon, max);
                        icon.on_hover_text("OpenOCD Flash Studio");
                    }
                    let wide = ui.available_width() > 640.;
                    let status = ui.label(RichText::new("配置库").strong().color(TEAL));
                    if !wide {
                        status.on_hover_text(&self.status);
                    }
                    if wide {
                        let caption = ui.add_sized(
                            [218., 32.],
                            egui::Label::new(RichText::new(&self.status).size(13.).color(MUTED))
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
                    }
                    if ui.add(button("自动查找", Tone::Plain)).clicked() {
                        self.load(None);
                    }
                    let free = (ui.available_width() - 108. - ui.spacing().item_spacing.x).max(1.);
                    let (_, drag) = ui
                        .allocate_exact_size(egui::vec2(free, 32.), egui::Sense::click_and_drag());
                    window::drag_area(&drag, max);
                    window::controls(ui, max);
                })
            });
        egui::TopBottomPanel::bottom("output")
            .exact_height(152.)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(20, 12)),
            )
            .show(ctx, |ui| self.actions(ui));
        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(PAPER).inner_margin(20))
            .show(ctx, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    if ui.available_width() >= 860. {
                        let width = ui.available_width();
                        let form_width = (width * 0.39).clamp(344., 480.);
                        let preview_width = width - form_width - ui.spacing().item_spacing.x;
                        let panel_height = (ui.clip_rect().bottom() - ui.cursor().top()).max(280.);
                        ui.horizontal_top(|ui| {
                            let layout = Layout::top_down(Align::Min);
                            ui.allocate_ui_with_layout(
                                egui::vec2(form_width, panel_height),
                                layout,
                                |ui| self.form(ui),
                            );
                            ui.allocate_ui_with_layout(
                                egui::vec2(preview_width, panel_height),
                                layout,
                                |ui| self.inspector(ui),
                            );
                        });
                    } else {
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
                            self.form(ui);
                        } else {
                            self.inspector(ui);
                        }
                    }
                });
            });
        window::resize_edges(ctx);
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
