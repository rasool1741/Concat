// SPDX-License-Identifier: AGPL-3.0-or-later
// SPDX-FileCopyrightText: 2026 Jareer and Concat contributors

//! VoxaLocal's transcription engine, in-process.
//!
//! VoxaLocal is the offline Persian and English dictation studio built on
//! TinyASR (a ~60M-parameter Zipformer2 int4). This crate runs the very same
//! library, at the very same 16 kHz mono it expects, over a clip's window
//! and turns the timed words into the [`Segment`]s the captions sheet
//! already knows how to lay on the timeline.
//!
//! The models are the ones VoxaLocal unpacked on this machine
//! (`en-fa.tzf` and `silero_vad.onnx`, plain or `.gz`), looked for in
//! VoxaLocal's data folder and in the extra folders the caller passes
//! (`<concat data>/voxa-models`), or wherever `CONCAT_VOXA_MODELS` points.
//! Unlike the Gemini engine nothing leaves the computer.
//!
//! One model instance is kept loaded between runs: loading reads and
//! parses the recognizer, about 35 MB, which is the slow part of a short
//! clip. Transcription itself is one-at-a-time, through the static lock.

use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, OnceLock};

use concat_media::{AudioDecoder, AudioOptions, SampleFormat};
use concat_speech::JobStage;
use concat_speech::transcribe::Segment;

/// The sample rate TinyASR reads: 16 kHz, mono.
pub const SAMPLE_RATE: u32 = 16_000;

/// The recognizer file VoxaLocal ships.
pub const ASR_FILE: &str = "en-fa.tzf";
/// The voice-activity model VoxaLocal ships beside it.
pub const VAD_FILE: &str = "silero_vad.onnx";

/// Beam width the file transcription uses in VoxaLocal.
pub const BEAM: usize = 4;

/// Returned when no VoxaLocal model can be found; the sheet turns it into
/// a translated message.
pub const NO_MODELS: &str = "voxa: no model files";

/// Returned when the run was cancelled.
pub const CANCELLED: &str = "cancelled";

/// The speech languages the sheet offers: the label shown, then the
/// language codes handed to TinyASR. The en-fa model carries both.
pub const LANGUAGES: [(&str, &[&str]); 3] = [
    ("فارسی", &["fa"]),
    ("English", &["en"]),
    ("خودکار", &["fa", "en"]),
];

/// The clip to caption, as a worker needs it: the same shape as the
/// Gemini engine's [`Source`], so the sheet can build either from one clip.
pub struct Source {
    /// The media file.
    pub path: String,
    /// Which of its audio streams; `None` is the first.
    pub audio_stream: Option<u32>,
    /// Seconds into the file where the clip's window begins.
    pub source_start: f64,
    /// Seconds of source the clip covers (`duration * speed`).
    pub window: f64,
}

/// A recognizer and a VAD model found on disk, either possibly `.gz`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModelFiles {
    /// Path to the `.tzf` or `.tzf.gz`.
    pub asr: PathBuf,
    /// Path to the `silero_vad.onnx` or `.onnx.gz`.
    pub vad: PathBuf,
    /// The folder they were found in.
    pub dir: PathBuf,
}

/// Where VoxaLocal keeps its models, followed by the caller's extra
/// folders (Concat's own `voxa-models` first, so a hand-placed copy wins).
pub fn model_dirs(extra: &[PathBuf]) -> Vec<PathBuf> {
    let mut dirs: Vec<PathBuf> = extra.to_vec();
    if let Some(dir) = std::env::var_os("CONCAT_VOXA_MODELS") {
        dirs.push(PathBuf::from(dir));
    }
    // VoxaLocal is a Tauri app whose identifier is com.voxlocal.studio: its
    // app-local data folder is `VoxaLocal` on Windows and the identifier
    // everywhere else. Both names are checked, on every platform.
    #[cfg(target_os = "windows")]
    if let Some(base) = std::env::var_os("LOCALAPPDATA") {
        let base = PathBuf::from(base);
        dirs.push(base.join("VoxaLocal").join("models"));
        dirs.push(base.join("com.voxlocal.studio").join("models"));
    }
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        let support = PathBuf::from(home)
            .join("Library")
            .join("Application Support");
        dirs.push(support.join("VoxaLocal").join("models"));
        dirs.push(support.join("com.voxlocal.studio").join("models"));
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let base = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .or_else(|| {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".local").join("share"))
            });
        if let Some(base) = base {
            dirs.push(base.join("VoxaLocal").join("models"));
            dirs.push(base.join("com.voxlocal.studio").join("models"));
        }
    }
    dirs
}

