// ring buffer of samples for crash reports.
use crate::model::Sample;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub sample: Sample,
}

pub struct Ring {
    buf: Vec<Entry>,
    cap: usize,
    idx: usize,
}

impl Ring {
    pub fn new(cap: usize) -> Self { Self { buf: Vec::with_capacity(cap), cap, idx: 0 } }
    pub fn push(&mut self, s: Sample) {
        let e = Entry { sample: s };
        if self.buf.len() < self.cap {
            self.buf.push(e);
        } else {
            self.buf[self.idx] = e;
            self.idx = (self.idx + 1) % self.cap;
        }
    }
    pub fn entries(&self) -> &[Entry] { &self.buf }
}
