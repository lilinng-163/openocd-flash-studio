use super::Palette;
use eframe::egui::{
    self, Align, Align2, Color32, FontId, Key, Layout, Modifiers, RichText, Sense, Stroke, Ui,
};

#[derive(Clone, Copy)]
pub enum Tone {
    Plain,
    Primary,
    Tab(bool),
}

fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    egui::lerp(egui::Rgba::from(a)..=egui::Rgba::from(b), t).into()
}

/// The layout and hit target stay fixed while only the painted surface and text move.
pub fn button(label: &str, tone: Tone) -> impl egui::Widget + '_ {
    move |ui: &mut Ui| {
        let dark = ui.visuals().dark_mode;
        let p = Palette::of(dark);
        let font = FontId::proportional(14.);
        let size = ui
            .painter()
            .layout_no_wrap(label.to_owned(), font.clone(), p.ink)
            .size();
        let (rect, r) = ui.allocate_exact_size(egui::vec2(size.x + 22., 32.), Sense::click());
        r.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), label)
        });
        let hover =
            ui.ctx()
                .animate_bool_with_time(r.id.with("hover"), r.hovered() || r.has_focus(), 0.15);
        let press = ui.ctx().animate_bool_with_time(
            r.id.with("press"),
            r.is_pointer_button_down_on(),
            0.07,
        );
        let selected = ui.ctx().animate_bool_with_time(
            r.id.with("selected"),
            matches!(tone, Tone::Tab(true)),
            0.16,
        );
        let emphasis = hover.max(selected);
        let (base, accent, text, lit) = if matches!(tone, Tone::Primary) {
            (p.accent, p.accent_hover, Color32::WHITE, Color32::WHITE)
        } else if dark {
            (p.btn_base, p.terminal_btn_hover, p.terminal_text, p.mint)
        } else {
            (p.btn_base, p.btn_hover, p.ink, p.accent)
        };
        let surface = rect.shrink(press * 1.2);
        let border = if dark { p.terminal_border } else { p.line };
        ui.painter().rect(
            surface,
            7.,
            mix(base, accent, emphasis),
            Stroke::new(
                1.,
                mix(border, if dark { p.mint } else { p.accent }, emphasis),
            ),
            egui::StrokeKind::Inside,
        );
        ui.painter().text(
            surface.center() + egui::vec2(0., press - 0.7 * hover),
            Align2::CENTER_CENTER,
            label,
            FontId::proportional(font.size + 0.6 * emphasis - 0.35 * press),
            mix(text, lit, emphasis),
        );
        r.on_hover_cursor(egui::CursorIcon::PointingHand)
    }
}

