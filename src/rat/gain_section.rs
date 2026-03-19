#[derive(Debug, Clone, Copy)]
pub struct GainSection {
    pub plain_gain: f32,
}

impl GainSection {
    #[inline]
    pub fn process(&self, input: f32) -> f32 {
		self.plain_gain * input
	}
}
