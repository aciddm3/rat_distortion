use std::sync::Arc;

use nih_plug_egui::EguiState;

use crate::rat::tone_filter::RatToneFilter;

mod clipper;
mod gain_section;
mod hp_filter;
mod rat_params;
mod slew_limiter;
mod tone_filter;

pub struct Rat {
    pub params: Arc<rat_params::RatParams>,
    pub sample_rate: f32,
    pub oversampling: usize,
    // модули схемы:
    pub hp_filter: hp_filter::HighPass,
    pub gain_section: gain_section::GainSection,
    pub slew_limiter: slew_limiter::SlewLimiter,
    pub clipper: clipper::SoftClipper,
    pub tone_filter: tone_filter::RatToneFilter,
    // буферы для оверсэмплинга
    pub input_buffer: Vec<f32>,
    //anti-alizing
    pub anti_al_filter : tone_filter::RatToneFilter,
	//gui
    pub editor_state : Arc<nih_plug_egui::EguiState>,
}

impl Rat {
    pub fn new(sample_rate: f32, oversampling: usize, buffer_size: usize) -> Self {
        let mut anti_al_filter = RatToneFilter::new(sample_rate * oversampling as f32);
        anti_al_filter.set_filter_value( (60_000.0 / sample_rate).log2());
        Self {
            params: Arc::new(rat_params::RatParams::default()),
            sample_rate,
            oversampling,
            hp_filter: hp_filter::HighPass::new(100.00, sample_rate * oversampling as f32),
            gain_section: gain_section::GainSection { gain_in_db: 0.0 },
            slew_limiter: slew_limiter::SlewLimiter::new(
                300_000.0,
                sample_rate * oversampling as f32,
            ),
            clipper: clipper::SoftClipper { knee: 0.15 },
            tone_filter: tone_filter::RatToneFilter::new(sample_rate * oversampling as f32),
            input_buffer: Vec::with_capacity(buffer_size * oversampling),
			editor_state : EguiState::from_size(160, 320),
            anti_al_filter,
        }
    }
}

impl Default for Rat {
    fn default() -> Self {
        Self::new(44100.0, 4, 2048)
    }
}
