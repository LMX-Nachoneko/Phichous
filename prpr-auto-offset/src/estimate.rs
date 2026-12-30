use crate::{AlignConfig, AlignResult, Signal};

const RELIABILITY_THRESHOLD: f64 = 0.2;

struct CorrelationStats {
    values: Vec<f32>,
    best_lag: usize,
    best_value: f32,
    raw_peak: f64,
    note_energy: f64,
    audio_energy: f64,
}

fn normalized_cross_correlation(note: &[f32], audio: &[f32], max_lag_bins: usize) -> CorrelationStats {
    let n = note.len().min(audio.len());
    if n == 0 {
        return CorrelationStats {
            values: vec![],
            best_lag: 0,
            best_value: 0.0,
            raw_peak: 0.0,
            note_energy: 0.0,
            audio_energy: 0.0,
        };
    }

    let norm_a = note.iter().map(|&v| (v as f64).powi(2)).sum::<f64>();
    let norm_b = audio.iter().map(|&v| (v as f64).powi(2)).sum::<f64>();
    let denom = (norm_a * norm_b).sqrt();

    let mut best_lag = max_lag_bins;
    let mut best_val = f32::NEG_INFINITY;
    let mut best_raw = 0.0;
    let mut corr = Vec::with_capacity(2 * max_lag_bins + 1);

    for lag_offset in 0..=2 * max_lag_bins {
        let lag = lag_offset as isize - max_lag_bins as isize;
        let mut dot = 0.0f64;

        (0..n).for_each(|i| {
            let j = i as isize + lag;
            if j >= 0 && j < audio.len() as isize {
                let av = note[i] as f64;
                let bv = audio[j as usize] as f64;
                dot += av * bv;
            }
        });

        let value = if denom > 0.0 { (dot / denom).clamp(0.0, 1.0) as f32 } else { 0.0 };
        corr.push(value);
        if value > best_val {
            best_val = value;
            best_lag = lag_offset;
            best_raw = dot;
        }
    }

    CorrelationStats {
        values: corr,
        best_lag,
        best_value: best_val,
        raw_peak: best_raw,
        note_energy: norm_a,
        audio_energy: norm_b,
    }
}

fn build_ts_grid(t_min: f64, t_max: f64, dt: f64) -> Vec<f64> {
    let n = ((t_max - t_min) / dt).ceil() as usize + 1;
    (0..n).map(|i| t_min + i as f64 * dt).collect()
}

pub fn estimate<A: Signal, N: Signal>(audio: &A, note: &N, duration_sec: f64) -> AlignResult {
    estimate_with(audio, note, duration_sec, &AlignConfig::default())
}

pub fn estimate_with<A: Signal, N: Signal>(audio: &A, note: &N, duration_sec: f64, config: &AlignConfig) -> AlignResult {
    debug_assert!(duration_sec.is_finite(), "duration_sec must be finite");
    debug_assert!(config.search_range_sec.is_finite(), "search_range_sec must be finite");
    debug_assert!(config.search_range_sec >= 0.0, "search_range_sec must be non-negative");
    debug_assert!(config.sampling_interval_sec.is_finite(), "sampling_interval_sec must be finite");
    debug_assert!(config.sampling_interval_sec > 0.0, "sampling_interval_sec must be positive");
    debug_assert!(config.search_center_sec.is_finite(), "search_center_sec must be finite");

    if duration_sec <= 0.0 {
        return AlignResult {
            offset: 0.0,
            correlation: 0.0,
            raw_peak: 0.0,
            note_energy: 0.0,
            audio_energy: 0.0,
            reliable: false,
            correlation_curve: Vec::new(),
        };
    }


    let t_min = config.search_center_sec - config.search_range_sec;
    let t_max = config.search_center_sec + duration_sec + config.search_range_sec;
    let ts = build_ts_grid(t_min, t_max, config.sampling_interval_sec);


    let audio_samples = audio.samples(&ts);







    let note_ts: Vec<f64> = ts.iter().map(|&t| t - config.search_center_sec).collect();
    let note_samples = note.samples(&note_ts);

    if audio_samples.is_empty() || note_samples.is_empty() {
        return AlignResult {
            offset: 0.0,
            correlation: 0.0,
            raw_peak: 0.0,
            note_energy: 0.0,
            audio_energy: 0.0,
            reliable: false,
            correlation_curve: Vec::new(),
        };
    }


    let max_lag_bins = (config.search_range_sec / config.sampling_interval_sec).ceil() as usize;
    let stats = normalized_cross_correlation(&note_samples, &audio_samples, max_lag_bins);


    let best_lag_sec = (stats.best_lag as isize - max_lag_bins as isize) as f64 * config.sampling_interval_sec;
    let offset = config.search_center_sec + best_lag_sec;


    let correlation_curve: Vec<(f64, f32)> = stats
        .values
        .iter()
        .enumerate()
        .map(|(i, &v)| {
            let lag = (i as isize - max_lag_bins as isize) as f64 * config.sampling_interval_sec;
            (config.search_center_sec + lag, v)
        })
        .collect();

    AlignResult {
        offset,
        correlation: stats.best_value as f64,
        raw_peak: stats.raw_peak,
        note_energy: stats.note_energy,
        audio_energy: stats.audio_energy,
        reliable: stats.best_value as f64 > RELIABILITY_THRESHOLD,
        correlation_curve,
    }
}
