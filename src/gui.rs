#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

use clap::ValueEnum;
use eframe::egui::{self, Color32, RichText};
use openocd_flash_studio::{Catalog, LINUX, Options, PYTHON, Transport, WINDOWS};
use rfd::FileDialog;
use std::path::{Path, PathBuf};

const INK: Color32 = Color32::from_rgb(25, 42, 60);
const TEAL: Color32 = Color32::from_rgb(0, 115, 102);
const MUTED: Color32 = Color32::from_rgb(78, 98, 112);

fn style(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let windir = std::env::var_os("WINDIR")
        .map(PathBuf::from)
        .unwrap_or_default();
    for path in [
        windir.join("Fonts/msyh.ttc"),
        windir.join("Fonts/simhei.ttf"),
        "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc".into(),
        "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc".into(),
        "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc".into(),
        "/usr/share/fonts/truetype/wqy/wqy-microhei.ttc".into(),
    ] {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("cjk".into(), egui::FontData::from_owned(bytes).into());
            for family in [egui::FontFamily::Proportional, egui::FontFamily::Monospace] {
                fonts.families.get_mut(&family).unwrap().push("cjk".into());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
    let mut visuals = egui::Visuals::light();
    visuals.panel_fill = Color32::from_rgb(245, 248, 249);
    visuals.override_text_color = Some(INK);
    visuals.selection.bg_fill = Color32::from_rgb(155, 220, 209);
    ctx.set_visuals(visuals);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(9., 7.);
        s.spacing.interact_size.y = 28.;
        s.text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(15.));
        s.text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(15.));
    });
}

#[derive(Default)]
struct Studio {
    catalog: Option<Catalog>,
    catalog_message: String,
    options: Options,
    adapter_query: String,
    target_query: String,
    firmware_path: String,
    output: String,
    preview: usize,
    result: Option<Result<String, String>>,
}

fn heading(ui: &mut egui::Ui, title: &str) {
    ui.add_space(5.);
    ui.label(RichText::new(title).size(19.).strong().color(INK));
    ui.separator();
}

fn picker(
    ui: &mut egui::Ui,
    label: &str,
    selected: &mut String,
    query: &mut String,
    choices: &[String],
) {
    ui.label(label);
    egui::ComboBox::from_id_salt(label)
        .width(ui.available_width())
        .height(280.)
        .selected_text(if selected.is_empty() {
            "点击选择配置"
        } else {
            selected.as_str()
        })
        .show_ui(ui, |ui| {
            let response = ui.add(
                egui::TextEdit::singleline(query)
                    .hint_text("输入名称筛选…")
                    .desired_width(ui.available_width()),
            );
            let needle = query.trim().to_lowercase();
            let mut found = false;
            for name in choices
                .iter()
                .filter(|s| s.to_lowercase().contains(&needle))
            {
                found = true;
                if ui.selectable_label(selected == name, name).clicked() {
                    selected.clone_from(name);
                    query.clear();
                    response.surrender_focus();
                    ui.close_menu();
                }
            }
            if !found {
                ui.weak("没有匹配的配置");
            }
        });
}

fn path_field(
    ui: &mut egui::Ui,
    value: &mut String,
    hint: &str,
    dialog: impl FnOnce() -> Option<PathBuf>,
) {
    ui.horizontal(|ui| {
        ui.add(
            egui::TextEdit::singleline(value)
                .hint_text(hint)
                .desired_width((ui.available_width() - 78.).max(80.)),
        );
        if ui.button("浏览…").clicked()
            && let Some(path) = dialog()
        {
            *value = path.to_string_lossy().into_owned();
        }
    });
}

impl Studio {
    fn new(ctx: &egui::Context) -> Self {
        style(ctx);
        let mut app = Self::default();
        app.load(None);
        app
    }

