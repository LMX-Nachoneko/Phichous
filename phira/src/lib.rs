prpr_l10n::tl_file!("common" ttl crate::);

#[rustfmt::skip]
#[cfg(closed)]
mod inner;

mod anim;
mod blacklist;
mod censor;
mod chart_install;
mod charts_view;
mod client;
mod data;
pub mod deeplink;
mod font_store;
mod frame_profile;
mod history;
mod hud;
mod judgement_presets;

#[cfg(any(target_os = "android", target_os = "ios"))]
pub(crate) fn set_refresh_rate(rate: u16) -> anyhow::Result<()> {
    #[cfg(target_os = "android")]
    set_android_refresh_rate(rate)?;
    #[cfg(target_os = "ios")]
    prpr::frame_pacing::set_requested(rate);
    Ok(())
}
mod icons;
mod images;
mod login;
mod menu_music;
mod migrate;
mod page;
mod plugins;
mod popup;
mod ppsr_features;
mod practice_tools;
mod rate;
mod replay;
mod resource;
mod scene;
mod startup;
mod tabs;
mod tags;
mod threed;
mod transfer;
mod uml;

use anyhow::Result;
use data::Data;
use macroquad::prelude::*;
use prpr::{
    build_conf,
    core::{init_assets, PGR_FONT},
    ext::SafeTexture,
    log,
    scene::show_error,
    time::TimeManager,
    ui::{cleanup_audio, FontArc, TextPainter},
    Main,
};
use prpr_l10n::set_prefered_locale;
#[cfg(not(feature = "hykb"))]
use prpr_l10n::{GLOBAL, LANGS};
use scene::MainScene;
use std::{
    collections::VecDeque,
    sync::{mpsc, Mutex},
};
use tracing::{error, info, warn};

#[cfg(target_os = "android")]
use jni::{
    objects::{JClass, JObject, JString},
    sys::jint,
    EnvUnowned,
};

static MESSAGES_TX: Mutex<Option<mpsc::Sender<bool>>> = Mutex::new(None);
static DATA_PATH: Mutex<Option<String>> = Mutex::new(None);
static CACHE_DIR: Mutex<Option<String>> = Mutex::new(None);
pub static mut DATA: Option<Data> = None;

#[cfg(target_os = "android")]
pub(crate) fn set_android_refresh_rate(refresh_rate: u16) -> Result<()> {
    use anyhow::Context;
    use jni::{jni_sig, jni_str, objects::JObject, vm::JavaVM};

    JavaVM::singleton()
        .context("Android Java VM is unavailable")?
        .attach_current_thread(|env| -> jni::errors::Result<()> {
            let activity = unsafe { JObject::from_raw(env, ndk_context::android_context().context() as _) };
            env.call_method(activity, jni_str!("setRequestedFrameRate"), jni_sig!("(I)V"), &[i32::from(refresh_rate).into()])?;
            Ok(())
        })
        .map_err(anyhow::Error::from)
}

#[cfg(target_os = "android")]
pub(crate) fn android_display_diagnostics() -> Result<serde_json::Value> {
    use anyhow::Context;
    use jni::{jni_sig, jni_str, objects::JObject, vm::JavaVM};
    let text = JavaVM::singleton()
        .context("Android Java VM is unavailable")?
        .attach_current_thread(|env| -> jni::errors::Result<String> {
            let activity = unsafe { JObject::from_raw(env, ndk_context::android_context().context() as _) };
            let object = env
                .call_method(activity, jni_str!("getDisplayDiagnostics"), jni_sig!("()Ljava/lang/String;"), &[])?
                .l()?;
            JString::cast_local(env, object)?.try_to_string(env)
        })?;
    Ok(serde_json::from_str(&text)?)
}

#[cfg(target_env = "ohos")]
use napi_derive_ohos::napi;

#[cfg(closed)]
pub async fn load_res(name: &str) -> Vec<u8> {
    let bytes = load_file(name).await.unwrap();
    inner::resolve_data(bytes)
}

