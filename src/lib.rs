use core::num;
use std::num::NonZero;

use nih_plug::plugin::Plugin;
use nih_plug::prelude::*;

use crate::rat::Rat;
use crate::utils::DbToGain;

mod gui;
mod rat;
mod utils;

impl Plugin for rat::Rat {
    const NAME: &'static str = "Simplest Rat Emulation";

    const VENDOR: &'static str = "Gemma";

    const URL: &'static str = "https:\\emulator/rat";

    const EMAIL: &'static str = "None";

    const VERSION: &'static str = env!("CARGO_PKG_VERSION");

    const AUDIO_IO_LAYOUTS: &'static [nih_plug::prelude::AudioIOLayout] = &[AudioIOLayout {
        main_input_channels: NonZero::new(1),
        main_output_channels: NonZero::new(1),
        aux_input_ports: &[],
        aux_output_ports: &[],
        names: PortNames::const_default(),
    }];

    type SysExMessage = ();
    type BackgroundTask = ();

    fn params(&self) -> std::sync::Arc<dyn nih_plug::prelude::Params> {
        self.params.clone()
    }

    fn initialize(
        &mut self,
        audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let params = self.params.clone();
        let num_channels = match audio_io_layout.main_input_channels {
            Some(val) => val.get(),
            None => 1,
        } as usize;
        *self = Rat::new(buffer_config.sample_rate, 4, num_channels);
        self.params = params;
        true
    }

    fn process(
        &mut self,
        buffer: &mut nih_plug::prelude::Buffer,
        _aux: &mut nih_plug::prelude::AuxiliaryBuffers,
        _context: &mut impl nih_plug::prelude::ProcessContext<Self>,
    ) -> nih_plug::prelude::ProcessStatus {
        let num_samples = buffer.samples();
        let znam = self.oversampling as f32 - 1.0;
        let mut out_acc = 0.0;
        for index in 0..num_samples - 1 {
            let (distortion_amount, filter, volume, dry_wet) = (
                self.params.dist.smoothed.next(),
                self.params.filter.smoothed.next(),
                self.params.vol.smoothed.next().from_db_to_gain(), // trait для этого метода реализован в отдельном файле
                self.params.dry_wet.smoothed.next(),
            );

            self.gain_section
                .iter_mut()
                .for_each(|s| s.gain_in_db = distortion_amount);

            self.tone_filter
                .iter_mut()
                .for_each(|s| s.set_filter_value(filter));

            let (dry_level, wet_level) = (dry_wet.cos(), dry_wet.sin());

            for (channel_idx, channel) in buffer.as_slice().iter_mut().enumerate() {
                for jndex in 0..self.oversampling {
                    let mut wet = jndex as f32 / znam * (channel[index + 1] - channel[index])
                        + channel[index];

                    wet = self.hp_filter[channel_idx].process(wet);
                    wet = self.gain_section[channel_idx].process(wet);
                    wet = self.slew_limiter[channel_idx].process(wet);
                    wet = self.clipper[channel_idx].process(wet);
                    wet /= self.clipper[channel_idx].knee; //Normalization
                    wet = self.tone_filter[channel_idx].process(wet);
                    wet = self.anti_al_filter1[channel_idx].process(wet);
                    wet = self.anti_al_filter2[channel_idx].process(wet);
                    out_acc += wet;
                }
                channel[index] = out_acc / self.oversampling as f32 * volume * wet_level
                    + channel[index] * dry_level;
                out_acc = 0.0;
            }
        }
        {
            // for num_samples - 1, так как это отдельный случай
            let (distortion_amount, filter, volume, dry_wet) = (
                self.params.dist.smoothed.next(), // преобразование не нужно, так как GainSection работает именно с дБ
                self.params.filter.smoothed.next(),
                self.params.vol.smoothed.next().from_db_to_gain(),
                self.params.dry_wet.smoothed.next(), // Изменил параметр так,
                                                     // чтобы его максимум был FRAC_PI_2,
                                                     // чтобы каждый раз не денормировать аргумент синуса и косинуса
            );
            self.gain_section
                .iter_mut()
                .for_each(|s| s.gain_in_db = distortion_amount);

            self.tone_filter
                .iter_mut()
                .for_each(|s| s.set_filter_value(filter));
            let (dry_level, wet_level) = (dry_wet.cos(), dry_wet.sin());

            for (channel_idx, channel) in buffer.as_slice().iter_mut().enumerate() {
                for _jndex in 0..self.oversampling {
                    let mut wet = channel[num_samples - 1];

                    wet = self.hp_filter[channel_idx].process(wet);
                    wet = self.gain_section[channel_idx].process(wet);
                    wet = self.slew_limiter[channel_idx].process(wet);
                    wet = self.clipper[channel_idx].process(wet);
                    wet /= self.clipper[channel_idx].knee; //Normalization
                    wet = self.tone_filter[channel_idx].process(wet);
                    wet = self.anti_al_filter1[channel_idx].process(wet);
                    wet = self.anti_al_filter2[channel_idx].process(wet);
                    out_acc += wet;
                }
                channel[num_samples - 1] = out_acc / self.oversampling as f32 * volume * wet_level
                    + channel[num_samples - 1] * dry_level;
                out_acc = 0.0;
            }
        }
        ProcessStatus::Normal
    }

    fn editor(&mut self, async_executor: AsyncExecutor<Self>) -> Option<Box<dyn Editor>> {
        self.create_gui(async_executor)
    }
}

impl Vst3Plugin for Rat {
    const VST3_CLASS_ID: [u8; 16] = [23, 65, 12, 82, 56, 82, 45, 98, 95, 14, 63, 85, 5, 7, 98, 88]; // generated randomly

    const VST3_SUBCATEGORIES: &'static [Vst3SubCategory] =
        &[Vst3SubCategory::Distortion, Vst3SubCategory::Mono];
}

nih_export_vst3!(Rat);
