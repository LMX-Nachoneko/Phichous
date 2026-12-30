

use anyhow::{Context, Result};
use once_cell::sync::Lazy;
use serde::{Deserialize, Serialize};
use std::sync::{
    atomic::{AtomicU64, Ordering},
    Mutex,
};

use crate::dir;

pub const MAX_RECORDS: usize = 3000;

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Record {

    pub replay_file: Option<String>,
    pub replay_player: Option<String>,
    pub replay_imported: bool,
    pub replay_result_unknown: bool,
    pub replay_mode: Option<String>,
    pub replay_speed: Option<f32>,
    pub replay_rules: Option<String>,

    pub time: i64,


    pub key: String,
    pub name: String,
    pub level: String,
    pub difficulty: f32,
    pub score: u32,
    pub accuracy: f64,
    pub max_combo: u32,
    pub num_of_notes: u32,

    pub counts: [u32; 4],
    pub grade_counts: Option<[u32; 8]>,
    pub grading: Option<prpr::config::JudgeGrading>,

    pub hist: Vec<u32>,

    pub std: f32,
}

impl Record {
    pub fn is_full_combo(&self) -> bool {
        self.num_of_notes > 0 && self.max_combo >= self.num_of_notes
    }


    #[allow(dead_code)]
    pub fn is_all_perfect(&self) -> bool {
        self.num_of_notes > 0 && self.counts[0] >= self.num_of_notes
    }


    pub fn time_text(&self) -> String {
        use chrono::{Local, TimeZone};
        match Local.timestamp_millis_opt(self.time).single() {
            Some(t) => t.format("%Y-%m-%d %H:%M").to_string(),
            None => "-".to_owned(),
        }
    }
}

static RECORDS: Lazy<Mutex<Option<Vec<Record>>>> = Lazy::new(|| Mutex::new(None));
static REVISION: AtomicU64 = AtomicU64::new(0);

pub fn revision() -> u64 {
    REVISION.load(Ordering::Relaxed)
}

fn path() -> Result<String> {
    Ok(format!("{}/history.json", dir::root()?))
}

fn load_inner() -> Vec<Record> {
    (|| -> Result<Vec<Record>> {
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

fn with_records<T>(f: impl FnOnce(&mut Vec<Record>) -> T) -> T {
    let mut guard = RECORDS.lock().unwrap();
    let records = guard.get_or_insert_with(load_inner);
    f(records)
}

pub fn ensure_loaded() {
    with_records(|_| ());
}

pub fn all() -> Vec<Record> {
    with_records(|it| {
        let mut v = it.clone();
        v.sort_by_key(|it| std::cmp::Reverse(it.time));
        v
    })
}

pub fn push(record: Record) -> Result<()> {
    with_records(|it| {
        it.push(record);
        if it.len() > MAX_RECORDS {
            let extra = it.len() - MAX_RECORDS;
            it.drain(..extra);
        }
    });
    REVISION.fetch_add(1, Ordering::Relaxed);
    save()
}

pub fn save() -> Result<()> {
    let text = with_records(|it| serde_json::to_string(it))?;
    let path = path()?;
    crate::transfer::write_atomic(std::path::Path::new(&path), text.as_bytes()).with_context(|| format!("failed to write {path}"))?;
    Ok(())
}

pub fn attach_replay(key: &str, time: i64, path: &std::path::Path) -> Result<()> {
    with_records(|records| {
        if let Some(record) = records.iter_mut().find(|r| r.key == key && r.time == time) {
            record.replay_file = Some(path.to_string_lossy().into_owned());
        }
    });
    REVISION.fetch_add(1, Ordering::Relaxed);
    save()
}

pub fn export_json() -> Result<String> {
    ensure_loaded();
    let text = with_records(|it| serde_json::to_string_pretty(it))?;
    Ok(text)
}

pub fn import_json(text: &str) -> Result<usize> {
    let incoming: Vec<Record> = serde_json::from_str(text).context("invalid score history JSON")?;
    let mut added = 0;
    with_records(|it| {
        for rec in incoming {
            let dup = it.iter().any(|x| x.time == rec.time && x.key == rec.key && x.score == rec.score);
            if !dup {
                it.push(rec);
                added += 1;
            }
        }
        it.sort_by_key(|it| it.time);
        if it.len() > MAX_RECORDS {
            let extra = it.len() - MAX_RECORDS;
            it.drain(..extra);
        }
    });
    if added > 0 {
        REVISION.fetch_add(1, Ordering::Relaxed);
        save()?;
    }
    Ok(added)
}

#[allow(clippy::too_many_arguments)]
pub fn record_play(
    chart_id: Option<i32>,
    local_path: Option<&str>,
    name: &str,
    level: &str,
    difficulty: f32,
    score: u32,
    accuracy: f64,
    max_combo: u32,
    num_of_notes: u32,
    counts: [u32; 4],
    grade_counts: Option<[u32; 8]>,
    grading: Option<prpr::config::JudgeGrading>,
    hist: &[u32],
    std: f32,
) -> Result<i64> {
    let key = if let Some(id) = chart_id {
        format!("id:{id}")
    } else if let Some(path) = local_path {
        format!("local:{path}")
    } else {
        format!("name:{name}|{difficulty:.2}")
    };
    let time = chrono::Utc::now().timestamp_millis();
    push(Record {
        time,
        key,
        name: name.to_owned(),
        level: level.to_owned(),
        difficulty,
        score,
        accuracy,
        max_combo,
        num_of_notes,
        counts,
        grade_counts,
        grading,
        hist: hist.to_vec(),
        std,
        ..Default::default()
    })?;
    Ok(time)
}

#[cfg(test)]
mod grade_tests {
    use super::*;
    #[test]
    fn legacy_history_and_eight_grade_history_roundtrip_without_losing_counts() {
        let old: Record = serde_json::from_str(r#"{"counts":[3,2,1,0],"numOfNotes":6}"#).unwrap();
        assert!(old.grade_counts.is_none() && old.grading.is_none());
        let detailed = Record {
            counts: [2, 1, 1, 1],
            grade_counts: Some([1; 8]),
            grading: Some(prpr::config::JudgeGrading {
                detailed: true,
                ..Default::default()
            }),
            num_of_notes: 8,
            max_combo: 6,
            ..Default::default()
        };
        let restored: Record = serde_json::from_str(&serde_json::to_string(&detailed).unwrap()).unwrap();
        assert_eq!(restored.grade_counts, Some([1; 8]));
        assert!(restored.grading.unwrap().detailed);
        assert!(!restored.is_full_combo() && !restored.is_all_perfect());
    }
}
