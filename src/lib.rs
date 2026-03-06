use std::f32::consts::FRAC_PI_2;
use std::num::NonZero;

use nih_plug::plugin::Plugin;
use nih_plug::prelude::*;

use crate::rat::Rat;

mod gui;
mod rat;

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
        _audio_io_layout: &AudioIOLayout,
        buffer_config: &BufferConfig,
        _context: &mut impl InitContext<Self>,
    ) -> bool {
        let params = self.params.clone();
        *self = Rat::new(
            buffer_config.sample_rate,
            4,
            buffer_config.max_buffer_size as usize,
        );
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

        for samples in buffer.as_slice() {
            self.input_buffer.clear();
            let mut out_acc = 0.0;
            let znam = self.oversampling as f32 - 1.0;
            for index in 0..num_samples - 1 {
                for jndex in 0..self.oversampling {
                    let val = samples[index]
                        + (samples[index + 1] - samples[index]) * jndex as f32 / znam;
                    self.input_buffer.push(val);
                }
            }

            for _ in 0..self.oversampling {
                self.input_buffer.push(samples[num_samples - 1]);
            }

            let (mut distortion_amount, mut filter, mut volume, mut dry_wet) = (0.0, 0.0, 0.0, 0.0);

            for (index, x) in self.input_buffer.iter().enumerate() {
                let mut wet = *x;
                if index % self.oversampling == 0 {
                    (distortion_amount, filter, volume, dry_wet) = (
                        10f32.powf(self.params.dist.smoothed.next() / 20.0),
                        self.params.filter.smoothed.next(),
                        10f32.powf(self.params.vol.smoothed.next() / 20.0),
                        self.params.dry_wet.smoothed.next() * FRAC_PI_2,
                    );
                }
                self.gain_section.gain_in_db = distortion_amount;
                self.tone_filter.set_filter_value(filter);

                wet = self.hp_filter.process(wet);
                wet = self.gain_section.process(wet);
                wet = self.slew_limiter.process(wet);
                wet = self.clipper.process(wet);
                wet /= self.clipper.knee; //Normalization
                wet = self.tone_filter.process(wet);
                wet = self.anti_al_filter.process(wet);
                out_acc += wet;

                if index % self.oversampling == self.oversampling-1 {
                    let avg_val = out_acc
                        / self.oversampling as f32;
                    out_acc = 0.0;
                    let index_offset = index / self.oversampling;
                    samples[index_offset] =
                        avg_val * volume * dry_wet.sin() + samples[index_offset] * dry_wet.cos();
                }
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
