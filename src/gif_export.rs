//! Records an automaton generation by generation and writes an animated GIF.

use std::borrow::Cow;
use std::fs::File;
use std::io::BufWriter;
use std::path::Path;

use crate::automaton::{Automaton, CellShade};
use crate::grid::Bounds;

/// Number of palette entries used for cooling cells.
const COOLING_LEVELS: u8 = 8;
const BACKGROUND: [u8; 3] = [26, 26, 26];
const ALIVE: [u8; 3] = [64, 64, 191];
const COOLING_HOT: [u8; 3] = [150, 90, 200];

/// The GIF palette: background, alive, then cooling colours from nearly cold to just died.
pub fn palette() -> Vec<u8> {
    let mut palette = Vec::new();
    palette.extend_from_slice(&BACKGROUND);
    palette.extend_from_slice(&ALIVE);
    for level in 1..=COOLING_LEVELS {
        let t = level as f32 / COOLING_LEVELS as f32 * 0.8;
        for c in 0..3 {
            let mixed = BACKGROUND[c] as f32 + (COOLING_HOT[c] as f32 - BACKGROUND[c] as f32) * t;
            palette.push(mixed.round() as u8);
        }
    }
    palette
}

/// The palette index for a cell shade.
pub fn palette_index(shade: CellShade) -> u8 {
    match shade {
        CellShade::Empty => 0,
        CellShade::Alive => 1,
        CellShade::Cooling(remaining) => {
            let level = (remaining.clamp(0.0, 1.0) * COOLING_LEVELS as f32)
                .ceil()
                .max(1.0) as u8;
            1 + level
        }
    }
}

/// One captured generation, stored sparsely.
#[derive(Clone, Debug, Default)]
struct Frame {
    cells: Vec<(i64, i64, u8)>,
}

/// Options for writing a GIF.
#[derive(Clone, Copy, Debug)]
pub struct GifOptions {
    /// Pixels per cell side.
    pub scale: u32,
    /// Time each frame is shown, in milliseconds. GIFs store this in 10 ms units.
    pub frame_delay_ms: u32,
    /// Empty cells to leave around the pattern.
    pub margin: i64,
    /// A fixed area to draw. When `None`, the area covers every recorded frame.
    pub view: Option<Bounds>,
}

impl Default for GifOptions {
    fn default() -> Self {
        Self {
            scale: 4,
            frame_delay_ms: 80,
            margin: 2,
            view: None,
        }
    }
}

/// Collects frames from an automaton for a GIF.
#[derive(Clone, Debug, Default)]
pub struct GifRecorder {
    frames: Vec<Frame>,
    extent: Option<Bounds>,
}

impl GifRecorder {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn len(&self) -> usize {
        self.frames.len()
    }

    pub fn is_empty(&self) -> bool {
        self.frames.is_empty()
    }

    /// Records the automaton's current generation.
    pub fn capture(&mut self, automaton: &dyn Automaton) {
        let mut frame = Frame::default();
        if let Some(b) = automaton.bounds() {
            for y in b.min_y..=b.max_y {
                for x in b.min_x..=b.max_x {
                    let index = palette_index(automaton.shade(x, y));
                    if index != 0 {
                        frame.cells.push((x, y, index));
                    }
                }
            }
            self.extent = Some(match self.extent {
                Some(e) => e.union(&b),
                None => b,
            });
        }
        self.frames.push(frame);
    }

    /// Writes the recorded frames as a looping GIF.
    pub fn save(
        &self,
        path: impl AsRef<Path>,
        options: GifOptions,
    ) -> Result<(), Box<dyn std::error::Error>> {
        if self.frames.is_empty() {
            return Err("no frames were recorded".into());
        }
        let view = options
            .view
            .or(self.extent)
            .unwrap_or(Bounds::point(0, 0))
            .expand(options.margin);
        let scale = options.scale.max(1) as usize;
        let width = view.width() * scale;
        let height = view.height() * scale;
        if width > u16::MAX as usize || height > u16::MAX as usize {
            return Err(format!(
                "a {width}x{height} GIF is too large; lower the scale or the number of steps"
            )
            .into());
        }

        let file = BufWriter::new(File::create(path)?);
        let mut encoder = gif::Encoder::new(file, width as u16, height as u16, &palette())?;
        encoder.set_repeat(gif::Repeat::Infinite)?;
        let delay = (options.frame_delay_ms / 10).max(1) as u16;
        let mut pixels = vec![0u8; width * height];
        for frame in &self.frames {
            pixels.fill(0);
            for &(x, y, index) in &frame.cells {
                if !view.contains(x, y) {
                    continue;
                }
                let px = (x - view.min_x) as usize * scale;
                let py = (y - view.min_y) as usize * scale;
                for row in py..py + scale {
                    pixels[row * width + px..row * width + px + scale].fill(index);
                }
            }
            let mut gif_frame = gif::Frame {
                width: width as u16,
                height: height as u16,
                buffer: Cow::Borrowed(&pixels),
                delay,
                ..Default::default()
            };
            gif_frame.dispose = gif::DisposalMethod::Keep;
            encoder.write_frame(&gif_frame)?;
        }
        Ok(())
    }
}

/// Steps `automaton` `steps` times, recording the start and every generation, and writes a GIF.
pub fn export_gif(
    automaton: &mut dyn Automaton,
    steps: usize,
    path: impl AsRef<Path>,
    options: GifOptions,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut recorder = GifRecorder::new();
    recorder.capture(automaton);
    for _ in 0..steps {
        automaton.step();
        recorder.capture(automaton);
    }
    recorder.save(path, options)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::automaton::Seed;
    use crate::uw::AdvancedUlamWarburtonCA;

    #[test]
    fn writes_a_readable_gif() {
        let mut ca = AdvancedUlamWarburtonCA::new(5, 1);
        Seed::Plus.plant(&mut ca);
        let path = std::env::temp_dir().join(format!("cosmos-test-{}.gif", std::process::id()));
        export_gif(
            &mut ca,
            10,
            &path,
            GifOptions {
                scale: 2,
                ..Default::default()
            },
        )
        .unwrap();

        let mut decoder = gif::DecodeOptions::new()
            .read_info(File::open(&path).unwrap())
            .unwrap();
        let mut frames = 0;
        while decoder.read_next_frame().unwrap().is_some() {
            frames += 1;
        }
        assert_eq!(frames, 11);
        let b = ca.bounds().unwrap().expand(2);
        assert!(decoder.width() as usize >= b.width() * 2);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn palette_indices_fit_the_palette() {
        let entries = palette().len() / 3;
        for shade in [
            CellShade::Empty,
            CellShade::Alive,
            CellShade::Cooling(0.01),
            CellShade::Cooling(1.0),
        ] {
            assert!((palette_index(shade) as usize) < entries);
        }
    }
}
