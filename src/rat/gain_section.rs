#[derive(Debug, Clone, Copy)]
pub struct GainSection {
    pub gain_in_db: f32,
}

impl GainSection {
    pub fn process(&self, input: f32) -> f32 {
		db_to_gain(self.gain_in_db) * input
	}
}

#[inline]
fn db_to_gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}