#[allow(unused)]
pub async fn load_res_tex(name: &str) -> SafeTexture {
    #[cfg(closed)]
    {
        let bytes = load_res(name).await;
        let image = image::load_from_memory(&bytes).unwrap();
        image.into()
    }
    #[cfg(not(closed))]
    prpr::ext::BLACK_TEXTURE.clone()
}

pub fn sync_data() {
    if get_data().language.is_none() {
        #[cfg(feature = "hykb")]
        let default_lang = "zh-CN".to_owned();
        #[cfg(not(feature = "hykb"))]
        let default_lang = LANGS[GLOBAL.order.lock().unwrap()[0]].to_owned();
        get_data_mut().language = Some(default_lang);
    }
    set_prefered_locale(get_data().language.as_ref().and_then(|it| it.parse().ok()));
    let _ = client::set_access_token_sync(get_data().tokens.as_ref().map(|it| &*it.0));
}

pub fn set_data(data: Data) {
    unsafe {
        DATA = Some(data);
    }
}

#[allow(static_mut_refs)]
pub fn get_data() -> &'static Data {
    unsafe { DATA.as_ref().unwrap() }
}

#[allow(static_mut_refs)]
pub fn get_data_mut() -> &'static mut Data {
    unsafe { DATA.as_mut().unwrap() }
}

pub fn save_data() -> Result<()> {
    if transfer::restore::CONFIG_RESTORED.load(std::sync::atomic::Ordering::Relaxed) {
        return Ok(());
    }
    let path = std::path::PathBuf::from(dir::root()?).join("data.json");
    transfer::write_atomic(&path, serde_json::to_string(get_data())?.as_bytes())
}

mod dir {
    use anyhow::Result;

    use crate::{CACHE_DIR, DATA_PATH};

    fn ensure(s: &str) -> Result<String> {
        let s = format!("{}/{}", DATA_PATH.lock().unwrap().as_ref().map(|it| it.as_str()).unwrap_or("."), s);
        let path = std::path::Path::new(&s);
        if !path.exists() {
            std::fs::create_dir_all(path)?;
        }
        Ok(s)
    }

    pub fn cache() -> Result<String> {
        if let Some(cache) = &*CACHE_DIR.lock().unwrap() {
            ensure(cache)
        } else {
            ensure("cache")
        }
    }

    pub fn bold_font_path() -> Result<String> {
        Ok(format!("{}/bold.ttf", root()?))
    }

    pub fn cache_image_local() -> Result<String> {
        ensure(&format!("{}/image", cache()?))
    }

    pub fn root() -> Result<String> {
        ensure("data")
    }


    pub fn custom_font_path() -> Result<String> {
        Ok(format!("{}/font.ttf", root()?))
    }

    pub fn import_font(path: &std::path::Path) -> Result<()> {
        crate::font_store::import(path, std::path::Path::new(&custom_font_path()?))
    }

    pub fn reset_font() -> Result<()> {
        crate::font_store::reset(std::path::Path::new(&custom_font_path()?))
    }

    pub fn charts() -> Result<String> {
        ensure("data/charts")
    }

    pub fn collections() -> Result<String> {
        ensure("data/collections")
    }

    pub fn custom_charts() -> Result<String> {
        ensure("data/charts/custom")
    }

    pub fn downloaded_charts() -> Result<String> {
        ensure("data/charts/download")
    }

    pub fn respacks() -> Result<String> {
        ensure("data/respack")
    }

    pub fn appearance() -> Result<String> {
        ensure("data/appearance")
    }





    pub fn appearance_root() -> Option<std::path::PathBuf> {
        if let Some(base) = DATA_PATH.lock().unwrap().clone() {
            return Some(std::path::PathBuf::from(format!("{base}/data/appearance")));
        }
        let mut exe = std::env::current_exe().ok()?;
        while exe.pop() {
            if exe.join("assets").is_dir() {
                return Some(exe.join("data").join("appearance"));
            }
        }
        None
    }


    pub fn find_appearance(stem: &str) -> Option<std::path::PathBuf> {
        let root = appearance_root()?;
        ["png", "jpg", "jpeg", "webp", "bmp"]
            .into_iter()
            .map(|ext| root.join(format!("{stem}.{ext}")))
            .find(|it| it.is_file())
    }


