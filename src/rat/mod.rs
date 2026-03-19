use std::sync::Arc;

use nih_plug_egui::EguiState;

mod biquad;
mod clipper;
mod gain_section;
mod hp_filter;
mod interpolation;
mod rat_params;
mod slew_limiter;
mod tone_filter;

pub struct Rat {
    pub params: Arc<rat_params::RatParams>,
    pub sample_rate: f32,
    pub oversampling: usize,
    // модули схемы:
    pub hp_filter: Vec<hp_filter::HighPass>,
    pub gain_section: gain_section::GainSection,
    pub slew_limiter: Vec<slew_limiter::SlewLimiter>,
    pub clipper: Vec<clipper::SoftClipper>,
    pub tone_filter: Vec<tone_filter::RatToneFilter>,
    //anti-al
    pub resamplers: Vec<interpolation::SincResampler>,
    pub anti_al_filter1: Vec<biquad::Biquad>,
    pub anti_al_filter2: Vec<biquad::Biquad>,
    pub decimators : Vec<interpolation::SincDecimator>,
    //gui
    pub editor_state: Arc<nih_plug_egui::EguiState>,
}

impl Rat {
    pub fn new(sample_rate: f32, oversampling: usize, num_channels: usize) -> Self {
        let mut anti_al_filter1 = biquad::Biquad::new();
        let mut anti_al_filter2 = biquad::Biquad::new();
        anti_al_filter1.set_lowpass(sample_rate / 2.0, 0.5412, sample_rate * oversampling as f32);
        anti_al_filter2.set_lowpass(sample_rate / 2.0, 1.3065, sample_rate * oversampling as f32);
        Self {
            params: Arc::new(rat_params::RatParams::default()),
            sample_rate,
            oversampling,
            hp_filter: vec![
                hp_filter::HighPass::new(100.00, sample_rate * oversampling as f32,);
                num_channels
            ],
            gain_section: gain_section::GainSection { plain_gain: 1.0 },
            slew_limiter: vec![
                slew_limiter::SlewLimiter::new(
                    300_000.0,
                    sample_rate * oversampling as f32,
                );
                num_channels
            ],
            clipper: vec![clipper::SoftClipper { knee: 0.15 }; num_channels],
            tone_filter: vec![
                tone_filter::RatToneFilter::new(sample_rate * oversampling as f32,);
                num_channels
            ],
            editor_state: EguiState::from_size(160, 320),
            resamplers: vec![interpolation::SincResampler::new(oversampling, 8); num_channels],
            anti_al_filter1: vec![anti_al_filter1; num_channels],
            anti_al_filter2: vec![anti_al_filter2; num_channels],
            decimators : vec![interpolation::SincDecimator::new(oversampling, 8);num_channels]
        }
    }
}

impl Default for Rat {
    fn default() -> Self {
        Self::new(44100.0, 4, 2)
    }
}
