#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod session;
use clap::ValueEnum;
use eframe::egui::{self, Align, Color32, FontFamily, FontId, Layout, RichText, Stroke, TextEdit};
use openocd_flash_studio::{
    ACTIONS, Action, Bundle, Catalog, FILE_NAMES, LINUX, Options, POWERSHELL, PYTHON, Transport,
    WINDOWS, key,
};
use rfd::FileDialog;
use session::Session;
use std::path::{Path, PathBuf};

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
fn chip(ui: &mut egui::Ui) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(32., 32.), egui::Sense::hover());
    let p = ui.painter();
    let c = rect.center();
    let body = egui::Rect::from_center_size(c, egui::vec2(22., 22.));
    p.rect_filled(body, 4., MINT);
    for d in [-6., 0., 6.] {
        for sign in [-1., 1.] {
            p.line_segment(
                [c + egui::vec2(d, sign * 12.), c + egui::vec2(d, sign * 15.)],
                Stroke::new(2., MINT),
            );
            p.line_segment(
                [c + egui::vec2(sign * 12., d), c + egui::vec2(sign * 15., d)],
                Stroke::new(2., MINT),
            );
        }
    }
    p.circle_filled(c + egui::vec2(-5., -5.), 2., TERMINAL);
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
        .add_sized([60., 32.], egui::Button::new("浏览…"))
        .clicked()
        && let Some(p) = pick()
    {
        *value = p.display().to_string();
    }
}
fn select<T: ValueEnum + Copy + PartialEq>(
    ui: &mut egui::Ui,
    value: &mut T,
    label: impl Fn(T) -> String,
) {
    egui::ComboBox::from_id_salt("choice")
        .width(ui.available_width())
        .selected_text(label(*value))
        .show_ui(ui, |ui| {
            for &entry in T::value_variants() {
                ui.selectable_value(value, entry, label(entry));
            }
        });
}
fn picker(ui: &mut egui::Ui, selected: &mut String, query: &mut String, choices: &[String]) {
    egui::ComboBox::from_id_salt("config")
        .width(ui.available_width())
        .height(280.)
        .selected_text(if selected.is_empty() {
            "搜索并选择配置"
        } else {
            selected.as_str()
        })
        .show_ui(ui, |ui| {
            ui.add(
                TextEdit::singleline(query)
                    .hint_text("筛选配置名称")
                    .desired_width(ui.available_width()),
            );
            let needle = query.to_lowercase();
            for name in choices
                .iter()
                .filter(|n| n.to_lowercase().contains(&needle))
            {
                if ui.selectable_label(*selected == *name, name).clicked() {
                    selected.clone_from(name);
                    query.clear();
                    ui.close_menu();
                }
            }
        });
}
fn optional_path(text: &str) -> Option<PathBuf> {
    (!text.is_empty()).then(|| text.into())
}

