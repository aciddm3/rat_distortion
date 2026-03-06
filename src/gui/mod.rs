use nih_plug::editor::Editor;
use nih_plug::prelude::*;
use nih_plug_egui::{
    create_egui_editor,
    egui::{self, vec2, CentralPanel, Color32, RichText},
};

use crate::gui::param_knob::ParamKnob;

mod param_knob;

impl crate::rat::Rat {
    pub fn create_gui(&mut self, async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        let params = self.params.clone();
        create_egui_editor(
            self.editor_state.clone(),
            (),
            |_ctx, _data| {},
            move |egui_ctx, setter, _data| {
                CentralPanel::default().show(egui_ctx, |ui| {
                    ui.columns(3, |col| {
                        col[0].vertical_centered(|ui| {
                            let size = vec2(ui.available_width(), ui.available_width());
                            ui.label("DIST");
                            ui.add_sized(
                                size,
                                ParamKnob {
                                    setter,
                                    color: Color32::WHITE,
                                    param: &params.dist,
                                },
                            );
                        });
                        col[1].vertical_centered(|ui| {
                            let size = vec2(ui.available_width(), ui.available_width());
                            ui.label("FILTER");
                            ui.add_sized(
                                size,
                                ParamKnob {
                                    setter,
                                    color: Color32::WHITE,
                                    param: &params.filter,
                                },
                            );
                            ui.label(RichText::new("RAT").heading().size(28.0));
                            ui.label("DRY/WET");
                            ui.add_sized(
                                size,
                                ParamKnob {
                                    setter,
                                    color: Color32::WHITE,
                                    param: &params.dry_wet,
                                },
                            );
                        });
                        col[2].vertical_centered(|ui| {
                            let size = vec2(ui.available_width(), ui.available_width());
                            ui.label("VOLUME");
                            ui.add_sized(
                                size,
                                ParamKnob {
                                    setter,
                                    color: Color32::WHITE,
                                    param: &params.vol,
                                },
                            );
                        });
                    })
                });
            },
        )
    }
}
