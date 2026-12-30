

use bitflags::bitflags;
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};

mod grading;
pub use grading::JudgeGrading;
mod timing;
pub use timing::JudgeTiming;
mod phigros;
pub use phigros::PhigrosRules;
mod mania;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JudgeAlgorithm {
    #[default]
    Phichous,
    Phigros,
}
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

pub static TIPS: Lazy<Vec<String>> = Lazy::new(|| include_str!("tips.txt").split('\n').map(str::to_owned).collect());

static OFFSET_DELTA_PENDING: AtomicBool = AtomicBool::new(false);
static PENDING_OFFSET_DELTA: AtomicU32 = AtomicU32::new(0);

pub fn request_offset_delta(delta: f32) {
    if delta != 0. {
        PENDING_OFFSET_DELTA.store(delta.to_bits(), Ordering::Relaxed);
        OFFSET_DELTA_PENDING.store(true, Ordering::Relaxed);
    }
}

pub fn take_offset_delta() -> Option<f32> {
    if OFFSET_DELTA_PENDING.swap(false, Ordering::Relaxed) {
        Some(f32::from_bits(PENDING_OFFSET_DELTA.load(Ordering::Relaxed)))
    } else {
        None
    }
}

#[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq, Debug)]
pub enum HealthBarColor {
    #[default]
    White,
    Green,
    Blue,
    Red,
    Golden,
    Rainbow,
}

impl HealthBarColor {
    pub const ALL: [HealthBarColor; 6] = [Self::White, Self::Green, Self::Blue, Self::Red, Self::Golden, Self::Rainbow];


    pub fn rgb(self) -> (f32, f32, f32) {
        match self {
            Self::White => (1., 1., 1.),
            Self::Green => (0.35, 0.85, 0.45),
            Self::Blue => (0.4, 0.65, 1.),
            Self::Red => (1., 0.42, 0.42),
            Self::Golden => (1., 0.85, 0.35),
            Self::Rainbow => (0.8, 0.55, 1.),
        }
    }


    pub fn next(self) -> Self {
        let i = Self::ALL.iter().position(|it| *it == self).unwrap_or(0);
        Self::ALL[(i + 1) % Self::ALL.len()]
    }
}

bitflags! {
    #[derive(Clone, Copy, Default, Deserialize, Serialize, PartialEq, Eq, Debug)]
    #[serde(transparent)]
    pub struct Mods: i32 {
        const AUTOPLAY = 0x0001;
        const FLIP_X = 0x0002;
        const FADE_OUT = 0x0004;
        const FADE_IN = 0x0008;
        const NIGHTCORE = 0x0010;
        const RAINBOW = 0x0020;
        const NO_SHADER = 0x0040;
        const INSTANT_DEATH_AP = 0x0080;
        const INSTANT_DEATH_FC = 0x0100;


        const STRICT_JUDGE = 0x0200;


        const FULLSCREEN_JUDGE = 0x0400;


        const NO_FAIL = 0x0800;





        const NO_COMBO_SCORE = 0x1000;

        const PERFECT_SOUND = 0x2000;
        const NOTE_TAP = 0x4000;
        const NOTE_DRAG = 0x8000;
        const NOTE_FLICK = 0x10000;
        const NOTE_BEHAVIOR = Self::NOTE_TAP.bits() | Self::NOTE_DRAG.bits() | Self::NOTE_FLICK.bits();

        const UNRATED = Self::AUTOPLAY.bits()
            | Self::NO_SHADER.bits()
            | Self::FULLSCREEN_JUDGE.bits()
            | Self::NO_FAIL.bits()
            | Self::NO_COMBO_SCORE.bits()
            | Self::PERFECT_SOUND.bits()
            | Self::NOTE_BEHAVIOR.bits();
    }
}

impl Mods {
    pub fn note_behavior(self) -> crate::practice::NoteBehavior {
        use crate::practice::NoteBehavior::*;
        if self.contains(Self::NOTE_TAP) {
            Tap
        } else if self.contains(Self::NOTE_DRAG) {
            Drag
        } else if self.contains(Self::NOTE_FLICK) {
            Flick
        } else {
            Original
        }
    }
    pub fn cycle_note_behavior(&mut self) {
        use crate::practice::NoteBehavior::*;
        let next = self.note_behavior().next();
        self.remove(Self::NOTE_BEHAVIOR);
        self.insert(match next {
            Original => Self::empty(),
            Tap => Self::NOTE_TAP,
            Drag => Self::NOTE_DRAG,
            Flick => Self::NOTE_FLICK,
        });
    }
    pub fn toggle_mod(&mut self, flag: Mods) {
        if self.contains(flag) {
            self.remove(flag);
        } else {
            for &conflict in Mods::conflicts(flag) {
                self.remove(conflict);
            }
            self.insert(flag);
        }
    }
    fn conflicts(flag: Mods) -> &'static [Mods] {
        match flag {
            Mods::FADE_IN => &[Mods::FADE_OUT],
            Mods::FADE_OUT => &[Mods::FADE_IN],
            Mods::INSTANT_DEATH_AP => &[Mods::INSTANT_DEATH_FC, Mods::NO_FAIL],
            Mods::INSTANT_DEATH_FC => &[Mods::INSTANT_DEATH_AP, Mods::NO_FAIL],
            Mods::NO_FAIL => &[Mods::INSTANT_DEATH_AP, Mods::INSTANT_DEATH_FC],
            _ => &[],
        }
    }
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(default)]
#[serde(rename_all = "camelCase")]
pub struct Config {
    pub judge_algorithm: JudgeAlgorithm,
    pub judge_timing: JudgeTiming,
    pub judge_grading: JudgeGrading,
    pub phigros_rules: PhigrosRules,