fn normalized(text: &str) -> String {
    text.chars()
        .filter(|c| c.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

#[derive(Default)]
pub struct SearchList {
    query: String,
    cursor: usize,
}

impl SearchList {
    /// Labels and aliases share the same filter. Only an explicit selection commits a value.
    pub fn show<'a>(
        &mut self,
        ui: &mut Ui,
        id: &str,
        selected: &str,
        hint: &str,
        items: impl Iterator<Item = (&'a str, &'a str)>,
    ) -> Option<usize> {
        let edit_id = ui.make_persistent_id(id);
        let popup = edit_id.with("results");
        let open = ui.memory(|m| m.is_popup_open(popup));
        if !open {
            self.query.clear();
            self.cursor = 0;
        }
        let (up, down, enter, tab) = if open && ui.memory(|m| m.has_focus(edit_id)) {
            ui.input_mut(|i| {
                (
                    i.consume_key(Modifiers::NONE, Key::ArrowUp),
                    i.consume_key(Modifiers::NONE, Key::ArrowDown),
                    i.consume_key(Modifiers::NONE, Key::Enter),
                    i.key_pressed(Key::Tab),
                )
            })
        } else {
            (false, false, false, false)
        };
        let local_dark = ui.visuals().dark_mode;
        let p = Palette::of(local_dark);
        let width = ui.available_width();
        let (edit, arrow) = ui
            .horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.;
                let caption = if open || selected.is_empty() {
                    hint
                } else {
                    selected
                };
                let edit = ui.add_sized(
                    [width - 38., 32.],
                    egui::TextEdit::singleline(&mut self.query)
                        .id(edit_id)
                        .hint_text(RichText::new(caption).color(if local_dark {
                            if !open && !selected.is_empty() {
                                p.mint
                            } else {
                                p.muted
                            }
                        } else if !open && !selected.is_empty() {
                            p.ink
                        } else {
                            p.muted
                        }))
                        .margin(egui::vec2(8., 4.))
                        .vertical_align(Align::Center),
                );
                let arrow = ui
                    .add_sized([32., 32.], button("", Tone::Plain))
                    .on_hover_text("展开列表");
                arrow.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::WidgetType::Button, ui.is_enabled(), "展开列表")
                });
                let c = arrow.rect.center();
                let sign = if open { -1. } else { 1. };
                let stroke = Stroke::new(1.6, if local_dark { p.mint } else { p.accent });
                let tip = c + egui::vec2(0., sign * 2.);
                ui.painter()
                    .line_segment([c + egui::vec2(-4., -sign * 2.), tip], stroke);
                ui.painter()
                    .line_segment([tip, c + egui::vec2(4., -sign * 2.)], stroke);
                (edit, arrow)
            })
            .inner;
        if arrow.clicked() && open || tab {
            ui.memory_mut(|m| m.close_popup());
        } else if arrow.clicked() || edit.clicked() || edit.changed() || edit.gained_focus() {
            ui.memory_mut(|m| m.open_popup(popup));
            edit.request_focus();
        }
        if !ui.memory(|m| m.is_popup_open(popup)) {
            return None;
        }
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                edit_id,
                egui::EventFilter {
                    vertical_arrows: true,
                    horizontal_arrows: true,
                    ..Default::default()
                },
            )
        });
        if edit.changed() {
            self.cursor = 0;
        }
        let tokens: Vec<_> = self.query.split_whitespace().map(normalized).collect();
        let matches: Vec<_> = items
            .enumerate()
            .filter(|(_, (name, alias))| {
                if tokens.is_empty() {
                    return true;
                }
                let name = normalized(name);
                let alias = normalized(alias);
                tokens.iter().all(|t| name.contains(t) || alias.contains(t))
            })
            .collect();
        let last = matches.len().saturating_sub(1);
        self.cursor = self.cursor.min(last);
        if down {
            self.cursor = (self.cursor + 1).min(last);
        }
        if up {
            self.cursor = self.cursor.saturating_sub(1);
        }
        let mut picked = if enter {
            matches.get(self.cursor).map(|e| e.0)
        } else {
            None
        };
        let anchor = edit.union(arrow);
        let space_below = (ui.ctx().screen_rect().bottom() - anchor.rect.bottom() - 16.).max(0.);
        let space_above = (anchor.rect.top() - ui.ctx().screen_rect().top() - 16.).max(0.);
        let desired = (matches.len() as f32 * 30. + 8.).clamp(40., 240.);
        let (side, avail) = if space_below >= desired || space_below >= space_above {
            (egui::AboveOrBelow::Below, space_below)
        } else {
            (egui::AboveOrBelow::Above, space_above)
        };
        let list_height = desired.min(avail.max(120.));
        let app_dark = ui.ctx().style().visuals.dark_mode;
        let popup_palette = Palette::of(app_dark);
        egui::popup::popup_above_or_below_widget(
            ui,
            popup,
            &anchor,
            side,
            egui::popup::PopupCloseBehavior::CloseOnClickOutside,
            |ui| {
                let popup_width = (width - 12.).max(120.);
                ui.set_min_width(popup_width);
                ui.set_max_width(popup_width);
                ui.visuals_mut().override_text_color = Some(popup_palette.ink);
                ui.visuals_mut().selection.bg_fill = popup_palette.popup_selection;
                if matches.is_empty() {
                    ui.label("没有匹配项");
                    return;
                }
                egui::ScrollArea::vertical()
                    .id_salt(popup)
                    .max_height(list_height)
                    .min_scrolled_height(list_height)
                    .auto_shrink([false, true])
                    .show(ui, |ui| {
                        for (row, &(index, (name, _))) in matches.iter().enumerate() {
                            let response = ui.selectable_label(row == self.cursor, name);
                            if (up || down || anchor.changed()) && row == self.cursor {
                                response.scroll_to_me(None);
                            }
                            if response.clicked() {
                                picked = Some(index);
                            }
                        }
                    });
            },
        );
        if picked.is_some() {
            ui.memory_mut(|m| {
                m.close_popup();
                m.surrender_focus(edit_id);
            });
            self.query.clear();
        }
        picked
    }
}

