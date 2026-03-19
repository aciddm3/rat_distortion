use nih_plug::params::FloatParam;
use nih_plug::prelude::*;
use nih_plug_derive::Params;
use std::f32::consts::FRAC_PI_2;

#[derive(Params)]
pub struct RatParams {
    #[id = "dist"]
    pub dist: FloatParam,
    #[id = "filter"]
    pub filter: FloatParam,
    #[id = "volume"]
    pub vol: FloatParam,
    #[id = "dry_wet"]
    pub dry_wet: FloatParam,
}

impl Default for RatParams {
    fn default() -> Self {
        Self {
            dist: FloatParam::new(
                "Distortion",
                0.0,
                FloatRange::Linear {
                    min: 0.0,
                    max: 60.0,
                },
            ),
            filter: FloatParam::new("Filter", 6.0, FloatRange::Linear { min: 0.0, max: 6.0 }),
            vol: FloatParam::new(
                "Volume",
                0.0,
                FloatRange::Linear {
                    min: -60.0,
                    max: 20.0,
                },
            ),
            dry_wet: FloatParam::new(
                "Blend",
                FRAC_PI_2,
                FloatRange::Linear { min: 0.0, max: FRAC_PI_2 },
            ),
        }
    }
}