/// The first folder in [`model_dirs`] that holds both files.
pub fn find_models(extra: &[PathBuf]) -> Option<ModelFiles> {
    for dir in model_dirs(extra) {
        let asr = find_file(&dir, ASR_FILE);
        let vad = find_file(&dir, VAD_FILE);
        if let (Some(asr), Some(vad)) = (asr, vad) {
            return Some(ModelFiles { asr, vad, dir });
        }
    }
    None
}

/// `dir/name` if it is there, else `dir/name.gz` if that is.
fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    let plain = dir.join(name);
    if plain.is_file() {
        return Some(plain);
    }
    let gz = dir.join(format!("{name}.gz"));
    gz.is_file().then_some(gz)
}

/// Reads a model file, unpacking it when it ends in `.gz` (VoxaLocal
/// ships and stores the compressed form).
fn read_model(path: &Path) -> Result<Vec<u8>, String> {
    let show = || path.display().to_string();
    let bytes = std::fs::read(path).map_err(|error| format!("{}: {error}", show()))?;
    let gz = path
        .extension()
        .is_some_and(|extension| extension.eq_ignore_ascii_case("gz"));
    if !gz {
        return Ok(bytes);
    }
    let mut out = Vec::new();
    flate2::read::GzDecoder::new(&bytes[..])
        .read_to_end(&mut out)
        .map_err(|error| format!("{}: {error}", show()))?;
    Ok(out)
}

/// The model kept loaded between runs, and which files it came from.
struct Loaded {
    asr: PathBuf,
    vad: PathBuf,
    models: tinyasr::Models,
}

static LOADED: OnceLock<Mutex<Option<Loaded>>> = OnceLock::new();

/// Runs `work` with the models for `files`, loading them (or reloading,
/// when the files changed) first. The lock is held for the whole run,
/// which is what keeps two transcriptions from sharing one model.
fn with_models<R>(
    files: &ModelFiles,
    threads: usize,
    work: impl FnOnce(&tinyasr::Models) -> R,
) -> Result<R, String> {
    let lock = LOADED.get_or_init(|| Mutex::new(None));
    let mut guard = lock
        .lock()
        .map_err(|_| "VoxaLocal model lock is poisoned".to_owned())?;
    let stale = guard
        .as_ref()
        .is_none_or(|loaded| loaded.asr != files.asr || loaded.vad != files.vad);
    if stale {
        *guard = None;
        let asr = read_model(&files.asr)?;
        let vad = read_model(&files.vad)?;
        let mut models = tinyasr::Models::load(tinyasr::Files {
            asr: &asr,
            vad: &vad,
        })
        .map_err(|error| format!("TinyASR model could not be loaded: {error}"))?;
        if threads > 1 {
            models.set_threads(threads);
        }
        *guard = Some(Loaded {
            asr: files.asr.clone(),
            vad: files.vad.clone(),
            models,
        });
    }
    let loaded = guard.as_ref().expect("loaded just above");
    Ok(work(&loaded.models))
}

/// Seconds of sound a decoding pass at most runs over: TinyASR cuts its
/// pieces at 20 s, which is what the progress bar counts.
const PIECE_SECONDS: f32 = 20.0;

/// Transcribes the clip's window with VoxaLocal's TinyASR. Blocks: run it
/// on a worker. `language` is a row of [`LANGUAGES`]; `extra` is passed to
/// [`find_models`]. Cancelling sets `cancel`; the error is then [`CANCELLED`].
pub fn transcribe(
    source: &Source,
    language: usize,
    extra: &[PathBuf],
    cancel: &AtomicBool,
    mut progress: impl FnMut(JobStage),
) -> Result<Vec<Segment>, String> {
    let Some(files) = find_models(extra) else {
        return Err(NO_MODELS.to_owned());
    };
    progress(JobStage::Reading);
    let mut decoder = AudioDecoder::open(
        &source.path,
        &AudioOptions {
            start: Some(source.source_start),
            duration: Some(source.window),
            filters: Vec::new(),
            rate: SAMPLE_RATE,
            channels: 1,
            format: SampleFormat::F32,
            stream: source.audio_stream.map(|index| index as usize),
        },
    )
    .map_err(|error| error.to_string())?;
    let pcm = decoder
        .collect_f32()
        .map_err(|error| error.to_string())?;
    if pcm.is_empty() {
        return Err("The clip's sound is empty or could not be decoded".to_owned());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(CANCELLED.to_owned());
    }
    progress(JobStage::Loading);
    let threads = std::thread::available_parallelism()
        .map(|count| count.get())
        .unwrap_or(1)
        .clamp(1, 4);
    let langs: &[&str] = LANGUAGES
        .get(language)
        .map(|row| row.1)
        .unwrap_or(&["fa"]);
    let result = with_models(&files, threads, |models| {
        let total = pcm.len() as f32 / SAMPLE_RATE as f32;
        let mut words: Vec<tinyasr::Word> = Vec::new();
        let mut pieces = tinyasr::Transcription::new(models, &pcm, langs, BEAM);
        while let Some(piece) = pieces.next() {
            if cancel.load(Ordering::Relaxed) {
                return Err(CANCELLED.to_owned());
            }
            words.extend(piece);
            let done = (pieces.position() / total.max(f32::EPSILON)).clamp(0.0, 0.95);
            let next = (done + PIECE_SECONDS / total.max(PIECE_SECONDS)).min(1.0);
            progress(JobStage::Working { done, next });
            if cancel.load(Ordering::Relaxed) {
                return Err(CANCELLED.to_owned());
            }
        }
        if cancel.load(Ordering::Relaxed) {
            return Err(CANCELLED.to_owned());
        }
        progress(JobStage::Working {
            done: 1.0,
            next: 1.0,
        });
        Ok(segments_of(&words))
    })?;
    result
}