    pub fn load_appearance_image(stem: &str) -> Option<image::DynamicImage> {
        let path = find_appearance(stem)?;
        match image::load_from_memory(&std::fs::read(&path).ok()?) {
            Ok(image) => Some(image),
            Err(err) => {
                tracing::warn!(?err, ?path, "failed to decode appearance image");
                None
            }
        }
    }




    pub fn import_appearance(stem: &str, src: &std::path::Path) -> Result<()> {



        let data = std::fs::read(src)?;
        let img = image::load_from_memory(&data)?;
        let root = std::path::PathBuf::from(appearance()?);

        let ext = match image::guess_format(&data) {
            Ok(image::ImageFormat::Png) => Some("png"),
            Ok(image::ImageFormat::Jpeg) => Some("jpg"),
            Ok(image::ImageFormat::WebP) => Some("webp"),
            Ok(image::ImageFormat::Bmp) => Some("bmp"),
            _ => None,
        };
        for old in ["png", "jpg", "jpeg", "webp", "bmp"] {
            let _ = std::fs::remove_file(root.join(format!("{stem}.{old}")));
        }
        match ext {
            Some(ext) => std::fs::write(root.join(format!("{stem}.{ext}")), data)?,
            None => {
                let mut buf = Vec::new();
                img.write_to(&mut std::io::Cursor::new(&mut buf), image::ImageFormat::Png)?;
                std::fs::write(root.join(format!("{stem}.png")), buf)?;
            }
        }
        Ok(())
    }



    pub fn clear_appearance(stem: &str) -> Result<bool> {
        let root = std::path::PathBuf::from(appearance()?);
        let mut removed = false;
        for ext in ["png", "jpg", "jpeg", "webp", "bmp"] {
            let path = root.join(format!("{stem}.{ext}"));
            if path.is_file() {
                std::fs::remove_file(&path)?;
                removed = true;
            }
        }
        Ok(removed)
    }



    pub const AUDIO_EXTS: [&str; 6] = ["mp3", "ogg", "wav", "flac", "m4a", "aac"];


    pub fn find_appearance_audio(stem: &str) -> Option<std::path::PathBuf> {
        let root = appearance_root()?;
        AUDIO_EXTS
            .into_iter()
            .map(|ext| root.join(format!("{stem}.{ext}")))
            .find(|it| it.is_file())
    }



    pub fn import_appearance_audio(stem: &str, src: &std::path::Path) -> Result<()> {
        let data = std::fs::read(src)?;

        sasa::AudioClip::new(data.clone())?;
        let ext = src
            .extension()
            .and_then(|it| it.to_str())
            .map(|it| it.to_ascii_lowercase())
            .filter(|it| AUDIO_EXTS.contains(&it.as_str()))
            .unwrap_or_else(|| "mp3".to_owned());
        let root = std::path::PathBuf::from(appearance()?);
        for old in AUDIO_EXTS {
            let _ = std::fs::remove_file(root.join(format!("{stem}.{old}")));
        }
        std::fs::write(root.join(format!("{stem}.{ext}")), data)?;
        if stem == "bgm" {
            let title = src.file_name().unwrap_or_default().to_string_lossy();
            std::fs::write(root.join("bgm-title.txt"), title.as_bytes())?;
        }
        Ok(())
    }



    pub fn clear_appearance_audio(stem: &str) -> Result<bool> {
        let root = std::path::PathBuf::from(appearance()?);
        if stem == "bgm" {
            let _ = std::fs::remove_file(root.join("bgm-title.txt"));
        }
        let mut removed = false;
        for ext in AUDIO_EXTS {
            let path = root.join(format!("{stem}.{ext}"));
            if path.is_file() {
                std::fs::remove_file(&path)?;
                removed = true;
            }
        }
        Ok(removed)
    }
}

