#[derive(Debug, Clone, Copy)]
pub struct SoftClipper {
    pub knee: f32,
}

impl SoftClipper {
    #[inline]
    pub fn process(&self, input: f32) -> f32 {
        //if input == 0.0 {return 0.0;}
        let soften = input.signum() * (1.0 - (-input.abs() / self.knee).exp());
        if soften.abs() > 0.97 {
            return soften.signum() * (0.97 + (soften.abs() - 0.97).tanh() * 0.03);
        }
        soften
    }
}