    pub font_size: usize,

    pub theoretical_score: bool,
    pub uniform_loudness: bool,
    pub loudness: f32,
    pub fixed_background: bool,
    pub background_dim: f32,
    pub hide_upper_color: u32,
    pub hide_lower_color: u32,
    pub hide_upper_image: Option<String>,
    pub hide_lower_image: Option<String>,
    #[serde(rename = "adjust_time_new")]
    pub adjust_time: bool,
    pub aggressive: bool,

    pub block_area_simple: bool,
    pub menu_playlist: Option<String>,
    pub noise_glow: bool,
    pub noise_refraction: bool,

    pub shader_pre_render: bool,
    pub ap_fc_indicator: bool,
    pub aspect_ratio: Option<f32>,
    pub audio_buffer_size: Option<u32>,
    pub chart_debug: bool,

    pub chart_debug_line: bool,

    pub chart_debug_note: bool,
    pub disable_effect: bool,
    pub double_click_to_pause: bool,
    pub double_hint: bool,
    pub fullscreen_mode: bool,
    pub fxaa: bool,

    pub hp_mode: bool,

    pub hp_amount: f32,

    pub hp_height: f32,

    pub hp_width: f32,

    pub hp_scale: f32,

    pub hp_color: HealthBarColor,


    pub late_leniency_ms: f32,

    pub drag_protect: bool,

    pub flick_protect: bool,

    pub combo_text: String,

    pub ending_judge_chart: bool,

    pub hold_tail_judge: bool,

    pub ui_accent: String,

    pub ui_surface: String,

    pub show_fps: bool,

    pub fps_position: u8,

    pub desktop_fps_limit: u16,

    pub preferred_refresh_rate: u16,

    pub auto_retry: f32,

    pub retry_lead: f32,

    pub practice_ramp: bool,
    #[serde(default)]
    pub practice: crate::practice::Options,
    #[serde(skip)]
    pub practice_active: bool,
    #[serde(skip)]
    pub practice_local_path: Option<String>,
    #[serde(skip)]
    pub practice_multiplier: f64,

    pub practice_speed_start: f32,

    pub practice_speed_step: f32,
    pub interactive: bool,
    pub lim_bad_ms: f32,
    pub lim_good_ms: f32,
    pub lim_perfect_plus_ms: f32,
    pub lim_perfect_ms: f32,
    pub mods: Mods,


    pub api_url: String,

    pub web_url: String,

    pub status_url: String,
    pub note_scale: f32,
    pub offline_mode: bool,
    pub offset: f32,
    pub particle: bool,
    pub player_name: String,
    pub player_rks: f32,
    pub preferred_sample_rate: Option<u32>,
    pub res_pack_path: Option<String>,
    pub sample_count: u32,
    pub show_acc: bool,
    pub show_judgement_details: bool,
    pub show_perfect_combo: bool,
    pub show_avg_fps: bool,
    pub speed: f32,
    pub touch_debug: bool,

    pub touch_point_color: u32,

    pub touch_point_alpha: f32,

    pub touch_point_size: f32,
    pub use_keyboard: bool,


    pub flow_speed: f32,


    pub fade_strength: f32,

    pub offset_indicator: bool,
    pub volume_bgm: f32,
    pub volume_music: f32,
    pub volume_sfx: f32,

    autoplay: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct JudgeWindows {
    pub perfect_plus: f64,
    pub perfect: f64,
    pub good: f64,
    pub bad: f64,

    pub fullscreen: bool,
    pub grading: JudgeGrading,
    pub extended: [f64; 3],
    pub extended_early: [f64; 3],
    pub extended_late: [f64; 3],
    pub early: [f64; 4],
    pub late: [f64; 4],
}

impl JudgeWindows {

