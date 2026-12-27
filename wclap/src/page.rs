//! The editor's side in the web page. The plugin runs here, too, but without audio: what its audio thread writes into the
//! graphs' buffers comes from the module.

use cyma::utils::{HistogramBuffer, MinimaBuffer, PeakBuffer, VisualizerBuffer};
use std::sync::{Arc, Mutex};
use wclap_nih::{page, Reader};

use crate::messages::{BINS, GROUP, HISTOGRAM, LEVELS, SAMPLE_RATE};

/// The histogram's values fall to a quarter in a second, as in `HistogramBuffer::new(256, 1.0)`
const DECAY_SECONDS: f64 = 1.0;

#[derive(Clone)]
pub(crate) struct Buffers {
    pub(crate) levels: [Arc<Mutex<PeakBuffer>>; 2],
    pub(crate) gains: [Arc<Mutex<MinimaBuffer>>; 2],
    pub(crate) histogram: Arc<Mutex<HistogramBuffer>>,
}

/// `new_duration` says so when the graphs' time has changed.
pub(crate) fn connect(buffers: Buffers, new_duration: impl Fn() -> Option<f32> + 'static) {
    let graphs = buffers.clone();
    page::every_frame(move || {
        if let Some(seconds) = new_duration() {
            graphs.levels.iter().for_each(|buffer| buffer.lock().unwrap().set_duration(seconds));
            graphs.gains.iter().for_each(|buffer| buffer.lock().unwrap().set_duration(seconds));
        }
        true
    });

    let mut sample_rate = 48000.0;
    page::on_receive(move |message_type, payload| {
        let mut r = Reader(payload);
        match message_type {
            SAMPLE_RATE => {
                if let Some(rate) = r.f32() {
                    sample_rate = rate;
                    let groups_per_second = rate / GROUP as f32;
                    buffers.levels.iter().for_each(|buffer| buffer.lock().unwrap().set_sample_rate(groups_per_second));
                    buffers.gains.iter().for_each(|buffer| buffer.lock().unwrap().set_sample_rate(groups_per_second));
                    buffers.histogram.lock().unwrap().set_sample_rate(rate);
                }
            }
            LEVELS => {
                let mut group = [0.0; 4];
                while r.f32s(&mut group).is_some() {
                    for channel in 0..2 {
                        buffers.levels[channel].lock().unwrap().enqueue(group[channel]);
                        buffers.gains[channel].lock().unwrap().enqueue(group[channel + 2]);
                    }
                }
            }
            HISTOGRAM => {
                let weight = 0.25f64.powf(1.0 / (DECAY_SECONDS * sample_rate as f64));
                let mut histogram = buffers.histogram.lock().unwrap();
                let Some(samples) = r.u32() else { return };
                let decay = weight.powf(samples as f64) as f32;
                for bin in 0..BINS {
                    let count = r.u32().unwrap_or_default();
                    histogram[bin] = histogram[bin] * decay + count as f32 * (1.0 - weight) as f32;
                }
            }
            _ => (),
        }
    });
}
