use std::sync::{
    Arc,
    atomic::{AtomicU64, Ordering},
};
use std::time::Instant;

pub trait Clock {
    fn now_ms(&self) -> u64;
}

#[derive(Debug)]
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub fn new() -> Self {
        Self { start: Instant::now() }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        Self::new()
    }
}

impl Clock for SystemClock {
    fn now_ms(&self) -> u64 {
        self.start.elapsed().as_millis() as u64
    }
}

#[derive(Debug, Clone, Default)]
pub struct MockClock {
    now: Arc<AtomicU64>,
}

impl MockClock {
    pub fn advance(&self, ms: u64) {
        self.now.fetch_add(ms, Ordering::SeqCst);
    }
}

impl Clock for MockClock {
    fn now_ms(&self) -> u64 {
        self.now.load(Ordering::SeqCst)
    }
}

pub type SharedBuffer = Arc<Vec<[f32; 2]>>;

#[derive(Debug, Clone)]
pub struct Entry {
    pub id: u64,
    pub key: String,
    pub buffer: SharedBuffer,
    pub duration_ms: u64,
    pub repeats_left: u32,
    pub repeat_total: u32,
    pub gap_ms: u64,
    pub volume: f32,
    pub last_end_ms: Option<u64>,
    pub started: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PushOutcome {
    Queued { id: u64 },
    Coalesced { id: u64 },
    QueueFull,
}

fn ready(entry: &Entry, now_ms: u64) -> bool {
    entry.last_end_ms.is_none_or(|end| now_ms >= end + entry.gap_ms)
}

pub struct Scheduler<C: Clock> {
    clock: C,
    entries: Vec<Entry>,
    cursor: usize,
    last_played: Option<u64>,
    next_id: u64,
    max_entries: usize,
    max_seconds: u64,
}

impl<C: Clock> Scheduler<C> {
    pub fn new(clock: C, max_entries: usize, max_seconds: u64) -> Self {
        Self { clock, entries: Vec::new(), cursor: 0, last_played: None, next_id: 1, max_entries: max_entries.max(1), max_seconds }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn find(&self, id: u64) -> Option<&Entry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn now_ms(&self) -> u64 {
        self.clock.now_ms()
    }

    pub fn set_limits(&mut self, max_entries: usize, max_seconds: u64) {
        self.max_entries = max_entries.max(1);
        self.max_seconds = max_seconds;
    }

    pub fn push(&mut self, key: String, buffer: SharedBuffer, duration_ms: u64, repeats: u32, gap_ms: u64, volume: f32) -> PushOutcome {
        let repeats = repeats.max(1);
        if let Some(existing) = self.entries.iter().find(|e| !e.started && e.key == key && e.repeat_total == repeats && e.gap_ms == gap_ms && e.volume == volume) {
            return PushOutcome::Coalesced { id: existing.id };
        }
        if self.entries.len() >= self.max_entries {
            return PushOutcome::QueueFull;
        }
        let queued_ms: u64 = self.entries.iter().map(|e| e.repeats_left as u64 * e.duration_ms + e.repeats_left.saturating_sub(1) as u64 * e.gap_ms).sum();
        let new_ms = repeats as u64 * duration_ms + repeats.saturating_sub(1) as u64 * gap_ms;
        if queued_ms + new_ms > self.max_seconds * 1000 {
            return PushOutcome::QueueFull;
        }
        let id = self.next_id;
        self.next_id += 1;
        self.entries.push(Entry { id, key, buffer, duration_ms, repeats_left: repeats, repeat_total: repeats, gap_ms, volume, last_end_ms: None, started: false });
        PushOutcome::Queued { id }
    }

    pub fn next(&self) -> Option<usize> {
        if self.entries.is_empty() {
            return None;
        }
        let now = self.clock.now_ms();
        if self.entries.len() == 1 {
            return ready(&self.entries[0], now).then_some(0);
        }
        let len = self.entries.len();
        for step in 0..len {
            let index = (self.cursor + step) % len;
            let entry = &self.entries[index];
            if Some(entry.id) != self.last_played && ready(entry, now) {
                return Some(index);
            }
        }
        None
    }

    pub fn finish(&mut self, id: u64, end_ms: u64) {
        let Some(index) = self.entries.iter().position(|e| e.id == id) else { return };
        let entry = &mut self.entries[index];
        entry.last_end_ms = Some(end_ms);
        entry.started = true;
        entry.repeats_left -= 1;
        self.last_played = Some(id);
        if entry.repeats_left == 0 {
            self.entries.remove(index);
        }
        if self.entries.is_empty() {
            self.cursor = 0;
        } else if self.entries.get(index).is_none_or(|e| e.id != id) {
            self.cursor = index % self.entries.len();
        } else {
            self.cursor = (index + 1) % self.entries.len();
        }
    }

    pub fn wait_until(&self) -> Option<u64> {
        let mut earliest = None;
        for entry in &self.entries {
            let end = entry.last_end_ms?;
            let at = end + entry.gap_ms;
            earliest = Some(earliest.map_or(at, |best: u64| best.min(at)));
        }
        earliest
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.cursor = 0;
        self.last_played = None;
    }
}
