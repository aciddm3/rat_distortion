#[derive(Debug, Clone, Copy)]
pub struct SoftClipper {
    pub knee: f32,
}

impl SoftClipper {
    pub fn process(&self, input: f32) -> f32 {
		if input == 0.0 {return 0.0;}
        input.signum() * (1.0 - (-input.abs() / self.knee).exp())
    }
}
