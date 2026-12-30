use crate::Signal;

pub struct SuperFlux {

    native: Vec<f32>,

    native_dt: f64,

    native_t0: f64,
}

impl SuperFlux {







    pub fn new(pcm: &[f32], sample_rate: u32, window_size: usize, hop_size: usize) -> Self {
        debug_assert!(sample_rate > 0, "sample_rate must be positive");
        debug_assert!(window_size.is_power_of_two(), "window_size must be a power of two");
        debug_assert!(window_size > 0, "window_size must be positive");
        debug_assert!(hop_size > 0, "hop_size must be positive");
        let native_dt = hop_size as f64 / sample_rate as f64;
        let native_t0 = window_size as f64 / sample_rate as f64 / 2.0;

        let mut samples = pcm.to_vec();
        highpass_50hz(&mut samples, sample_rate);


        let filterbank = Filterbank::new(sample_rate, window_size, 24, 30.0, 17000.0, false);


        let (mut spec_frames, frame_rate) = compute_spectrogram(&samples, sample_rate, window_size, hop_size, &filterbank, 1.0, 1.0);

        whiten_spectrogram(&mut spec_frames, (frame_rate * 1.0) as usize);




        let onset = compute_superflux(&spec_frames, 3);


        let _ = frame_rate;
        Self {
            native: onset,
            native_dt,
            native_t0,
        }
    }


    pub fn onset_samples(&self) -> &[f32] {
        &self.native
    }


    pub fn onset_dt(&self) -> f64 {
        self.native_dt
    }


    pub fn onset_t0(&self) -> f64 {
        self.native_t0
    }
}

impl Signal for SuperFlux {
    fn samples(&self, ts: &[f64]) -> Vec<f32> {
        if ts.is_empty() {
            return vec![];
        }
        ts.iter().map(|&t| interpolate(&self.native, self.native_dt, self.native_t0, t)).collect()
    }
}

fn highpass_50hz(samples: &mut [f32], sample_rate: u32) {
    if samples.is_empty() {
        return;
    }



    let dc = samples.iter().take((sample_rate as usize / 10).min(samples.len())).sum::<f32>() / (sample_rate as f32 / 10.0).min(samples.len() as f32);
    for s in &mut *samples {
        *s -= dc;
    }

    let cutoff = 50.0;
    let rc = 1.0 / (2.0 * std::f32::consts::PI * cutoff);
    let dt = 1.0 / sample_rate as f32;
    let alpha = rc / (rc + dt);

    let mut x_prev = samples[0];
    let mut y_prev = 0.0;
    samples[0] = y_prev;
    for s in &mut samples[1..] {
        let x = *s;
        let y = alpha * y_prev + alpha * (x - x_prev);
        *s = y;
        x_prev = x;
        y_prev = y;
    }
}

fn log_frequencies(bands_per_octave: usize, fmin: f32, fmax: f32) -> Vec<f32> {
    let factor = 2.0f32.powf(1.0 / bands_per_octave as f32);
    let a = 440.0f32;

    let mut frequencies = vec![a];


    let mut freq = a;
    while freq <= fmax {
        freq *= factor;
        frequencies.push(freq);
    }


    freq = a;
    while freq >= fmin {
        freq /= factor;
        frequencies.push(freq);
    }

    frequencies.sort_by(|a, b| a.partial_cmp(b).unwrap());
    frequencies
}

pub struct Filterbank {

    pub weights: Vec<Vec<f32>>,
    pub n_bands: usize,
}

impl Filterbank {









    pub fn new(sample_rate: u32, window_size: usize, bands_per_octave: usize, fmin: f32, fmax: f32, equal: bool) -> Self {
        debug_assert!(sample_rate > 0, "sample_rate must be positive");
        debug_assert!(window_size > 0, "window_size must be positive");
        debug_assert!(bands_per_octave > 0, "bands_per_octave must be positive");
        debug_assert!(fmin.is_finite() && fmin > 0.0, "fmin must be finite and positive");
        debug_assert!(fmax.is_finite() && fmax > fmin, "fmax must be finite and greater than fmin");
        let n_fft_bins = window_size / 2;
        let fmax = fmax.min(sample_rate as f32 / 2.0);


        let frequencies = log_frequencies(bands_per_octave, fmin, fmax);
        let factor = (sample_rate as f32 / 2.0) / n_fft_bins as f32;
        let mut bins: Vec<usize> = frequencies.iter().map(|&f| (f / factor).round() as usize).collect();
        bins.sort();
        bins.dedup();
        bins.retain(|&b| b < n_fft_bins);

        let n_bands = bins.len().saturating_sub(2);
        debug_assert!(n_bands >= 3, "cannot create filterbank with less than 3 frequencies");

        let mut weights = vec![vec![0.0f32; n_bands]; n_fft_bins];

        for band in 0..n_bands {
            let start = bins[band];
            let mid = bins[band + 1];
            let stop = bins[band + 2];

            let height = if equal { 2.0 / (stop - start) as f32 } else { 1.0 };


            let n_rise = mid - start;
            for (offset, w) in weights[start..mid].iter_mut().enumerate() {
                w[band] = height * offset as f32 / n_rise as f32;
            }

            let n_fall = stop - mid;
            for (offset, w) in weights[mid..stop].iter_mut().enumerate() {
                w[band] = height * (n_fall - offset) as f32 / n_fall as f32;
            }
        }

        Filterbank { weights, n_bands }
    }



