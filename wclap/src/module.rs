//! Takes the place of `editor.rs` in the plugin's own program, which has no window: the editor is in the page. The original
//! gives its graphs every sample under a lock. Here the audio thread fills buffers of a fixed size without one.

use nih_plug::prelude::Editor;
use nih_plug_vizia::{create_page_editor, ViziaState};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::Arc;
use wclap_nih::module::{Page, PageExtension};
use wclap_nih::Writer;

use crate::messages::{BINS, GROUP, HISTOGRAM, LEVELS, RANGE_DB, SAMPLE_RATE};
use crate::LambParams;

pub(crate) fn default_state() -> Arc<ViziaState> {
    ViziaState::new(|| (1280, 720))
}

pub(crate) fn create(params: Arc<LambParams>, meters: Arc<Meters>) -> Option<Box<dyn Editor>> {
    create_page_editor(params.editor_state.clone(), params, None, Extension { meters, sample_rate: 0.0 })
}

/// 0.68 seconds at 192 kHz. The page asks 30 times a second.
const CAPACITY: usize = 1 << 14;

/// From the audio thread to the main thread. What finds no room is left out.
pub(crate) struct Meters {
    groups: Box<[[AtomicU32; 4]]>,
    // Both only go up, and wrap
    written: AtomicUsize,
    read: AtomicUsize,
    bins: [AtomicU32; BINS],
    samples: AtomicU32,
    sample_rate: AtomicU32,
}

impl Default for Meters {
    fn default() -> Self {
        Self {
            groups: (0..CAPACITY).map(|_| Default::default()).collect(),
            written: AtomicUsize::new(0),
            read: AtomicUsize::new(0),
            bins: std::array::from_fn(|_| AtomicU32::new(0)),
            samples: AtomicU32::new(0),
            sample_rate: AtomicU32::new(48000f32.to_bits()),
        }
    }
}

impl Meters {
    pub(crate) fn set_sample_rate(&self, sample_rate: f32) {
        self.sample_rate.store(sample_rate.to_bits(), Ordering::Relaxed);
    }

    /// The output as the histogram counts it: the amount of the channels' mean. Silence doesn't count.
    pub(crate) fn count(&self, left: &[f32], right: &[f32]) {
        if left.iter().chain(right).all(|sample| *sample == 0.0) {
            return;
        }
        let bins_per_db = (BINS - 2) as f32 / (RANGE_DB.1 - RANGE_DB.0);
        for (left, right) in left.iter().zip(right) {
            let level_db = 20.0 * (0.5 * (left + right)).abs().log10();
            // Rust's casts end at the type's limits, and make NaN a 0
            let bin = ((level_db - RANGE_DB.0) * bins_per_db + 1.0).max(0.0) as usize;
            self.bins[bin.min(BINS - 1)].fetch_add(1, Ordering::Relaxed);
        }
        self.samples.fetch_add(left.len() as u32, Ordering::Relaxed);
    }

    fn push(&self, group: [f32; 4]) {
        let written = self.written.load(Ordering::Relaxed);
        if written.wrapping_sub(self.read.load(Ordering::Acquire)) < CAPACITY {
            for (slot, value) in self.groups[written % CAPACITY].iter().zip(group) {
                slot.store(value.to_bits(), Ordering::Relaxed);
            }
            self.written.store(written.wrapping_add(1), Ordering::Release);
        }
    }

    fn take_groups(&self, w: &mut Writer) {
        let mut read = self.read.load(Ordering::Relaxed);
        while read != self.written.load(Ordering::Acquire) {
            for slot in &self.groups[read % CAPACITY] {
                w.f32(f32::from_bits(slot.load(Ordering::Relaxed)));
            }
            read = read.wrapping_add(1);
            self.read.store(read, Ordering::Release);
        }
    }

    fn take_histogram(&self, w: &mut Writer) {
        w.u32(self.samples.swap(0, Ordering::Relaxed));
        for bin in &self.bins {
            w.u32(bin.swap(0, Ordering::Relaxed));
        }
    }
}

/// The group that the audio thread is filling
pub(crate) struct Group {
    values: [f32; 4],
    samples: usize,
}

impl Default for Group {
    fn default() -> Self {
        Self { values: [0.0, 0.0, f32::MAX, f32::MAX], samples: 0 }
    }
}

impl Group {
    pub(crate) fn add(&mut self, levels: [f32; 2], gains: [f32; 2], meters: &Meters) {
        for channel in 0..2 {
            // max() and min() leave out NaN
            self.values[channel] = self.values[channel].max(levels[channel].abs());
            self.values[channel + 2] = self.values[channel + 2].min(gains[channel].abs());
        }
        self.samples += 1;
        if self.samples == GROUP {
            meters.push(self.values);
            *self = Self::default();
        }
    }
}

struct Extension {
    meters: Arc<Meters>,
    // What the page has
    sample_rate: f32,
}

impl PageExtension for Extension {
    fn opened(&mut self, page: &Page) {
        // Left from an editor that is gone
        self.meters.take_groups(&mut Writer::default());
        self.meters.take_histogram(&mut Writer::default());
        self.sample_rate = 0.0;
        self.update(page);
    }

    fn update(&mut self, page: &Page) {
        let sample_rate = f32::from_bits(self.meters.sample_rate.load(Ordering::Relaxed));
        if sample_rate != self.sample_rate {
            self.sample_rate = sample_rate;
            page.send(SAMPLE_RATE, &sample_rate.to_le_bytes());
        }
        let mut levels = Writer::default();
        self.meters.take_groups(&mut levels);
        if !levels.0.is_empty() {
            page.send(LEVELS, &levels.0);
        }
        if self.meters.samples.load(Ordering::Relaxed) > 0 {
            let mut histogram = Writer::default();
            self.meters.take_histogram(&mut histogram);
            page.send(HISTOGRAM, &histogram.0);
        }
    }
}