    pub fn for_offset(&self, offset: f64) -> Self {
        let [perfect_plus, perfect, good, bad] = if offset > 0. { self.late } else { self.early };
        Self {
            perfect_plus,
            perfect,
            good,
            bad,
            extended: if offset > 0. { self.extended_late } else { self.extended_early },
            ..*self
        }
    }
    pub fn acceptance(&self) -> f64 {
        if self.grading.detailed {
            self.extended[2]
        } else {
            self.good
        }
    }
    pub fn early_acceptance(&self) -> f64 {
        self.for_offset(-1.).acceptance()
    }
    pub fn late_acceptance(&self) -> f64 {
        self.for_offset(1.).acceptance()
    }
    pub fn refresh_maxima(&mut self) {
        self.extended = std::array::from_fn(|i| self.extended_early[i].max(self.extended_late[i]));
        [self.perfect_plus, self.perfect, self.good, self.bad] = std::array::from_fn(|i| self.early[i].max(self.late[i]));
    }
    pub fn add_frame_pad(&mut self, pad: f64) {
        for side in [&mut self.early, &mut self.late] {
            for v in &mut side[1..] {
                *v += pad;
            }
        }
        for side in [&mut self.extended_early, &mut self.extended_late] {
            for v in side {
                *v += pad;
            }
        }
        self.refresh_maxima();
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            judge_algorithm: JudgeAlgorithm::Phichous,
            judge_timing: JudgeTiming::default(),
            judge_grading: JudgeGrading::default(),
            phigros_rules: PhigrosRules::default(),
            font_size: 2,
            theoretical_score: false,
            uniform_loudness: false,
            loudness: 1.,
            fixed_background: false,
            background_dim: 0.60,
            hide_upper_color: 0,
            hide_lower_color: 0,
            hide_upper_image: None,
            hide_lower_image: None,
            adjust_time: false,
            aggressive: true,
            block_area_simple: false,
            menu_playlist: None,
            noise_glow: true,
            noise_refraction: true,
            shader_pre_render: false,
            ap_fc_indicator: true,
            aspect_ratio: None,
            audio_buffer_size: None,
            chart_debug: false,
            chart_debug_line: false,
            chart_debug_note: false,
            disable_effect: false,
            double_click_to_pause: true,
            double_hint: true,
            fxaa: false,
            hp_mode: false,
            hp_amount: 1.0,
            hp_height: 1.0,
            hp_width: 0.6,
            hp_scale: 1.0,
            hp_color: HealthBarColor::default(),
            late_leniency_ms: 0.,
            drag_protect: false,
            flick_protect: false,
            flow_speed: 1.,
            fade_strength: 0.,
            offset_indicator: true,
            combo_text: "COMBO".to_owned(),
            ending_judge_chart: false,
            hold_tail_judge: false,
            ui_accent: "2196f3".to_owned(),
            ui_surface: "2a323c".to_owned(),
            show_fps: false,
            fps_position: 0,
            desktop_fps_limit: 0,
            preferred_refresh_rate: 120,
            auto_retry: 0.,
            retry_lead: 0.,
            practice_ramp: false,
            practice: Default::default(),
            practice_active: false,
            practice_local_path: None,
            practice_multiplier: 1.,
            practice_speed_start: 0.7,
            practice_speed_step: 0.1,
            interactive: true,
            lim_bad_ms: (crate::judge::LIMIT_BAD * 1000.) as f32,
            lim_good_ms: (crate::judge::LIMIT_GOOD * 1000.) as f32,
            lim_perfect_plus_ms: (crate::judge::LIMIT_PERFECT_PLUS * 1000.) as f32,
            lim_perfect_ms: (crate::judge::LIMIT_PERFECT * 1000.) as f32,
            mods: Mods::default(),
            api_url: String::new(),
            web_url: String::new(),
            status_url: String::new(),
            note_scale: 1.0,
            offline_mode: false,
            fullscreen_mode: false,
            offset: 0.,
            particle: true,
            player_name: "Mivik".to_string(),
            player_rks: 15.,
            preferred_sample_rate: None,
            res_pack_path: None,
            sample_count: 1,
            show_acc: false,
            show_judgement_details: false,
            show_perfect_combo: false,
            show_avg_fps: false,
            speed: 1.,
            touch_debug: false,
            touch_point_color: 0xff3b30,
            touch_point_alpha: 0.4,
            touch_point_size: 0.04,
            use_keyboard: false,
            volume_music: 1.,
            volume_sfx: 1.,
            volume_bgm: 1.,

            autoplay: None,
        }
    }
}

impl Config {


    pub fn chart_mods(&self, chart: Mods) -> Mods {
        chart | (self.mods & (Mods::STRICT_JUDGE | Mods::FULLSCREEN_JUDGE | Mods::NO_COMBO_SCORE))
    }
    pub(crate) fn clear_legacy_autoplay(&mut self) {
        self.autoplay = None;
    }
    pub fn font_scale(&self) -> f32 {
        [0.8, 0.9, 1., 1.1, 1.2][self.font_size.min(4)]
    }


    pub fn music_volume(&self, fallback: f32) -> f32 {
        if self.uniform_loudness {
            self.loudness.clamp(0., 1.)
        } else {
            fallback
        }
    }

    pub fn music_amplifier(&self, clip: &sasa::AudioClip, fallback: f32) -> f32 {
        self.music_volume(fallback)
            * if self.uniform_loudness {
                crate::audio::music_normalization_gain(clip)
            } else {
                1.
            }
    }


