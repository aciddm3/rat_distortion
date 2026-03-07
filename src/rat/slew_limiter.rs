#[derive(Debug, Clone, Copy)]
pub struct SlewLimiter {
    last_output: f32,
    max_delta: f32,
}

impl SlewLimiter {
    pub fn new(slew_rate_v_per_s: f32, sample_rate: f32) -> Self {
        Self {
            last_output: 0.0,
            max_delta: slew_rate_v_per_s / sample_rate,
        }
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let diff = input - self.last_output;
        
        let clamped_diff = diff.clamp(-self.max_delta, self.max_delta);
        
        let output = self.last_output + clamped_diff;
        self.last_output = output;
        output
    }
}