

use anyhow::{Context, Result};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU32, Ordering},
    Mutex,
};

use crate::dir;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Entry {

    pub id: i32,

    pub name: String,

    pub time: i64,
}

static LIST: Lazy<Mutex<Option<Vec<Entry>>>> = Lazy::new(|| Mutex::new(None));

static VERSION: AtomicU32 = AtomicU32::new(0);

pub fn version() -> u32 {
    VERSION.load(Ordering::Relaxed)
}

fn path() -> Result<String> {
    Ok(format!("{}/blacklist.json", dir::root()?))
}

fn now() -> i64 {
    chrono::Utc::now().timestamp_millis()
}

fn load_inner() -> Vec<Entry> {
    (|| -> Result<Vec<Entry>> {
        let path = path()?;
        if !std::path::Path::new(&path).exists() {
            return Ok(Vec::new());
        }
        let text = std::fs::read_to_string(&path).with_context(|| format!("failed to read {path}"))?;
        if text.trim().is_empty() {
            return Ok(Vec::new());
        }
        Ok(serde_json::from_str(&text).with_context(|| format!("failed to parse {path}"))?)
    })()
    .unwrap_or_default()
}

fn with_list<T>(f: impl FnOnce(&mut Vec<Entry>) -> T) -> T {
    let mut guard = LIST.lock().unwrap();
    let list = guard.get_or_insert_with(load_inner);
    f(list)
}

pub fn ensure_loaded() {
    with_list(|_| ());
}

pub fn contains(id: i32) -> bool {
    with_list(|it| it.iter().any(|e| e.id == id))
}

pub fn all() -> Vec<Entry> {
    with_list(|it| {
        let mut v = it.clone();
        v.sort_by_key(|e| e.id);
        v
    })
}

pub fn add(id: i32, name: &str) -> Result<bool> {
    let added = with_list(|it| {
        if let Some(e) = it.iter_mut().find(|e| e.id == id) {
            e.name = name.to_owned();
            e.time = now();
            false
        } else {
            it.push(Entry {
                id,
                name: name.to_owned(),
                time: now(),
            });
            true
        }
    });
    save()?;
    VERSION.fetch_add(1, Ordering::Relaxed);
    Ok(added)
}

pub fn remove(id: i32) -> Result<()> {
    with_list(|it| it.retain(|e| e.id != id));
    save()?;
    VERSION.fetch_add(1, Ordering::Relaxed);
    Ok(())
}

pub fn save() -> Result<()> {
    let text = with_list(|it| serde_json::to_string_pretty(it))?;
    let path = path()?;
    std::fs::write(&path, text).with_context(|| format!("failed to write {path}"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::Entry;

    #[test]
    fn parse_and_default() {
        let list: Vec<Entry> = serde_json::from_str(r#"[{"id":123,"name":"cheater","time":1}]"#).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, 123);

        let list: Vec<Entry> = serde_json::from_str(r#"[{"id":7}]"#).unwrap();
        assert_eq!(list[0].id, 7);
        assert_eq!(list[0].name, "");
        assert_eq!(list[0].time, 0);
    }
}