    pub fn clamp_judge_windows(&mut self) {
        let mut base = self.clone();
        base.mods.remove(Mods::STRICT_JUDGE);
        base.judge_timing = JudgeTiming::default();
        let windows = base.judge_windows();
        let scale = 1000.;
        self.lim_perfect_plus_ms = (windows.perfect_plus * scale) as f32;
        self.lim_perfect_ms = (windows.perfect * scale) as f32;
        self.lim_good_ms = (windows.good * scale) as f32;
        self.lim_bad_ms = (windows.bad * scale) as f32;
        self.judge_timing
            .normalize([self.lim_perfect_plus_ms, self.lim_perfect_ms, self.lim_good_ms, self.lim_bad_ms]);
        self.judge_grading.normalize(
            self.judge_timing
                .sides([self.lim_perfect_plus_ms, self.lim_perfect_ms, self.lim_good_ms, self.lim_bad_ms]),
        );
        if !self.judge_grading.perfect_plus {
            self.theoretical_score = false;
        }
    }


    pub const JUDGE_WINDOW_RANGES: [(f32, f32); 4] = [(1., 80.), (1., 120.), (1., 250.), (1., 400.)];





    pub fn set_judge_window(&mut self, idx: usize, value: f32) {
        let mut v = [self.lim_perfect_plus_ms, self.lim_perfect_ms, self.lim_good_ms, self.lim_bad_ms];
        let ranges = Self::JUDGE_WINDOW_RANGES;
        let idx = idx.min(3);
        v[idx] = if value.is_finite() { value } else { ranges[idx].0 };
        v[idx] = v[idx].clamp(ranges[idx].0, ranges[idx].1);

        for j in (idx + 1)..4 {
            v[j] = v[j].max(v[j - 1] + 1.);
        }

        for j in (0..idx).rev() {
            v[j] = v[j].min(v[j + 1] - 1.);
        }
        for j in 0..4 {
            v[j] = v[j].clamp(ranges[j].0, ranges[j].1);
        }

        for j in 1..4 {
            if v[j] <= v[j - 1] {
                v[j] = v[j - 1] + 1.;
            }
        }
        self.lim_perfect_plus_ms = v[0];
        self.lim_perfect_ms = v[1];
        self.lim_good_ms = v[2];
        self.lim_bad_ms = v[3];
    }


    pub const LATE_LENIENCY_MAX: f32 = 200.;


    #[inline]
    pub fn late_leniency(&self) -> f64 {
        if !self.late_leniency_ms.is_finite() {
            return 0.;
        }
        (self.late_leniency_ms.clamp(0., Self::LATE_LENIENCY_MAX) as f64) / 1000.
    }




    pub fn judge_windows(&self) -> JudgeWindows {
        let valid = |v: f32, default: f64, range: (f32, f32)| {
            if v.is_finite() {
                v.clamp(range.0, range.1)
            } else {
                (default * 1000.) as f32
            }
        };
        let perfect_plus = valid(self.lim_perfect_plus_ms, crate::judge::LIMIT_PERFECT_PLUS, Self::JUDGE_WINDOW_RANGES[0]);
        let perfect = valid(self.lim_perfect_ms, crate::judge::LIMIT_PERFECT, Self::JUDGE_WINDOW_RANGES[1]).max(perfect_plus);
        let good = valid(self.lim_good_ms, crate::judge::LIMIT_GOOD, Self::JUDGE_WINDOW_RANGES[2]).max(perfect);
        let bad = valid(self.lim_bad_ms, crate::judge::LIMIT_BAD, Self::JUDGE_WINDOW_RANGES[3]).max(good);
        let scale = if self.mods.contains(Mods::STRICT_JUDGE) { 0.5 } else { 1. };
        let secs = |ms: f32| ms as f64 / 1000. * scale;
        let mut windows = JudgeWindows {
            perfect_plus: perfect_plus as f64 / 1000.,
            perfect: secs(perfect),
            good: secs(good),
            bad: secs(bad),
            fullscreen: self.mods.contains(Mods::FULLSCREEN_JUDGE),
            grading: self.judge_grading,
            extended: [0.; 3],
            extended_early: self.judge_grading.early_ms.map(secs),
            extended_late: self.judge_grading.late_ms.map(secs),
            early: self.judge_timing.sides([perfect_plus, perfect, good, bad])[0].map(secs),
            late: self.judge_timing.sides([perfect_plus, perfect, good, bad])[1].map(secs),
        };
        let sides = self.judge_timing.sides([perfect_plus, perfect, good, bad]);
        windows.early[0] = sides[0][0] as f64 / 1000.;
        windows.late[0] = sides[1][0] as f64 / 1000.;
        if self.judge_algorithm == JudgeAlgorithm::Phigros && self.mods.contains(Mods::STRICT_JUDGE) {
            let mut rules = self.phigros_rules.clone();
            rules.sanitize();
            let [early, late] = rules.strict_sides();
            windows.early = [windows.early[0], early[0] / 1000., early[1] / 1000., early[2] / 1000.];
            windows.late = [windows.late[0], late[0] / 1000., late[1] / 1000., late[2] / 1000.];
        }
        for side in [&mut windows.early, &mut windows.late] {


            for i in (if self.judge_grading.perfect_plus { 1 } else { 2 })..4 {
                side[i] = side[i].max(side[i - 1]);
            }
        }
        for (ext, base) in [(&mut windows.extended_early, windows.early), (&mut windows.extended_late, windows.late)] {
            for (i, fallback) in [0.070, 0.130, 0.160].into_iter().enumerate() {
                if !ext[i].is_finite() {
                    ext[i] = fallback * scale;
                }
            }
            ext[0] = ext[0].clamp(base[1], base[2]);
            ext[1] = ext[1].clamp(base[2], base[3]);
            ext[2] = ext[2].clamp(ext[1], base[3]);
        }
        if self.practice_active {
            let multiplier = if self.practice_multiplier.is_finite() {
                self.practice_multiplier.clamp(0.1, 10.)
            } else {
                1.
            };
            for side in [&mut windows.early, &mut windows.late] {
                for value in side {
                    *value *= multiplier;
                }
            }
            for side in [&mut windows.extended_early, &mut windows.extended_late] {
                for value in side {
                    *value *= multiplier;
                }
            }
        }
        windows.refresh_maxima();
        windows
    }