/// Groups TinyASR's timed words into caption segments, the way VoxaLocal
/// builds its SRT: a cue ends at eight words, at a pause longer than
/// 0.4 s, after 4.5 s, or at a sentence's closing mark. `join` words are
/// written without the space before them.
fn segments_of(words: &[tinyasr::Word]) -> Vec<Segment> {
    let mut out = Vec::new();
    let mut cue: Vec<&tinyasr::Word> = Vec::new();
    let mut start = 0.0f32;
    for word in words {
        if word.text.trim().is_empty() {
            continue;
        }
        if cue.is_empty() {
            start = word.start;
            cue.push(word);
            continue;
        }
        let last = *cue.last().expect("cue is not empty");
        let gap = word.start - last.end;
        let span = word.end - start;
        let sentence_end = last
            .text
            .chars()
            .last()
            .is_some_and(|c| matches!(c, '.' | '!' | '?' | '؟' | '…'));
        if cue.len() >= 8 || gap > 0.4 || span > 4.5 || sentence_end {
            out.push(segment_of(start, last.end, &cue));
            cue.clear();
            start = word.start;
        }
        cue.push(word);
    }
    if let Some(last) = cue.last() {
        out.push(segment_of(start, last.end, &cue));
    }
    out
}

/// One cue from its words.
fn segment_of(start: f32, end: f32, words: &[&tinyasr::Word]) -> Segment {
    let mut text = String::new();
    for (index, word) in words.iter().enumerate() {
        if index > 0 && !word.join {
            text.push(' ');
        }
        text.push_str(&word.text);
    }
    Segment {
        start: f64::from(start),
        end: f64::from(end.max(start)),
        text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(text: &str, start: f32, end: f32) -> tinyasr::Word {
        tinyasr::Word {
            text: text.to_owned(),
            start,
            end,
            join: false,
        }
    }

    #[test]
    fn a_cue_closes_at_eight_words() {
        let words: Vec<_> = (0..10)
            .map(|i| word(&format!("w{i}"), i as f32 * 0.2, i as f32 * 0.2 + 0.15))
            .collect();
        let segments = segments_of(&words);
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].text, "w0 w1 w2 w3 w4 w5 w6 w7");
        assert_eq!(segments[1].text, "w8 w9");
    }

    #[test]
    fn a_pause_or_sentence_end_closes_a_cue() {
        let words = vec![
            word("سلام", 0.0, 0.3),
            word("دنیا.", 0.3, 0.7),
            word("next", 0.8, 1.0),
            word("one", 1.6, 1.9),
        ];
        let segments = segments_of(&words);
        assert_eq!(segments.len(), 3);
        assert_eq!(segments[0].text, "سلام دنیا.");
        assert_eq!(segments[1].text, "next");
        assert_eq!(segments[2].text, "one");
        assert_eq!((segments[0].start, segments[0].end), (0.0, 0.7));
    }

    #[test]
    fn joined_words_have_no_space_before_them() {
        let mut second = word("!", 0.2, 0.25);
        second.join = true;
        let segments = segments_of(&[word("hello", 0.0, 0.2), second]);
        assert_eq!(segments.len(), 1);
        assert_eq!(segments[0].text, "hello!");
    }

    #[test]
    fn every_language_row_names_a_nonempty_code_list() {
        for (label, codes) in LANGUAGES {
            assert!(!label.is_empty());
            assert!(!codes.is_empty());
        }
    }
}
