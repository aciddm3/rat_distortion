use std::f32::consts::TAU;

#[derive(Debug, Clone, Copy)]
pub struct RatToneFilter {
    prev_output: f32,
    alpha: f32,
    sample_rate: f32,
}

impl RatToneFilter {
    pub fn new(sample_rate: f32) -> Self {
        Self {
            prev_output: 0.0,
            alpha: 1.0,
            sample_rate,
        }
    }

    pub fn set_filter_value(&mut self, value: f32) {
        let cutoff = 30000.0 * 2f32.powf(-value);
        // Дело в том, что:
        // 	filter: FloatParam::new(
        //  	    "Filter",
        //      	6.0,
        //        	nih_plug::prelude::FloatRange::Reversed(FloatRange::Linear { min: 0.0, max: 6.0 }),
        //    		)
        // тут кодируется разница в октавах
        // между 30к и 475 как раз примерно 6 октав
        let normalized_cutoff = TAU * cutoff;
        let znam = (self.sample_rate + normalized_cutoff).max(1e-6);
        self.alpha = normalized_cutoff / znam;
        // переписано с целью оптимизации
        // let dt = 1.0 / self.sample_rate;
        // let rc = 1.0 / (TAU * cutoff);
        // self.alpha = dt / (rc + dt);
    }

    pub fn process(&mut self, input: f32) -> f32 {
        let output = self.prev_output + self.alpha * (input - self.prev_output);
        self.prev_output = output;
        output
    }
}