async fn the_main() -> Result<()> {


    #[cfg(target_os = "android")]
    startup::install();
    log::register();
    startup::stage("assets and platform initialization");
    #[cfg(target_env = "ohos")]
    {
        *DATA_PATH.lock().unwrap() = Some("/data/storage/el2/base".to_owned());
        *CACHE_DIR.lock().unwrap() = Some("/data/storage/el2/base/cache".to_owned());
        prpr::core::DPI_VALUE.store(250, std::sync::atomic::Ordering::Relaxed);
    };

    init_assets();
    #[cfg(not(target_os = "ios"))]
    startup::begin();
    startup::stage("display driver");
    #[cfg(target_os = "ios")]
    prpr::frame_pacing::install();

    startup::stage("async runtime");
    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(4)
        .enable_all()
        .build()
        .unwrap();
    let _guard = rt.enter();

    #[cfg(target_os = "ios")]
    {
        use objc2_foundation::{NSSearchPathDirectory, NSSearchPathDomainMask, NSSearchPathForDirectoriesInDomains};

        let directories = NSSearchPathForDirectoriesInDomains(NSSearchPathDirectory::LibraryDirectory, NSSearchPathDomainMask::UserDomainMask, true);
        let path = directories.firstObject().unwrap().to_string();
        *DATA_PATH.lock().unwrap() = Some(path);
        *CACHE_DIR.lock().unwrap() = Some("Caches".to_owned());
    }

    startup::stage("saved data");
    let dir = dir::root()?;
    let mut data: Data = std::fs::read_to_string(format!("{dir}/data.json"))
        .map_err(anyhow::Error::new)
        .and_then(|s| Ok(serde_json::from_str(&s)?))
        .unwrap_or_default();
    startup::stage("saved data migration");
    data.init().await?;
    set_data(data);
    startup::stage("plugins");
    plugins::init();
    prpr::practice::tools::register(practice_tools::open);
    prpr::practice::set_storage(std::path::PathBuf::from(&dir).join("practice-bookmarks.json"));
    startup::stage("display refresh rate");
    #[cfg(any(target_os = "android", target_os = "ios"))]
    set_refresh_rate(get_data().config.preferred_refresh_rate)?;
    startup::stage("network clients");
    sync_data();
    save_data()?;
    if let Err(err) = dir::appearance() {
        warn!(?err, "failed to create appearance directory");
    }



    tokio::spawn(censor::preload());

    let rx = {
        let (tx, rx) = mpsc::channel();
        *MESSAGES_TX.lock().unwrap() = Some(tx);
        rx
    };

    unsafe { get_internal_gl() }
        .quad_context
        .display_mut()
        .set_pause_resume_listener(on_pause_resume);

    startup::stage("fonts");
    match load_file("font.ttf").await {
        Ok(bytes) => match FontArc::try_from_vec(bytes) {
            Ok(font) => prpr::ui::set_multilingual_fallback(font),
            Err(err) => warn!(?err, "invalid multilingual fallback font"),
        },
        Err(err) => warn!(?err, "multilingual fallback font unavailable"),
    }
    let pgr_font = FontArc::try_from_vec(load_file("phigros.ttf").await?)?;
    PGR_FONT.with(move |it| *it.borrow_mut() = Some(TextPainter::new(pgr_font, None)));




    let custom_font = dir::custom_font_path()
        .ok()
        .and_then(|path| match font_store::load(std::path::Path::new(&path)) {
            Ok(font) => Some(font),
            Err(err)
                if err
                    .downcast_ref::<std::io::Error>()
                    .is_some_and(|e| e.kind() == std::io::ErrorKind::NotFound) =>
            {
                None
            }
            Err(err) => {
                warn!(?err, "invalid imported font; using builtin");
                None
            }
        });
    let has_custom_font = custom_font.is_some();

    let mut builtin_font = None;
    for name in ["harmonyos.ttf", "font.ttf", "bold.ttf"] {
        match load_file(name).await {
            Ok(it) => {
                builtin_font = Some(it);
                break;
            }
            Err(err) => warn!(?err, "failed to load builtin font, trying next"),
        }
    }
    let builtin_font = builtin_font.ok_or_else(|| anyhow::anyhow!("no builtin font found in assets"))?;

    let reference = FontArc::try_from_vec(builtin_font.clone())?;
    let font = custom_font.unwrap_or_else(|| reference.clone());
    let fallback = if has_custom_font {
        FontArc::try_from_vec(builtin_font).ok()
    } else {
        None
    };
    let mut painter = TextPainter::new(font.clone(), fallback);
    if has_custom_font {
        painter.normalize_to(&reference);
    }
    prpr::ui::FONT_DISPLAY_SCALE.store(get_data().config.font_scale().to_bits(), std::sync::atomic::Ordering::Relaxed);



    startup::stage("audio and main scene");
    let mut main = Main::new(Box::new(MainScene::new(reference).await?), TimeManager::default(), None).await?;
    startup::stage("running");

    let tm = TimeManager::default();
    let mut fps_time = -1;

    const FPS_BUF_SIZE: usize = 60;
    let mut fps_times = VecDeque::<f64>::with_capacity(FPS_BUF_SIZE);
    let mut last_frame_start = f64::NAN;
    let mut fps_time_sum = 0.;
    #[cfg(target_os = "windows")]
    let mut frame_pacer = prpr::desktop_pacing::Pacer::new();
    let mut frame_profile = frame_profile::FrameProfile::from_env();
    let mut profile_previous = std::time::Instant::now();

    'app: loop {
        #[cfg(target_os = "ios")]
        prpr::frame_pacing::install();
        let profile_start = frame_profile.as_ref().map(|_| std::time::Instant::now());
        #[cfg(target_os = "windows")]
        frame_pacer.wait(get_data().config.desktop_fps_limit);
        let profile_work = frame_profile.as_ref().map(|_| std::time::Instant::now());


        let mut state = None;
        while let Ok(p) = rx.try_recv() {
            state = Some(p);
        }
        match state {
            Some(true) => {
                if !main.paused() {
                    info!("app paused (backgrounded)");
                    main.pause()?;
                }
            }
            Some(false) => {
                if main.paused() {
                    info!("app resumed (foregrounded)");
                    main.resume()?;
                    fps_times.clear();
                    fps_time_sum = 0.;
                    last_frame_start = f64::NAN;
                }
            }
            None => {}
        }
        if main.paused() {




            let mut resumed = false;
            loop {
                match rx.try_recv() {
                    Ok(p) => resumed = !p,
                    Err(mpsc::TryRecvError::Empty) => break,
                    Err(mpsc::TryRecvError::Disconnected) => break 'app,
                }
            }
            if resumed {
                info!("app resumed (foregrounded)");
                main.resume()?;
                fps_times.clear();
                fps_time_sum = 0.;
                last_frame_start = f64::NAN;
            }
            next_frame().await;
            continue;
        }

        let frame_start = tm.real_time();
        if !last_frame_start.is_nan() {
            if fps_times.len() == FPS_BUF_SIZE {
                fps_time_sum -= fps_times.pop_front().unwrap();
            }
            let frame_time = frame_start - last_frame_start;
            fps_times.push_back(frame_time);
            fps_time_sum += frame_time;
        }
        last_frame_start = frame_start;

        let avg_frame_time = fps_time_sum / fps_times.len().max(1) as f64;
        let cur_fps = if avg_frame_time > 0. { 1. / avg_frame_time } else { 0. };
        prpr::ui::CURRENT_FPS.store((cur_fps as f32).to_bits(), std::sync::atomic::Ordering::Relaxed);
        let mut profile_update = 0.;
        let mut profile_render = 0.;
        let res = || -> Result<()> {
            main.update()?;


            if let Some(delta) = prpr::config::take_offset_delta() {
                let config = &mut get_data_mut().config;
                config.offset = (config.offset + delta).clamp(-0.5, 0.5);
                save_data()?;
            }
            if prpr::practice::take_preferences(&mut get_data_mut().config) {
                save_data()?;
            }
            let render_start = frame_profile.as_ref().map(|_| std::time::Instant::now());
            if let (Some(work), Some(render)) = (profile_work, render_start) {
                profile_update = render.duration_since(work).as_secs_f64() * 1000.;
            }
            main.render(&mut painter)?;
            {
                let mut ui = prpr::ui::Ui::new(&mut painter, None);
                macroquad::prelude::set_camera(&ui.camera());
                plugins::render(&mut ui, tm.real_time());
            }
            prpr::ext::flush_pending_texture_deletions();
            if let Some(start) = render_start {
                profile_render = start.elapsed().as_secs_f64() * 1000.;
            }
            Ok(())
        }();
        if let Err(err) = res {
            error!("uncaught error: {err:?}");
            show_error(err);
        }
        if main.should_exit() {
            break 'app;
        }

        let t = tm.real_time();

        let fps_now = t as i32;
        if fps_now != fps_time {
            fps_time = fps_now;
            if fps_times.len() == FPS_BUF_SIZE {
                let actual_fps = 1. / (fps_time_sum / FPS_BUF_SIZE as f64);
                let current_fps = 1. / (t - frame_start);
                info!("FPS {} (capped at {})", current_fps as u32, actual_fps as u32);
            }
        }



        let present_start = frame_profile.as_ref().map(|_| std::time::Instant::now());
        next_frame().await;
        if let (Some(profile), Some(start), Some(work), Some(present)) = (&mut frame_profile, profile_start, profile_work, present_start) {
            let interval = start.duration_since(profile_previous).as_secs_f64() * 1000.;
            profile_previous = start;
            profile.record(
                start,
                interval,
                work.duration_since(start).as_secs_f64() * 1000.,
                profile_update,
                profile_render,
                present.elapsed().as_secs_f64() * 1000.,
            );
        }
    }
    Ok(())
}