pub fn code_preview(ui: &mut Ui, source: &str, file: usize) {
    let id = ui.make_persistent_id("code transition");
    let now = ui.input(|i| i.time);
    let start = ui.data_mut(|d| {
        let state = d.get_temp_mut_or_insert_with(id, || (file, now - 1.));
        if state.0 != file {
            *state = (file, now);
        }
        state.1
    });
    let progress = ((now - start) / 0.18).clamp(0., 1.) as f32;
    if progress < 1. {
        ui.ctx().request_repaint();
    }
    let height = (ui.available_height() - 42.).max(150.);
    egui::ScrollArea::vertical()
        .id_salt(("code", file))
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.set_min_height(height);
            ui.spacing_mut().interact_size.y = 16.;
            ui.spacing_mut().item_spacing.y = 3.;
            let p = Palette::of(ui.ctx().style().visuals.dark_mode);
            let digits = source.lines().count().max(1).to_string().len();
            let gutter = ui
                .painter()
                .layout_no_wrap("0".repeat(digits), FontId::monospace(13.), p.mint)
                .size()
                .x
                .ceil()
                + 2.;
            for (index, line) in source.lines().enumerate() {
                let fg = if line.trim_start().starts_with('#') {
                    p.mint
                } else {
                    p.terminal_text
                };
                ui.horizontal_top(|ui| {
                    ui.allocate_ui_with_layout(
                        egui::vec2(gutter, 16.),
                        Layout::right_to_left(Align::Min),
                        |ui| {
                            ui.set_min_width(gutter);
                            ui.add(
                                egui::Label::new(
                                    RichText::new((index + 1).to_string())
                                        .monospace()
                                        .color(p.terminal_gutter),
                                )
                                .extend()
                                .selectable(false),
                            );
                        },
                    );
                    ui.add(
                        egui::Label::new(
                            RichText::new(if line.is_empty() { " " } else { line })
                                .monospace()
                                .color(mix(p.muted, fg, 0.5 + 0.5 * progress)),
                        )
                        .wrap()
                        .selectable(true),
                    );
                });
            }
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, PointerButton, RawInput};

    #[test]
    fn hover_animates_text_without_moving_the_hit_target() {
        let ctx = egui::Context::default();
        let draw = |time, events| {
            let mut rect = egui::Rect::NOTHING;
            let output = ctx.run(
                RawInput {
                    time: Some(time),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        rect = ui.add(button("Export", Tone::Primary)).rect
                    });
                },
            );
            let font_size = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(t) = &shape.shape
                        && t.galley.job.text == "Export"
                    {
                        return Some(t.galley.job.sections[0].format.font_id.size);
                    }
                    None
                })
                .unwrap();
            (rect, font_size)
        };
        let (rect, initial) = draw(0., vec![]);
        draw(0.01, vec![Event::PointerMoved(rect.center())]);
        let (mid_rect, mid) = draw(0.07, vec![]);
        let (end_rect, end) = draw(0.25, vec![]);
        assert_eq!(rect, mid_rect);
        assert_eq!(rect, end_rect);
        assert!(initial < mid && mid < end);
    }

    #[test]
    fn search_filters_then_commits_with_keyboard_and_dismisses_empty_results() {
        let ctx = egui::Context::default();
        let mut list = SearchList::default();
        let entries = [
            ("J-Link", ""),
            ("stlink-v1.cfg", ""),
            ("stlink-v2.cfg", ""),
            ("校验固件", "verify"),
        ];
        let mut frame = |events| {
            let mut picked = None;
            let _ = ctx.run(
                RawInput {
                    events,
                    screen_rect: Some(egui::Rect::from_min_size(
                        egui::Pos2::ZERO,
                        egui::vec2(500., 400.),
                    )),
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        if let Some(index) =
                            list.show(ui, "hardware", "", "搜索", entries.into_iter())
                        {
                            picked = Some(index);
                        }
                    });
                },
            );
            picked
        };
        let pos = egui::pos2(48., 22.);
        let click = |pressed| Event::PointerButton {
            pos,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let key = |key| Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        };
        frame(vec![]);
        for (query, arrow, expected) in [
            ("ST-LINK", true, Some(2)),
            ("verIFy", false, Some(3)),
            ("missing", false, None),
        ] {
            frame(vec![Event::PointerMoved(pos), click(true)]);
            frame(vec![click(false)]);
            frame(vec![Event::Text(query.into())]);
            if arrow {
                frame(vec![key(Key::ArrowDown)]);
            }
            assert_eq!(frame(vec![key(Key::Enter)]), expected);
            frame(vec![key(Key::Escape)]);
        }
    }
}