    pub fn non_official_items(&self, run_mods: Mods) -> Vec<&'static str> {
        let mods = self.mods | run_mods;
        let mut items = Vec::new();
        if self.judge_grading.detailed || self.judge_grading.mania {
            items.push("judge_grading");
        }
        if self.judge_algorithm != JudgeAlgorithm::Phichous {
            items.push("judge_algorithm");
        }
        if self.judge_timing != JudgeTiming::default() {
            items.push("judge_timing");
        }
        if self.offline_mode {
            items.push("offline_mode");
        }
        if self.use_keyboard {
            items.push("use_keyboard");
        }
        if self.speed < 1. - 1e-3 {
            items.push("speed");
        }
        if mods.intersects(Mods::UNRATED) {
            items.push("mods");
        }
        if mods.contains(Mods::STRICT_JUDGE) {
            items.push("strict_judge");
        }
        for (name, value, default) in [
            ("lim_perfect_plus", self.lim_perfect_plus_ms, crate::judge::LIMIT_PERFECT_PLUS),
            ("lim_perfect", self.lim_perfect_ms, crate::judge::LIMIT_PERFECT),
            ("lim_good", self.lim_good_ms, crate::judge::LIMIT_GOOD),
            ("lim_bad", self.lim_bad_ms, crate::judge::LIMIT_BAD),
        ] {
            if (value - (default * 1000.) as f32).abs() >= 0.5 {
                items.push(name);
            }
        }
        if self.late_leniency_ms > 0.5 {
            items.push("late_leniency");
        }
        if self.hold_tail_judge {
            items.push("hold_tail_judge");
        }
        items
    }




    pub fn is_official_play(&self, run_mods: Mods) -> bool {
        self.non_official_items(run_mods).is_empty()
    }






    pub fn force_official_play(&mut self, run_mods: &mut Mods) -> Vec<&'static str> {
        let changed = self.non_official_items(*run_mods);
        for item in &changed {
            match *item {
                "judge_algorithm" => self.judge_algorithm = JudgeAlgorithm::Phichous,
                "offline_mode" => self.offline_mode = false,
                "use_keyboard" => self.use_keyboard = false,
                "speed" => self.speed = 1.,
                "flow_speed" => self.flow_speed = 1.,
                "mods" => {
                    self.mods.remove(Mods::UNRATED);
                    run_mods.remove(Mods::UNRATED);
                }
                "strict_judge" => {
                    self.mods.remove(Mods::STRICT_JUDGE);
                    run_mods.remove(Mods::STRICT_JUDGE);
                }
                "judge_timing" => self.judge_timing = JudgeTiming::default(),
                "judge_grading" => self.judge_grading = JudgeGrading::default(),
                "lim_perfect_plus" => self.lim_perfect_plus_ms = (crate::judge::LIMIT_PERFECT_PLUS * 1000.) as f32,
                "lim_perfect" => self.lim_perfect_ms = (crate::judge::LIMIT_PERFECT * 1000.) as f32,
                "lim_good" => self.lim_good_ms = (crate::judge::LIMIT_GOOD * 1000.) as f32,
                "lim_bad" => self.lim_bad_ms = (crate::judge::LIMIT_BAD * 1000.) as f32,
                "late_leniency" => self.late_leniency_ms = 0.,
                "drag_protect" => self.drag_protect = false,
                "flick_protect" => self.flick_protect = false,
                "hold_tail_judge" => self.hold_tail_judge = false,
                "hp_amount" => self.hp_amount = 1.,
                "hp_scale" => self.hp_scale = 1.,
                _ => {}
            }
        }
        changed
    }



    #[cfg(flash)]
    pub fn apply_flash_limits(&mut self) {
        self.judge_algorithm = JudgeAlgorithm::Phichous;
        self.offline_mode = false;
        self.use_keyboard = false;
        self.speed = if self.speed.is_finite() { self.speed.max(1.) } else { 1. };
        self.judge_timing = JudgeTiming::default();
        self.judge_grading = JudgeGrading::default();
        self.lim_perfect_plus_ms = (crate::judge::LIMIT_PERFECT_PLUS * 1000.) as f32;
        self.lim_perfect_ms = (crate::judge::LIMIT_PERFECT * 1000.) as f32;
        self.lim_good_ms = (crate::judge::LIMIT_GOOD * 1000.) as f32;
        self.lim_bad_ms = (crate::judge::LIMIT_BAD * 1000.) as f32;
        self.late_leniency_ms = 0.;
        self.drag_protect = false;
        self.flick_protect = false;
        self.hold_tail_judge = false;
        self.practice_ramp = false;
        self.mods
            .remove(Mods::FULLSCREEN_JUDGE | Mods::NO_FAIL | Mods::NO_COMBO_SCORE | Mods::STRICT_JUDGE);
    }






    #[cfg(flash)]
    pub fn sanitize_on_autoplay(&mut self) {
        self.judge_grading = JudgeGrading::default();
        self.judge_algorithm = JudgeAlgorithm::Phichous;
        self.offline_mode = false;
        self.use_keyboard = false;
        self.speed = 1.;
        self.flow_speed = 1.;
        self.judge_timing = JudgeTiming::default();
        self.lim_perfect_plus_ms = (crate::judge::LIMIT_PERFECT_PLUS * 1000.) as f32;
        self.lim_perfect_ms = (crate::judge::LIMIT_PERFECT * 1000.) as f32;
        self.lim_good_ms = (crate::judge::LIMIT_GOOD * 1000.) as f32;
        self.lim_bad_ms = (crate::judge::LIMIT_BAD * 1000.) as f32;
        self.late_leniency_ms = 0.;
        self.drag_protect = false;
        self.flick_protect = false;
        self.hold_tail_judge = false;
        self.hp_amount = 1.;
        self.hp_scale = 1.;
    }



    pub fn apply_ui_colors(&self) {
        crate::ui::FONT_DISPLAY_SCALE.store(self.font_scale().to_bits(), std::sync::atomic::Ordering::Relaxed);

        fn parse_hex(s: &str, def: u32) -> u32 {
            let s = s.trim().trim_start_matches('#');
            if s.len() != 6 {
                return def;
            }
            u32::from_str_radix(s, 16).unwrap_or(def)
        }
        crate::ui::UI_ACCENT.store(parse_hex(&self.ui_accent, 0x2196f3), std::sync::atomic::Ordering::Relaxed);
        crate::ui::UI_SURFACE.store(parse_hex(&self.ui_surface, 0x2a323c), std::sync::atomic::Ordering::Relaxed);
    }

    pub fn init(&mut self) {
        if !self.judge_grading.perfect_plus {
            self.theoretical_score = false;
        }
        self.phigros_rules.sanitize();
        crate::ui::FONT_DISPLAY_SCALE.store(self.font_scale().to_bits(), std::sync::atomic::Ordering::Relaxed);
        if let Some(flag) = self.autoplay {
            self.mods.set(Mods::AUTOPLAY, flag);
        }

        self.hp_amount = self.hp_amount.clamp(0.2, 3.0);
        self.hp_width = self.hp_width.clamp(0.1, 1.0);
        self.hp_height = self.hp_height.clamp(0.5, 3.0);
        self.hp_scale = if self.hp_scale.is_finite() { self.hp_scale.clamp(0.2, 3.0) } else { 1.0 };

        self.late_leniency_ms = if self.late_leniency_ms.is_finite() {
            self.late_leniency_ms.clamp(0., Self::LATE_LENIENCY_MAX)
        } else {
            0.
        };
        self.apply_ui_colors();
        crate::ui::SHOW_FPS.store(self.show_fps, std::sync::atomic::Ordering::Relaxed);
        crate::ui::FPS_POSITION.store(self.fps_position.min(5) as u32, std::sync::atomic::Ordering::Relaxed);
        #[cfg(target_env = "ohos")]
        {

            self.sample_count = 1;
        }

        #[cfg(flash)]
        self.apply_flash_limits();
    }

    #[inline]
    pub fn has_mod(&self, m: Mods) -> bool {
        self.mods.contains(m)
    }

    #[inline]
    pub fn autoplay(&self) -> bool {
        self.has_mod(Mods::AUTOPLAY)
    }

    #[inline]
    pub fn flip_x(&self) -> bool {
        self.has_mod(Mods::FLIP_X)
    }
}

