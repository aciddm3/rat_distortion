pub trait DbToGain{
    fn from_db_to_gain (self) -> f32;
}

impl DbToGain for f32 {
    fn from_db_to_gain (self) -> f32 {
        10f32.powf(self/20.0)
    }
}