    pub fn apply(&self, magnitude_spectrum: &[f32]) -> Vec<f32> {
        let mut bands = vec![0.0f32; self.n_bands];
        for (b, w) in self.weights.iter().enumerate() {


            for band in 0..self.n_bands {
                bands[band] += magnitude_spectrum[b] * w[band];
            }
        }
        bands
    }
}

pub fn compute_spectrogram(
    samples: &[f32],
    sample_rate: u32,
    window_size: usize,
    hop_size: usize,
    filterbank: &Filterbank,
    mul: f32,
    add: f32,
) -> (Vec<Vec<f32>>, f32) {
    debug_assert!(sample_rate > 0, "sample_rate must be positive");
    debug_assert!(window_size.is_power_of_two(), "window_size must be a power of two");
    debug_assert!(window_size > 0, "window_size must be positive");
    debug_assert!(hop_size > 0, "hop_size must be positive");
    debug_assert!(mul.is_finite(), "mul must be finite");
    debug_assert!(add.is_finite(), "add must be finite");

    use rayon::prelude::*;
    use realfft::RealFftPlanner;
    use std::sync::Arc;

    let num_frames = if samples.len() < window_size {
        0
    } else {
        (samples.len() - window_size) / hop_size + 1
    };


    let n2 = (window_size - 1) as f32;
    let window: Vec<f32> = (0..window_size)
        .map(|n| 0.5 * (1.0 - (2.0 * std::f32::consts::PI * n as f32 / n2).cos()))
        .collect();

    let mut planner = RealFftPlanner::<f32>::new();
    let r2c = Arc::new(planner.plan_fft_forward(window_size));

    let spec_frames: Vec<Vec<f32>> = (0..num_frames)
        .into_par_iter()
        .map(|frame_idx| {
            let start = frame_idx * hop_size;
            let mut windowed: Vec<f32> = samples[start..start + window_size].iter().zip(&window).map(|(&s, &w)| s * w).collect();

            let mut spectrum = r2c.make_output_vec();
            r2c.process(&mut windowed, &mut spectrum).unwrap();


            let magnitude: Vec<f32> = spectrum.iter().map(|c| c.norm()).collect();


            let mut bands = filterbank.apply(&magnitude);


            for v in &mut bands {
                *v = (mul * *v + add).log10();
            }
            bands
        })
        .collect();

    let frame_rate = sample_rate as f32 / hop_size as f32;
    (spec_frames, frame_rate)
}

fn whiten_spectrogram(frames: &mut [Vec<f32>], window_frames: usize) {
    let half = window_frames / 2;
    let n_frames = frames.len();
    if n_frames == 0 {
        return;
    }
    let n_bands = frames[0].len();

    for band in 0..n_bands {

        let mut smoothed = vec![0.0f32; n_frames];
        for (t, s) in smoothed.iter_mut().enumerate() {
            let lo = t.saturating_sub(half);
            let hi = (t + half).min(n_frames - 1);
            let count = (hi - lo + 1) as f32;
            let sum: f32 = frames[lo..=hi].iter().map(|f| f[band]).sum();
            *s = sum / count;
        }

        for t in 0..n_frames {
            frames[t][band] -= smoothed[t];

            frames[t][band] = frames[t][band].max(-120.0);
        }
    }
}

fn compute_superflux(spec_frames: &[Vec<f32>], max_bins: usize) -> Vec<f32> {
    let n_frames = spec_frames.len();
    if n_frames == 0 {
        return vec![];
    }
    let n_bands = spec_frames[0].len();

    let mut onset = vec![0.0f32; n_frames];

    if n_frames <= 1 {
        return onset;
    }



    let half = max_bins / 2;
    let max_spec: Vec<Vec<f32>> = spec_frames
        .iter()
        .map(|frame| {
            (0..n_bands)
                .map(|b| {
                    let lo = b.saturating_sub(half);
                    let hi = (b + half).min(n_bands - 1);
                    frame[lo..=hi].iter().cloned().fold(0.0f32, f32::max)
                })
                .collect()
        })
        .collect();


    for t in 1..n_frames {
        let mut flux = 0.0f32;
        for b in 0..n_bands {
            let diff = spec_frames[t][b] - max_spec[t - 1][b];
            if diff > 0.0 {
                flux += diff;
            }
        }
        onset[t] = flux;
    }

    onset
}

fn interpolate(data: &[f32], dt: f64, t0: f64, t: f64) -> f32 {
    if data.is_empty() {
        return 0.0;
    }
    let idx = (t - t0) / dt;
    if idx < 0.0 {
        return data[0];
    }
    let i = idx as usize;
    if i + 1 >= data.len() {
        return data[data.len() - 1];
    }
    let frac = (idx - i as f64) as f32;
    let a = data[i];
    let b = data[i + 1];
    a + (b - a) * frac
}