#[cfg(test)]
mod tests {
    use super::{Config, Mods};
    #[test]
    fn note_behavior_mod_is_exclusive_unrated_and_separate_from_practice() {
        use crate::practice::NoteBehavior::*;
        let mut mods = Mods::FLIP_X;
        let mut c = Config::default();
        c.practice.behavior = Flick;
        for expected in [Tap, Drag, Flick, Original] {
            mods.cycle_note_behavior();
            assert_eq!(mods.note_behavior(), expected);
            assert!(mods.contains(Mods::FLIP_X));
            assert_eq!((mods & Mods::NOTE_BEHAVIOR).bits().count_ones(), if expected == Original { 0 } else { 1 });
            assert_eq!(c.is_official_play(mods), expected == Original);
            assert_eq!(c.practice.behavior, Flick);
        }
        c.show_judgement_details = true;
        c.show_perfect_combo = true;
        assert!(c.is_official_play(Mods::empty()), "HUD options must not invalidate scores");
        let restored: Config = serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert!(restored.show_judgement_details && restored.show_perfect_combo);
    }
    #[test]
    fn global_and_chart_strict_are_independent_and_never_compound() {
        for algorithm in [super::JudgeAlgorithm::Phichous, super::JudgeAlgorithm::Phigros] {
            for global in [false, true] {
                for chart in [false, true] {
                    let mut saved = Config::default();
                    saved.judge_algorithm = algorithm;
                    saved.mods.set(Mods::STRICT_JUDGE, global);
                    let mut local = Mods::FLIP_X;
                    local.set(Mods::STRICT_JUDGE, chart);
                    let mut run = saved.clone();
                    run.mods = saved.chart_mods(local);
                    let mut expected = Config::default();
                    expected.judge_algorithm = algorithm;
                    expected.mods.set(Mods::STRICT_JUDGE, global || chart);
                    assert_eq!(run.judge_windows().early, expected.judge_windows().early);
                    assert_eq!(run.judge_windows().late, expected.judge_windows().late);
                    assert_eq!(saved.mods.contains(Mods::STRICT_JUDGE), global);
                    assert_eq!(local.contains(Mods::STRICT_JUDGE), chart);
                    assert!(run.mods.contains(Mods::FLIP_X));
                    assert_eq!(run.judge_windows().perfect_plus, 0.016);
                }
            }
        }
    }