#[cfg(not(flash))]
pub const PRO_VERSION: &str = env!("PHICHOUS_VERSION");

#[cfg(flash)]
pub const PRO_VERSION: &str = env!("PHIRA_FLASH_VERSION");

#[cfg(not(flash))]
pub const PRO_VERSION_TAG: &str = env!("PHICHOUS_VERSION_TAG");
#[cfg(flash)]
pub const PRO_VERSION_TAG: &str = env!("PHIRA_FLASH_VERSION_TAG");

fn build_global_window_conf() -> Conf {
    let mut conf = build_conf();
    conf.window_title = "Phichous".to_owned();
    conf.icon = Some(custom_window_icon().unwrap_or_else(default_window_icon));

    #[cfg(target_os = "windows")]
    {



        conf.platform.swap_interval = Some(0);
        conf.fullscreen = dir::root()
            .ok()
            .and_then(|r| std::fs::read_to_string(std::path::Path::new(&r).join("data.json")).ok())
            .and_then(|s| serde_json::from_str::<Data>(&s).ok())
            .is_some_and(|d| d.config.fullscreen_mode);
    }

    conf
}

fn default_window_icon() -> miniquad::conf::Icon {
    miniquad::conf::Icon {
        small: *include_bytes!("../icon/small"),
        medium: *include_bytes!("../icon/medium"),
        big: *include_bytes!("../icon/big"),
    }
}

