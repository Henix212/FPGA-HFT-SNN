use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Serialize, Deserialize)]
pub struct SessionMeta {
    pub exchange: String,
    pub symbol: String,
    pub streams: Vec<String>,
    pub rest_snapshot: String,
    pub started_at_utc: String,
    pub ended_at_utc: Option<String>,
    pub status: String,
    pub resync_count: u64,
    pub gap_count: u64,
    pub event_count: u64,
    pub depth_count: u64,
    pub trade_count: u64,
    pub bad_messages: u64,
    pub notes: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SnapshotRest {
    #[serde(rename = "lastUpdateId")]
    pub last_update_id: u64,
    pub bids: Vec<[String; 2]>,
    pub asks: Vec<[String; 2]>,
}

pub struct SessionWriter {
    dir: PathBuf,
    events: BufWriter<File>,
    pub meta: SessionMeta,
    next_seq: u64,
}

impl SessionWriter {
    pub fn create(root: &Path, symbol: &str, rest_url: &str) -> Result<Self> {
        let sym = symbol.to_lowercase();
        let stamp = Utc::now().format("%Y%m%d_%H%M%S");
        let dir = root
            .join("data/raw/binance")
            .join(&sym)
            .join("sessions")
            .join(format!("session_{stamp}"));
        fs::create_dir_all(&dir).with_context(|| format!("mkdir {}", dir.display()))?;

        let events_path = dir.join("events.jsonl");
        let file = File::create(&events_path)?;
        let events = BufWriter::with_capacity(256 * 1024, file);

        let meta = SessionMeta {
            exchange: "binance_spot".into(),
            symbol: symbol.to_uppercase(),
            streams: vec![
                format!("{}@depth@100ms", sym),
                format!("{}@aggTrade", sym),
            ],
            rest_snapshot: rest_url.to_string(),
            started_at_utc: Utc::now().to_rfc3339(),
            ended_at_utc: None,
            status: "running".into(),
            resync_count: 0,
            gap_count: 0,
            event_count: 0,
            depth_count: 0,
            trade_count: 0,
            bad_messages: 0,
            notes: String::new(),
        };

        let w = Self {
            dir,
            events,
            meta,
            next_seq: 0,
        };
        w.write_meta()?;
        Ok(w)
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn write_snapshot(&mut self, idx: u32, snap: &SnapshotRest) -> Result<()> {
        let path = self.dir.join(format!("snapshot_{idx:04}.json"));
        let f = File::create(&path)?;
        serde_json::to_writer_pretty(f, snap)?;
        Ok(())
    }

    pub fn write_event(
        &mut self,
        ty: &str,
        recv_ts_ns: u64,
        exch_ts_ms: Option<u64>,
        payload: Value,
        is_depth: bool,
        is_trade: bool,
    ) -> Result<()> {
        let seq = self.next_seq;
        self.next_seq += 1;
        self.meta.event_count += 1;
        if is_depth {
            self.meta.depth_count += 1;
        }
        if is_trade {
            self.meta.trade_count += 1;
        }

        let mut obj = serde_json::Map::new();
        obj.insert("seq".into(), seq.into());
        obj.insert("recv_ts_ns".into(), recv_ts_ns.into());
        if let Some(t) = exch_ts_ms {
            obj.insert("exch_ts_ms".into(), t.into());
        }
        obj.insert("type".into(), ty.into());
        obj.insert("payload".into(), payload);

        serde_json::to_writer(&mut self.events, &Value::Object(obj))?;
        self.events.write_all(b"\n")?;
        Ok(())
    }

    pub fn flush(&mut self) -> Result<()> {
        self.events.flush()?;
        self.write_meta()?;
        Ok(())
    }

    pub fn finalize(&mut self, status: &str) -> Result<()> {
        self.meta.status = status.into();
        self.meta.ended_at_utc = Some(Utc::now().to_rfc3339());
        self.events.flush()?;
        self.write_meta()?;
        Ok(())
    }

    fn write_meta(&self) -> Result<()> {
        let path = self.dir.join("meta.json");
        let f = File::create(path)?;
        serde_json::to_writer_pretty(f, &self.meta)?;
        Ok(())
    }
}