    fn load(&mut self, root: Option<&Path>) {
        match Catalog::discover(root) {
            Ok(catalog) => {
                self.catalog_message = format!(
                    "{} 个调试器配置  /  {} 个芯片配置",
                    catalog.adapters.len(),
                    catalog.targets.len()
                );
                if !catalog.adapters.contains(&self.options.adapter) {
                    self.options.adapter.clear();
                }
                if !catalog.targets.contains(&self.options.target) {
                    self.options.target.clear();
                }
                self.catalog = Some(catalog);
            }
            Err(e) => {
                self.catalog = None;
                self.catalog_message = e;
            }
        }
        self.result = None;
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        heading(ui, "调试连接");
        let (adapters, targets) = self
            .catalog
            .as_ref()
            .map(|c| (c.adapters.as_slice(), c.targets.as_slice()))
            .unwrap_or_default();
        picker(
            ui,
            "调试器",
            &mut self.options.adapter,
            &mut self.adapter_query,
            adapters,
        );
        picker(
            ui,
            "目标芯片 / 系列",
            &mut self.options.target,
            &mut self.target_query,
            targets,
        );
        ui.columns(2, |cols| {
            cols[0].label("传输协议");
            egui::ComboBox::from_id_salt("transport")
                .width(cols[0].available_width())
                .selected_text(if self.options.transport == Transport::Auto {
                    "自动".into()
                } else {
                    self.options.transport.name()
                })
                .show_ui(&mut cols[0], |ui| {
                    for &mode in Transport::value_variants() {
                        ui.selectable_value(
                            &mut self.options.transport,
                            mode,
                            if mode == Transport::Auto {
                                "自动".into()
                            } else {
                                mode.name()
                            },
                        );
                    }
                });
            cols[1].label("调试时钟（kHz）");
            cols[1].add(
                egui::TextEdit::singleline(&mut self.options.speed).hint_text("使用配置默认值"),
            );
        });
        ui.label("调试器序列号");
        ui.add(
            egui::TextEdit::singleline(&mut self.options.serial)
                .desired_width(f32::INFINITY)
                .hint_text("可选，用于区分多只调试器"),
        );
        heading(ui, "固件与写入");
        ui.label("固件文件");
        let old_path = self.options.firmware.clone();
        path_field(
            ui,
            &mut self.firmware_path,
            "选择 ELF、HEX、S-record 或 BIN",
            || {
                FileDialog::new()
                    .add_filter(
                        "嵌入式固件",
                        &["elf", "axf", "hex", "ihex", "s19", "srec", "mot", "bin"],
                    )
                    .pick_file()
            },
        );
        self.options.firmware = PathBuf::from(&self.firmware_path);
        let is_bin = self
            .options
            .firmware
            .extension()
            .is_some_and(|ext| ext.eq_ignore_ascii_case("bin"));
        if old_path != self.options.firmware {
            if !is_bin {
                self.options.address.clear();
            }
            if self.output.is_empty()
                && self.options.firmware.is_file()
                && let Some(parent) = self.options.firmware.parent()
            {
                self.output = parent.join("flash-bundle").display().to_string();
            }
        }
        if is_bin {
            ui.label("BIN 烧录起始地址");
            ui.add(
                egui::TextEdit::singleline(&mut self.options.address).hint_text("例如 0x08000000"),
            );
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.options.verify, "写后校验");
            ui.checkbox(&mut self.options.reset, "复位运行");
        });
    }

    fn preview_and_export(&mut self, ui: &mut egui::Ui) {
        heading(ui, "脚本预览");
        ui.horizontal_wrapped(|ui| {
            for (i, label) in ["OpenOCD", "Windows", "Linux", "Python"]
                .into_iter()
                .enumerate()
            {
                ui.selectable_value(&mut self.preview, i, label);
            }
        });
        let bundle = self
            .catalog
            .as_ref()
            .ok_or_else(|| self.catalog_message.clone())
            .and_then(|c| self.options.build(c));
        let names = ["flash.cfg", "flash.cmd", "flash.sh", "flash.py"];
        let content = match self.preview {
            0 => bundle.as_ref().map(|b| b.config.as_str()).unwrap_or(""),
            1 => WINDOWS,
            2 => LINUX,
            _ => PYTHON,
        };
        egui::Frame::new()
            .fill(INK)
            .inner_margin(14)
            .corner_radius(8)
            .show(ui, |ui| {
                ui.set_min_width((ui.available_width() - 1.).max(0.));
                ui.label(
                    RichText::new(names[self.preview])
                        .monospace()
                        .color(Color32::from_rgb(125, 211, 192)),
                );
                egui::ScrollArea::both()
                    .id_salt("code")
                    .max_height(205.)
                    .show(ui, |ui| {
                        ui.set_min_height(130.);
                        ui.add(
                            egui::Label::new(
                                RichText::new(if content.is_empty() {
                                    "# 等待烧录配置"
                                } else {
                                    content.trim_end()
                                })
                                .monospace()
                                .color(Color32::from_rgb(231, 241, 242)),
                            )
                            .extend()
                            .selectable(true),
                        );
                    });
            });
        heading(ui, "导出烧录包");
        ui.label("新建输出目录");
        path_field(ui, &mut self.output, "例如 D:/work/flash-bundle", || {
            FileDialog::new()
                .set_title("选择父目录，将在其中新建 flash-bundle")
                .pick_folder()
                .map(|p| p.join("flash-bundle"))
        });
        ui.label(
            RichText::new("包含三种启动脚本、flash.cfg 和固件副本。")
                .size(13.)
                .color(MUTED),
        );
        if let Err(ref e) = bundle {
            ui.label(RichText::new(e).color(MUTED));
        }
        let button = egui::Button::new(RichText::new("导出烧录包").color(Color32::WHITE).strong())
            .fill(TEAL)
            .min_size(egui::vec2(132., 36.));
        if ui
            .add_enabled(bundle.is_ok() && !self.output.trim().is_empty(), button)
            .clicked()
            && let Ok(bundle) = bundle
        {
            self.result = Some(
                bundle
                    .export(Path::new(&self.output))
                    .map(|()| format!("已导出到 {}", self.output)),
            );
        }
        if let Some(result) = &self.result {
            match result {
                Ok(path) => ui.colored_label(TEAL, path),
                Err(e) => ui.colored_label(Color32::from_rgb(167, 55, 39), e),
            };
        }
    }
}