fn custom_window_icon() -> Option<miniquad::conf::Icon> {
    let image = dir::load_appearance_image("icon")?;

    fn scaled<const N: usize>(image: &image::DynamicImage, size: u32) -> Option<[u8; N]> {
        image
            .resize_exact(size, size, image::imageops::FilterType::Lanczos3)
            .into_rgba8()
            .into_raw()
            .try_into()
            .ok()
    }

    Some(miniquad::conf::Icon {
        small: scaled(&image, 16)?,
        medium: scaled(&image, 32)?,
        big: scaled(&image, 64)?,
    })
}

#[no_mangle]
pub extern "C" fn quad_main() {
    #[cfg(not(target_os = "android"))]
    startup::install();
    #[cfg(target_os = "ios")]
    startup::begin();
    startup::stage("window configuration");
    let conf = build_global_window_conf();
    startup::stage("graphics bootstrap");
    macroquad::Window::from_config(conf, async {
        startup::stage("first graphics callback");
        if let Err(err) = the_main().await {
            startup::show_failure(err).await;
        }
    });
    cleanup_audio();
}

fn on_pause_resume(pause: bool) {
    #[cfg(target_os = "ios")]
    prpr::frame_pacing::set_paused(pause);
    if let Some(tx) = MESSAGES_TX.lock().unwrap().as_mut() {
        let _ = tx.send(pause);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_initializeEnvironment(mut env: EnvUnowned, _class: JClass, context: JObject) {


    std::panic::set_hook(Box::new(|info| startup::report(&info.to_string())));
    env.with_env(|env| -> jni::errors::Result<()> {
        inputbox::backend::Android::initialize(env)?;




        rustls_platform_verifier::android::init_with_env(env, context)
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_prprActivityOnPause(_env: EnvUnowned, _class: JClass) {
    if let Some(tx) = MESSAGES_TX.lock().unwrap().as_mut() {
        let _ = tx.send(true);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_prprActivityOnResume(_env: EnvUnowned, _class: JClass) {
    if let Some(tx) = MESSAGES_TX.lock().unwrap().as_mut() {
        let _ = tx.send(false);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_prprActivityOnDestroy(_env: EnvUnowned, _class: JClass) {
    std::process::exit(0);
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setDataPath(mut env: EnvUnowned, _class: JClass, path: JString) {


    env.with_env(|env| -> jni::errors::Result<()> {
        *DATA_PATH.lock().unwrap() = Some(path.try_to_string(env)?);
        Ok(())
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setTempDir(mut env: EnvUnowned, _class: JClass, path: JString) {
    env.with_env(|env| -> jni::errors::Result<()> {
        let path = path.try_to_string(env)?;
        std::env::set_var("TMPDIR", path.clone());
        *CACHE_DIR.lock().unwrap() = Some(path);
        Ok(())
    })
    .resolve::<jni::errors::ThrowRuntimeExAndDefault>();
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setDpi(_env: EnvUnowned, _class: JClass, dpi: jint) {
    prpr::core::DPI_VALUE.store(dpi as _, std::sync::atomic::Ordering::SeqCst);
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setMaxRefreshRate(_env: EnvUnowned, _class: JClass, refresh_rate: jni::sys::jfloat) {
    if refresh_rate.is_finite() && refresh_rate > 0.0 {
        prpr::ui::MAX_DEVICE_REFRESH_RATE.store(refresh_rate.to_bits(), std::sync::atomic::Ordering::Relaxed);
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setChosenFile(_env: EnvUnowned, _class: JClass, file: JString) {
    use prpr::scene::CHOSEN_FILE;
    CHOSEN_FILE.lock().unwrap().1 = Some(file.to_string());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setDeepLink(_env: EnvUnowned, _class: JClass, url: JString) {
    deeplink::set_deeplink(url.to_string());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_markImport(_env: EnvUnowned, _class: JClass) {
    use prpr::scene::CHOSEN_FILE;

    CHOSEN_FILE.lock().unwrap().0 = Some("_import".to_owned());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_markImportRespack(_env: EnvUnowned, _class: JClass) {
    use prpr::scene::CHOSEN_FILE;

    CHOSEN_FILE.lock().unwrap().0 = Some("_import_respack".to_owned());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_setInputText(_env: EnvUnowned, _class: JClass, text: JString) {
    use prpr::scene::INPUT_TEXT;
    INPUT_TEXT.lock().unwrap().1 = Some(text.to_string());
}

#[cfg(target_os = "android")]
#[no_mangle]
pub unsafe extern "C" fn Java_quad_1native_QuadNative_preprocessInput(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    _motion_event: *mut std::ffi::c_void,
    _x: jni::sys::jfloat,
    _y: jni::sys::jfloat,
    _z: jni::sys::jboolean,
    _z2: jni::sys::jboolean,
) {
}

pub struct HykbCredential {

    pub code: i32,
    pub uid: i64,
    pub nick: String,
    pub access_token: String,
}

impl HykbCredential {



    #[cfg(feature = "hykb")]
    pub fn ok_or_err(self) -> Result<Self> {
        if self.code == 0 {
            Ok(self)
        } else {







            force_logout();
            anyhow::bail!("{}", crate::ttl!("hykb-login-cancelled"))
        }
    }
}

static HYKB_TX: Mutex<Option<tokio::sync::oneshot::Sender<HykbCredential>>> = Mutex::new(None);

#[cfg(all(target_os = "android", feature = "hykb"))]
fn call_activity_void(method: &'static jni::strings::JNIStr) {
    use jni::{jni_sig, objects::JObject, vm::JavaVM};

    JavaVM::singleton()
        .unwrap()
        .attach_current_thread(|env| -> jni::errors::Result<()> {
            let ctx = unsafe { JObject::from_raw(env, ndk_context::android_context().context() as _) };
            env.call_method(ctx, method, jni_sig!("()V"), &[])?;
            Ok(())
        })
        .unwrap();
}

#[cfg(all(target_os = "android", feature = "hykb"))]
fn request_hykb_login() {
    call_activity_void(jni::jni_str!("hykbSwitchAccount"));
}

#[cfg(not(all(target_os = "android", feature = "hykb")))]
fn request_hykb_login() {}

#[cfg(all(target_os = "android", feature = "hykb"))]
fn request_hykb_login_silent() {
    call_activity_void(jni::jni_str!("hykbLogin"));
}

#[cfg(not(all(target_os = "android", feature = "hykb")))]
fn request_hykb_login_silent() {}

#[cfg(all(target_os = "android", feature = "hykb"))]
pub fn hykb_logout() {
    call_activity_void(jni::jni_str!("hykbLogout"));
}

#[cfg(not(all(target_os = "android", feature = "hykb")))]
pub fn hykb_logout() {}

pub fn force_logout() {
    hykb_logout();
    get_data_mut().me = None;
    get_data_mut().tokens = None;
    let _ = save_data();
    sync_data();
}

#[allow(unused)]
pub async fn obtain_hykb_credential() -> Result<HykbCredential> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    *HYKB_TX.lock().unwrap() = Some(tx);
    request_hykb_login();
    let cred = rx.await.map_err(|_| anyhow::anyhow!("hykb login cancelled"))?;
    Ok(cred)
}

#[allow(unused)]
pub async fn obtain_hykb_credential_silent() -> Result<HykbCredential> {
    let (tx, rx) = tokio::sync::oneshot::channel();
    *HYKB_TX.lock().unwrap() = Some(tx);
    request_hykb_login_silent();
    let cred = rx.await.map_err(|_| anyhow::anyhow!("hykb login cancelled"))?;
    Ok(cred)
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "C" fn Java_quad_1native_QuadNative_hykbLoginCallback(
    _env: EnvUnowned,
    _class: JClass,
    code: jint,
    uid: jni::sys::jlong,
    nick: JString,
    access_token: JString,
) {
    let nick = if nick.is_null() { String::new() } else { nick.to_string() };
    let access_token = if access_token.is_null() {
        String::new()
    } else {
        access_token.to_string()
    };
    if let Some(tx) = HYKB_TX.lock().unwrap().take() {
        let _ = tx.send(HykbCredential {
            code: code as i32,
            uid: uid as i64,
            nick,
            access_token,
        });
    } else if code == 2005 {







    }
}

#[cfg(target_env = "ohos")]
#[napi]
pub fn set_input_text(text: String) {
    use prpr::scene::INPUT_TEXT;
    INPUT_TEXT.lock().unwrap().1 = Some(text);
}

#[cfg(target_env = "ohos")]
#[napi]
pub fn set_chosen_file(file: String) {
    use prpr::scene::CHOSEN_FILE;
    CHOSEN_FILE.lock().unwrap().1 = Some(file);
}

#[cfg(target_env = "ohos")]
#[napi]
pub fn mark_auto_import() {
    use prpr::scene::CHOSEN_FILE;
    CHOSEN_FILE.lock().unwrap().0 = Some("_import_auto".to_owned());
}

#[cfg(target_env = "ohos")]
#[napi]
pub fn on_foreground() {
    if let Some(tx) = MESSAGES_TX.lock().unwrap().as_mut() {
        let _ = tx.send(false);
    }
}

#[cfg(target_env = "ohos")]
#[napi]
pub fn on_background() {
    if let Some(tx) = MESSAGES_TX.lock().unwrap().as_mut() {
        let _ = tx.send(true);
    }
}
