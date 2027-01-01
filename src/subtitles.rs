use crate::engine::TranscriptionSegment;
use std::fmt::Write;
use std::path::Path;

pub fn clean_text(text: &str) -> String {
    if text.is_empty() {
        return text.to_string();
    }
    let mut t = text.trim().to_string();
    // Remove common trailing artifacts
    let patterns = [
        "subtitles by",
        "subtitle by",
        "subtitles created by",
        "created by",
        "dimatorzok",
    ];
    for pat in &patterns {
        if t.to_lowercase().ends_with(pat) {
            t = t[..t.len() - pat.len()].trim().to_string();
        }
    }
    t.trim_end_matches(|c| " .,!?:;-".contains(c)).to_string()
}

pub fn clean_segments(segments: &[TranscriptionSegment]) -> Vec<TranscriptionSegment> {
    segments
        .iter()
        .filter_map(|seg| {
            let txt = clean_text(&seg.text);
            if txt.is_empty() {
                None
            } else {
                Some(TranscriptionSegment {
                    text: txt,
                    ..seg.clone()
                })
            }
        })
        .collect()
}

pub fn format_txt(segments: &[TranscriptionSegment]) -> String {
    segments
        .iter()
        .filter(|s| !s.text.trim().is_empty())
        .map(|s| s.text.trim().to_string())
        .collect::<Vec<_>>()
        .join("\n")
}

fn ts(seconds: f32) -> String {
    let total_ms = (seconds * 1000.0).round() as i64;
    let h = total_ms / 3_600_000;
    let m = (total_ms % 3_600_000) / 60_000;
    let s = (total_ms % 60_000) / 1000;
    let ms = total_ms % 1000;
    format!("{:02}:{:02}:{:02},{:03}", h, m, s, ms)
}

pub fn format_srt(segments: &[TranscriptionSegment], granularity: &str) -> String {
    let mut out = String::new();
    let mut idx: u32 = 1;
    for seg in segments {
        let text = seg.text.trim();
        if text.is_empty() {
            continue;
        }
        let entries: Vec<(f32, f32, String)> = match granularity {
            "word" if !seg.words.is_empty() => seg
                .words
                .iter()
                .map(|w| (w.start, w.end, w.word.clone()))
                .collect(),
            "sentence" | "phrase" => {
                let parts: Vec<&str> = if granularity == "sentence" {
                    text.split(|c| c == '.' || c == '!' || c == '?').collect()
                } else {
                    text.split(|c| c == ',' || c == ';' || c == ':' || c == '.').collect()
                };
                let parts: Vec<&str> = parts.into_iter().map(|p| p.trim()).filter(|p| !p.is_empty()).collect();
                if parts.is_empty() {
                    vec![(seg.start, seg.end, text.to_string())]
                } else {
                    let dur = seg.end - seg.start;
                    let per = dur / parts.len() as f32;
                    parts
                        .iter()
                        .enumerate()
                        .map(|(i, p)| {
                            (
                                seg.start + i as f32 * per,
                                seg.start + (i + 1) as f32 * per,
                                p.to_string(),
                            )
                        })
                        .collect()
                }
            }
            _ => vec![(seg.start, seg.end, text.to_string())],
        };
        for (start, end, word) in entries {
            writeln!(out, "{}", idx).ok();
            writeln!(out, "{} --> {}", ts(start), ts(end)).ok();
            writeln!(out, "{}", word).ok();
            writeln!(out).ok();
            idx += 1;
        }
    }
    out
}

pub fn save_outputs(
    segments: &[TranscriptionSegment],
    base_name: &str,
    out_dir: &Path,
    formats: &[&str],
    granularity: &str,
) -> Vec<std::path::PathBuf> {
    let segments = clean_segments(segments);
    let _ = std::fs::create_dir_all(out_dir);
    let mut saved = Vec::new();
    if formats.contains(&"txt") {
        let p = out_dir.join(format!("{}.txt", base_name));
        if let Ok(()) = std::fs::write(&p, format_txt(&segments)) {
            saved.push(p);
        }
    }
    if formats.contains(&"srt") {
        let p = out_dir.join(format!("{}.srt", base_name));
        if let Ok(()) = std::fs::write(&p, format_srt(&segments, granularity)) {
            saved.push(p);
        }
    }
    saved
}
