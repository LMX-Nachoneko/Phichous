
#[derive(Debug, Clone)]
pub struct AlignConfig {


    pub search_range_sec: f64,

    pub sampling_interval_sec: f64,




    pub search_center_sec: f64,
}

impl Default for AlignConfig {
    fn default() -> Self {
        Self {
            search_range_sec: 0.30,
            sampling_interval_sec: 0.005,
            search_center_sec: 0.0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct AlignResult {



    pub offset: f64,




    pub correlation: f64,

    pub raw_peak: f64,

    pub note_energy: f64,

    pub audio_energy: f64,

    pub reliable: bool,



    pub correlation_curve: Vec<(f64, f32)>,
}
