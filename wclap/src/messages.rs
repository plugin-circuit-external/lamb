//! What the module tells the editor in the web page, besides parameters and state.

use wclap_nih::FIRST_PLUGIN_TYPE;

/// f32
pub(crate) const SAMPLE_RATE: u8 = FIRST_PLUGIN_TYPE;
/// Four f32 for each group of samples: the highest level left and right, the lowest gain left and right
pub(crate) const LEVELS: u8 = FIRST_PLUGIN_TYPE + 1;
/// u32: the number of samples, then an u32 for each bin: how many of them were in it
pub(crate) const HISTOGRAM: u8 = FIRST_PLUGIN_TYPE + 2;

/// Samples of a group in LEVELS. The graphs have 1171 points, for a second or more.
pub(crate) const GROUP: usize = 8;
pub(crate) const BINS: usize = 256;
/// The editor's graphs all have it, `METER_MIN` and `METER_MAX` there
pub(crate) const RANGE_DB: (f32, f32) = (-52.3, 3.05);