#[derive(Default)]
struct Studio {
    catalog: Option<Catalog>,
    status: String,
    options: Options,
    adapter_query: String,
    target_query: String,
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
    fn new(ctx: &egui::Context) -> Self {
        style(ctx);
        let mut s = Self {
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
                    )
                });
                row(ui, "目标芯片", |ui| {
                    picker(
                        ui,
                        &mut self.options.target,
                        &mut self.target_query,
                        targets,
                    )
                });
                egui::CollapsingHeader::new("高级连接参数").show(ui, |ui| {
                    row(ui, "传输协议", |ui| {
                        select(ui, &mut self.options.transport, |v| {
                            if v == Transport::Auto {
                                "自动".into()
                            } else {
                                key(&v)
                            }
                        })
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
                    select(ui, &mut self.options.action, |v| v.label().into())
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
                ui.visuals_mut().override_text_color = Some(Color32::from_rgb(220, 235, 227));
                ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::from_rgb(51, 70, 70);
                ui.visuals_mut().widgets.hovered.weak_bg_fill = Color32::from_rgb(70, 90, 88);
                ui.visuals_mut().selection.bg_fill = Color32::from_rgb(50, 92, 78);
                ui.horizontal(|ui| {
                    ui.selectable_value(&mut self.show_log, false, "脚本预览");
                    ui.selectable_value(&mut self.show_log, true, "运行日志");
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
                    egui::ComboBox::from_id_salt("file")
                        .width(ui.available_width())
                        .selected_text(FILE_NAMES[self.preview])
                        .show_ui(ui, |ui| {
                            ui.visuals_mut().override_text_color = Some(INK);
                            for (i, name) in FILE_NAMES.iter().enumerate() {
                                ui.selectable_value(&mut self.preview, i, *name);
                            }
                        });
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
                    egui::ScrollArea::both()
                        .id_salt(("code", self.preview))
                        .max_height(340.)
                        .show(ui, |ui| {
                            ui.set_min_height(210.);
                            ui.spacing_mut().item_spacing.y = 3.;
                            ui.spacing_mut().interact_size.y = 16.;
                            for (index, line) in content.lines().enumerate() {
                                let color = if line.trim_start().starts_with('#') {
                                    MINT
                                } else {
                                    Color32::from_rgb(215, 230, 224)
                                };
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!("{:>2}", index + 1))
                                            .monospace()
                                            .color(Color32::from_rgb(128, 151, 144)),
                                    );
                                    ui.add(
                                        egui::Label::new(
                                            RichText::new(if line.is_empty() { " " } else { line })
                                                .monospace()
                                                .color(color),
                                        )
                                        .extend()
                                        .selectable(true),
                                    );
                                });
                            }
                        });
                    if ui.small_button("复制全文").clicked() {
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
            let primary =
                egui::Button::new(RichText::new("导出脚本").color(Color32::WHITE).strong())
                    .fill(TEAL)
                    .min_size(egui::vec2(112., 36.));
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
                if ui.button("停止 OpenOCD").clicked()
                    && let Some(s) = &mut self.session
                {
                    s.stop();
                }
            } else if ui
                .add_enabled(
                    bundle.is_ok(),
                    egui::Button::new(format!("执行 · {}", self.options.action.label())),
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
        egui::TopBottomPanel::top("bar")
            .frame(
                egui::Frame::new()
                    .fill(TERMINAL)
                    .inner_margin(egui::Margin::symmetric(20, 12)),
            )
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    chip(ui);
                    ui.add_space(4.);
                    ui.label(
                        RichText::new("OpenOCD Flash Studio")
                            .size(21.)
                            .strong()
                            .color(Color32::WHITE),
                    );
                });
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
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("配置库").strong().color(TEAL));
                        let status = ui.label(RichText::new(&self.status).size(13.).color(MUTED));
                        if let Some(c) = &self.catalog {
                            status.on_hover_text(c.root.display().to_string());
                        }
                        if ui.small_button("选择目录").clicked()
                            && let Some(p) = FileDialog::new().pick_folder()
                        {
                            self.load(Some(&p));
                        }
                        if ui.small_button("自动查找").clicked() {
                            self.load(None);
                        }
                    });
                    ui.add_space(6.);
                    if ui.available_width() >= 860. {
                        ui.columns(2, |cols| {
                            self.form(&mut cols[0]);
                            self.inspector(&mut cols[1]);
                        });
                    } else {
                        ui.horizontal(|ui| {
                            ui.selectable_value(&mut self.compact_tab, 0, "任务配置");
                            ui.selectable_value(&mut self.compact_tab, 1, "预览与日志");
                        });
                        if self.compact_tab == 0 {
                            self.form(ui);
                        } else {
                            self.inspector(ui);
                        }
                    }
                });
            });
    }
}
fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1120., 740.])
            .with_min_inner_size([520., 460.]),
        ..Default::default()
    };
    eframe::run_native(
        "OpenOCD Flash Studio",
        options,
        Box::new(|cc| Ok(Box::new(Studio::new(&cc.egui_ctx)))),
    )
}