    #[test]
    fn judge_windows_default_unchanged() {
        let conf = Config::default();
        assert_eq!(conf.lim_perfect_ms, 80.0);
        assert_eq!(conf.lim_good_ms, 160.0);
        assert_eq!(conf.lim_bad_ms, 220.0);
        assert_eq!(conf.lim_perfect_plus_ms, 16.0);
        let w = conf.judge_windows();
        assert!((w.perfect_plus - 0.016).abs() < 1e-12);
        assert!((w.perfect - 0.08).abs() < 1e-12);
        assert!((w.good - 0.16).abs() < 1e-12);
        assert!((w.bad - 0.22).abs() < 1e-12);
    }

    #[test]
    fn preferred_refresh_rate_persists_and_defaults_for_legacy_config() {
        let mut conf = Config::default();
        assert_eq!(conf.preferred_refresh_rate, 120);
        conf.preferred_refresh_rate = 240;

        let mut saved = serde_json::to_value(conf).unwrap();
        assert_eq!(saved["preferredRefreshRate"], 240);
        saved.as_object_mut().unwrap().remove("preferredRefreshRate");
        let restored: Config = serde_json::from_value(saved).unwrap();
        assert_eq!(restored.preferred_refresh_rate, 120);
    }

    #[test]
    fn desktop_limit_defaults_to_monitor_and_persists_independently_of_mobile_rate() {
        let mut conf: Config = serde_json::from_str("{}").unwrap();
        assert_eq!(conf.desktop_fps_limit, 0);
        conf.desktop_fps_limit = 240;
        let saved = serde_json::to_string(&conf).unwrap();
        let restored: Config = serde_json::from_str(&saved).unwrap();
        assert_eq!(restored.desktop_fps_limit, 240);
        assert_eq!(restored.preferred_refresh_rate, 120);
    }


    #[test]
    fn judge_windows_strict_halves() {
        let mut conf = Config::default();
        conf.mods.insert(Mods::STRICT_JUDGE);
        let w = conf.judge_windows();
        assert!((w.perfect_plus - 0.016).abs() < 1e-12);
        assert!((w.perfect - 0.04).abs() < 1e-12);
        assert!((w.good - 0.08).abs() < 1e-12);
        assert!((w.bad - 0.11).abs() < 1e-12);
    }

    #[test]
    fn strict_preserves_asymmetric_custom_perfect_plus_in_both_engines() {
        for algorithm in [super::JudgeAlgorithm::Phichous, super::JudgeAlgorithm::Phigros] {
            let mut c = Config::default();
            c.judge_algorithm = algorithm;
            c.mods = Mods::STRICT_JUDGE;
            c.judge_timing.set([16., 80., 160., 220.], 0, false, 20.);
            c.judge_timing.set([16., 80., 160., 220.], 0, true, 25.);
            let w = c.judge_windows();
            assert_eq!(w.early[0], 0.020);
            assert_eq!(w.late[0], 0.025);
            assert!(w.early[1] >= w.early[0] && w.late[1] >= w.late[0]);
        }
    }