impl eframe::App for Studio {
    fn update(&mut self, ctx: &egui::Context, _: &mut eframe::Frame) {
        egui::TopBottomPanel::top("title")
            .frame(egui::Frame::new().fill(INK).inner_margin(18))
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new("OpenOCD")
                            .size(25.)
                            .strong()
                            .color(Color32::from_rgb(123, 221, 198)),
                    );
                    ui.label(
                        RichText::new("Flash Studio")
                            .size(25.)
                            .strong()
                            .color(Color32::WHITE),
                    );
                });
            });
        egui::CentralPanel::default()
            .frame(egui::Frame::central_panel(&ctx.style()).inner_margin(20))
            .show(ctx, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new("OpenOCD 配置库").strong());
                    let response = ui.label(&self.catalog_message);
                    if let Some(catalog) = &self.catalog {
                        response.on_hover_text(catalog.root.display().to_string());
                    }
                    if ui.button("选择目录…").clicked()
                        && let Some(path) = FileDialog::new().pick_folder()
                    {
                        self.load(Some(&path));
                    }
                    if ui.button("自动查找").clicked() {
                        self.load(None);
                    }
                });
                ui.add_space(8.);
                egui::ScrollArea::vertical().show(ui, |ui| {
                    ui.columns(2, |cols| {
                        egui::Frame::group(cols[0].style())
                            .inner_margin(15)
                            .fill(Color32::WHITE)
                            .show(&mut cols[0], |ui| self.settings(ui));
                        egui::Frame::group(cols[1].style())
                            .inner_margin(15)
                            .fill(Color32::WHITE)
                            .show(&mut cols[1], |ui| self.preview_and_export(ui));
                    });
                });
            });
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1040., 720.])
            .with_min_inner_size([820., 530.]),
        ..Default::default()
    };
    eframe::run_native(
        "OpenOCD Flash Studio",
        options,
        Box::new(|cc| Ok(Box::new(Studio::new(&cc.egui_ctx)))),
    )
}
