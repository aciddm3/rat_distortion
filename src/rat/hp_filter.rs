use std::f32::consts::TAU;

#[derive(Debug, Default, Clone, Copy)]
pub struct HighPass {
    prev_input: f32,
    prev_output: f32,
    alpha: f32,
    pub sample_rate: f32,
}

impl HighPass {
    pub fn new(cutoff_frequency: f32, sample_rate: f32) -> Self {
        Self {
            prev_input: 0.0,
            prev_output: 0.0,
            alpha: sample_rate / (sample_rate + TAU * cutoff_frequency),
            sample_rate,
        }
    }

    pub fn set_cutoff(&mut self, cutoff_frequency: f32) {
        let div = (self.sample_rate + TAU * cutoff_frequency).max(1e-6);
        self.alpha = self.sample_rate / div;
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let output = self.alpha * (self.prev_output + input - self.prev_input);
        self.prev_input = input;
        self.prev_output = output;
        output
    }
}