    #[test]
    fn protection_health_flow_and_colors_are_score_eligible() {
        let mut c = Config::default();
        c.drag_protect = true;
        c.flick_protect = true;
        c.hp_mode = true;
        c.hp_amount = 2.;
        c.hp_scale = 0.5;
        c.flow_speed = 1.23;
        c.judge_grading.colors[0] = Some(0x12ab34);
        assert!(c.is_official_play(Mods::empty()));
        assert!(c.force_official_play(&mut Mods::empty()).is_empty());
        assert!(c.drag_protect && c.flick_protect && c.hp_mode);
    }


    #[test]
    fn judge_windows_custom() {
        let mut conf = Config::default();
        conf.lim_perfect_ms = 40.0;
        conf.lim_good_ms = 100.0;
        conf.lim_bad_ms = 150.0;
        let w = conf.judge_windows();
        assert!((w.perfect - 0.04).abs() < 1e-12);
        assert!((w.good - 0.1).abs() < 1e-12);
        assert!((w.bad - 0.15).abs() < 1e-12);
    }



    #[test]
    fn ui_colors_parse_and_fallback() {
        let mut config = Config::default();
        config.ui_accent = "#ff8800".to_owned();
        config.ui_surface = "not-a-color".to_owned();
        config.apply_ui_colors();
        assert_eq!(crate::ui::UI_ACCENT.load(std::sync::atomic::Ordering::Relaxed), 0xff8800);
        assert_eq!(crate::ui::UI_SURFACE.load(std::sync::atomic::Ordering::Relaxed), 0x2a323c);
    }

    #[test]
    fn judge_windows_clamped_monotonic() {
        let mut conf = Config::default();
        conf.lim_perfect_ms = 200.0;
        conf.lim_good_ms = 100.0;
        conf.lim_bad_ms = 50.0;
        let w = conf.judge_windows();
        assert!(w.perfect_plus <= w.perfect && w.perfect <= w.good && w.good <= w.bad);
        assert!((w.bad - 0.12).abs() < 1e-12);

        conf.clamp_judge_windows();
        assert_eq!(conf.lim_perfect_ms, 120.0);
        assert_eq!(conf.lim_good_ms, 120.0);
        assert_eq!(conf.lim_bad_ms, 120.0);
    }


    #[test]
    fn judge_windows_fullscreen_flag() {
        let mut conf = Config::default();
        assert!(!conf.judge_windows().fullscreen);
        conf.mods.insert(Mods::FULLSCREEN_JUDGE);
        assert!(conf.judge_windows().fullscreen);
    }


    #[test]
    fn judge_window_strict_order_on_edit() {
        let mut conf = Config::default();


        conf.set_judge_window(1, 200.);
        assert_eq!(conf.lim_perfect_ms, 120.);
        assert!(conf.lim_perfect_plus_ms < conf.lim_perfect_ms);
        assert!(conf.lim_perfect_ms < conf.lim_good_ms);
        assert!(conf.lim_good_ms < conf.lim_bad_ms);


        conf.set_judge_window(2, 3.);
        assert!(conf.lim_perfect_plus_ms < conf.lim_perfect_ms);
        assert!(conf.lim_perfect_ms < conf.lim_good_ms);
        assert!(conf.lim_good_ms < conf.lim_bad_ms);


        conf.set_judge_window(0, 999.);
        assert_eq!(conf.lim_perfect_plus_ms, 80.);
        assert!(conf.lim_perfect_plus_ms < conf.lim_perfect_ms);
        conf.set_judge_window(3, -5.);
        assert!(conf.lim_good_ms < conf.lim_bad_ms);
    }


    #[test]
    fn official_play_gate() {
        let mut conf = Config::default();
        assert!(conf.is_official_play(Mods::empty()));
        assert!(conf.non_official_items(Mods::empty()).is_empty());


        conf.speed = 1.5;
        assert!(conf.is_official_play(Mods::empty()));


        conf.lim_perfect_ms += 20.;
        assert_eq!(conf.non_official_items(Mods::empty()), vec!["lim_perfect"]);
        assert_eq!(conf.force_official_play(&mut Mods::empty()), vec!["lim_perfect"]);
        assert!(conf.is_official_play(Mods::empty()));


        conf.late_leniency_ms = 70.;
        conf.drag_protect = true;
        conf.hold_tail_judge = true;
        assert_eq!(conf.non_official_items(Mods::empty()).len(), 2);
        conf.force_official_play(&mut Mods::empty());
        assert!(conf.is_official_play(Mods::empty()));


        conf.speed = 0.8;
        conf.use_keyboard = true;
        let mut mods = Mods::AUTOPLAY | Mods::STRICT_JUDGE;
        let items = conf.non_official_items(mods);
        for expect in ["speed", "use_keyboard", "mods", "strict_judge"] {
            assert!(items.contains(&expect), "missing {expect} in {items:?}");
        }
        let changed = conf.force_official_play(&mut mods);
        assert_eq!(changed.len(), items.len());
        assert!(conf.is_official_play(mods));
        assert!(!mods.intersects(Mods::UNRATED | Mods::STRICT_JUDGE));
    }
}
