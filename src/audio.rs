use rustfft::{FftPlanner, num_complex::Complex};
use serde::Serialize;

#[derive(Serialize)]
pub struct TranscribeResponse {
    pub sonic_pi_code: String,
    pub analysis: AudioAnalysis,
    pub transcription_notes: Vec<TranscribedNote>,
}

#[derive(Serialize)]
pub struct AudioAnalysis {
    pub duration_seconds: f64,
    pub detected_bpm: f64,
    pub total_onsets: usize,
    pub peak_frequency: f64,
    pub average_energy: f64,
}

#[derive(Serialize)]
pub struct TranscribedNote {
    pub time: f64,
    pub frequency: f64,
    pub midi_note: u8,
    pub note_name: String,
    pub velocity: f64,
    pub duration: f64,
}

/// Main transcription pipeline:
/// samples → FFT → onset detection → pitch tracking → beat grid → Sonic Pi code
pub fn transcribe_audio(samples: &[f64], sample_rate: u32) -> TranscribeResponse {
    let sr = sample_rate as f64;
    let duration = samples.len() as f64 / sr;

    // Step 1: Compute overall spectrum for peak frequency
    let spectrum = compute_fft(samples, 2048);
    let peak_freq = find_peak_frequency(&spectrum, sr, 2048);

    // Step 2: Compute average energy
    let avg_energy = if samples.is_empty() { 0.0 } else { samples.iter().map(|s| s.abs()).sum::<f64>() / samples.len() as f64 };

    // Step 3: Onset detection via spectral flux
    let onsets = detect_onsets(samples, sample_rate);

    // Step 4: Pitch detection at each onset
    let mut notes: Vec<TranscribedNote> = Vec::new();
    let window_size = 2048usize;

    for (i, &onset_time) in onsets.iter().enumerate() {
        let start_sample = (onset_time * sr) as usize;
        let end_sample = if i + 1 < onsets.len() {
            (onsets[i + 1] * sr) as usize
        } else {
            (start_sample + window_size).min(samples.len())
        };

        if end_sample <= samples.len() && end_sample > start_sample {
            let window = &samples[start_sample..end_sample];
            let freq = detect_pitch_autocorrelation(window, sample_rate);
            let midi = freq_to_midi(freq);
            let note_name = midi_to_name(midi);

            // Velocity from RMS energy in window
            let rms = (window.iter().map(|s| s * s).sum::<f64>() / window.len() as f64).sqrt();
            let velocity = (rms * 5.0).min(1.0).max(0.1);

            let note_duration = (end_sample - start_sample) as f64 / sr;

            notes.push(TranscribedNote {
                time: onset_time,
                frequency: freq,
                midi_note: midi,
                note_name,
                velocity,
                duration: note_duration,
            });
        }
    }

    // Step 5: BPM detection from onset intervals
    let bpm = detect_bpm(&onsets);

    // Step 6: Generate Sonic Pi code
    let sonic_code = generate_sonic_pi(&notes, bpm);

    TranscribeResponse {
        sonic_pi_code: sonic_code,
        analysis: AudioAnalysis {
            duration_seconds: duration,
            detected_bpm: bpm,
            total_onsets: onsets.len(),
            peak_frequency: peak_freq,
            average_energy: avg_energy,
        },
        transcription_notes: notes,
    }
}

// ─── FFT ─────────────────────────────────────────────────────────────

fn compute_fft(samples: &[f64], window_size: usize) -> Vec<f64> {
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(window_size);

    let mut buffer: Vec<Complex<f64>> = samples.iter().take(window_size).map(|&s| {
        Complex::new(s, 0.0)
    }).collect();

    // Zero-pad if needed
    while buffer.len() < window_size {
        buffer.push(Complex::new(0.0, 0.0));
    }

    // Apply Hann window
    for (i, sample) in buffer.iter_mut().enumerate() {
        let hann = 0.5 * (1.0 - (2.0 * std::f64::consts::PI * i as f64 / window_size as f64).cos());
        sample.re *= hann;
    }

    fft.process(&mut buffer);

    buffer.iter().take(window_size / 2).map(|c| c.norm()).collect()
}

fn find_peak_frequency(spectrum: &[f64], sample_rate: f64, window_size: usize) -> f64 {
    let mut max_idx = 0;
    let mut max_val = 0.0;

    for (i, &val) in spectrum.iter().enumerate().skip(2) {
        if val > max_val {
            max_val = val;
            max_idx = i;
        }
    }

    max_idx as f64 * sample_rate / window_size as f64
}

// ─── Onset Detection (Spectral Flux) ────────────────────────────────

fn detect_onsets(samples: &[f64], sample_rate: u32) -> Vec<f64> {
    let sr = sample_rate as f64;
    let hop_size = 512usize;
    let window_size = 1024usize;
    let num_frames = (samples.len().saturating_sub(window_size)) / hop_size;

    if num_frames < 2 {
        return vec![];
    }

    // Compute spectral flux
    let mut prev_spectrum = vec![0.0f64; window_size / 2];
    let mut flux: Vec<(usize, f64)> = Vec::new();

    for frame in 0..num_frames {
        let start = frame * hop_size;
        let end = start + window_size;
        if end > samples.len() { break; }

        let window = &samples[start..end];
        let spectrum = compute_fft(window, window_size);

        // Spectral flux (positive differences only)
        let mut frame_flux = 0.0;
        for (i, &val) in spectrum.iter().enumerate() {
            let diff = val - prev_spectrum[i];
            if diff > 0.0 {
                frame_flux += diff;
            }
        }
        flux.push((start, frame_flux));
        prev_spectrum = spectrum;
    }

    // Find peaks in flux (onsets)
    let threshold = average(&flux.iter().map(|(_, f)| *f).collect::<Vec<_>>()) * 1.5;
    let min_gap = (sr * 0.05) as usize; // 50ms minimum gap

    let mut onsets: Vec<f64> = Vec::new();
    let mut last_onset = 0usize;

    for (sample_idx, flux_val) in &flux {
        if *flux_val > threshold && *sample_idx - last_onset > min_gap {
            onsets.push(*sample_idx as f64 / sr);
            last_onset = *sample_idx;
        }
    }

    onsets
}

// ─── Pitch Detection (Autocorrelation) ──────────────────────────────

fn detect_pitch_autocorrelation(samples: &[f64], sample_rate: u32) -> f64 {
    let sr = sample_rate as f64;
    let len = samples.len().min(4096);

    if len < 2 {
        return 0.0;
    }

    // Frequency range: 50Hz - 2000Hz
    let min_lag = (sr / 2000.0) as usize;
    let max_lag = ((sr / 50.0) as usize).min(len / 2);

    if min_lag >= max_lag {
        return 0.0;
    }

    // Normalized autocorrelation
    let mut best_lag = min_lag;
    let mut best_corr = -1.0f64;

    for lag in min_lag..max_lag {
        let mut corr = 0.0;
        let mut norm = 0.0;

        for i in 0..(len - lag) {
            corr += samples[i] * samples[i + lag];
            norm += samples[i] * samples[i];
        }

        if norm > 0.0 {
            let normalized = corr / norm;
            if normalized > best_corr {
                best_corr = normalized;
                best_lag = lag;
            }
        }
    }

    // Only return pitch if correlation is strong enough (voiced)
    if best_corr > 0.3 {
        sr / best_lag as f64
    } else {
        0.0
    }
}

// ─── BPM Detection ──────────────────────────────────────────────────

fn detect_bpm(onsets: &[f64]) -> f64 {
    if onsets.len() < 2 {
        return 120.0;
    }

    // Compute inter-onset intervals
    let intervals: Vec<f64> = onsets.windows(2)
        .map(|w| w[1] - w[0])
        .filter(|&i| i > 0.1 && i < 2.0)
        .collect();

    if intervals.is_empty() {
        return 120.0;
    }

    // Histogram of intervals to find most common
    let mut interval_counts: std::collections::HashMap<u64, usize> = std::collections::HashMap::new();
    for &interval in &intervals {
        let key = (interval * 1000.0).round() as u64; // ms precision
        *interval_counts.entry(key).or_insert(0) += 1;
    }

    // Find most common interval
    let mut most_common = 500u64; // default 500ms = 120bpm
    let mut max_count = 0;
    for (&interval, &count) in &interval_counts {
        if count > max_count {
            max_count = count;
            most_common = interval;
        }
    }

    let bpm = 60000.0 / most_common as f64;
    // Clamp to reasonable range
    if bpm < 60.0 { bpm * 2.0 }
    else if bpm > 200.0 { bpm / 2.0 }
    else { bpm }
}

// ─── Sonic Pi Code Generation ───────────────────────────────────────

fn generate_sonic_pi(notes: &[TranscribedNote], bpm: f64) -> String {
    let mut code = String::new();

    code.push_str(&format!("# Transcribed by Atelier Engine\n"));
    code.push_str(&format!("# Detected BPM: {:.0}\n", bpm));
    code.push_str(&format!("# Notes: {}\n\n", notes.len()));
    code.push_str(&format!("use_bpm {:.0}\n\n", bpm));

    // Group notes by approximate pitch range for synth assignment
    let bass_notes: Vec<&TranscribedNote> = notes.iter().filter(|n| n.midi_note < 48).collect();
    let mid_notes: Vec<&TranscribedNote> = notes.iter().filter(|n| n.midi_note >= 48 && n.midi_note < 72).collect();
    let high_notes: Vec<&TranscribedNote> = notes.iter().filter(|n| n.midi_note >= 72).collect();

    // Generate live loops for each range
    if !bass_notes.is_empty() {
        code.push_str("live_loop :bass do\n");
        code.push_str("  use_synth :subbass\n");
        for note in &bass_notes {
            code.push_str(&format!("  play {}, release: {:.2}, amp: {:.1}\n",
                note.midi_note, note.duration * 0.8, note.velocity));
            code.push_str(&format!("  sleep {:.2}\n", note.duration));
        }
        code.push_str("end\n\n");
    }

    if !mid_notes.is_empty() {
        code.push_str("live_loop :mid do\n");
        code.push_str("  use_synth :prophet\n");
        for note in &mid_notes {
            code.push_str(&format!("  play {}, release: {:.2}, amp: {:.1}\n",
                note.midi_note, note.duration * 0.8, note.velocity));
            code.push_str(&format!("  sleep {:.2}\n", note.duration));
        }
        code.push_str("end\n\n");
    }

    if !high_notes.is_empty() {
        code.push_str("live_loop :high do\n");
        code.push_str("  use_synth :blade\n");
        for note in &high_notes {
            code.push_str(&format!("  play {}, release: {:.2}, amp: {:.1}\n",
                note.midi_note, note.duration * 0.8, note.velocity));
            code.push_str(&format!("  sleep {:.2}\n", note.duration));
        }
        code.push_str("end\n\n");
    }

    // If no grouping worked, just output all notes sequentially
    if notes.is_empty() {
        code.push_str("# No notes detected\n");
        code.push_str("live_loop :detected do\n");
        code.push_str("  use_synth :beep\n");
        code.push_str("  play :c4, release: 0.3\n");
        code.push_str("  sleep 0.5\n");
        code.push_str("end\n");
    }

    code
}

// ─── Utility Functions ──────────────────────────────────────────────

fn freq_to_midi(freq: f64) -> u8 {
    if freq <= 0.0 { return 0; }
    let midi = 69.0 + 12.0 * (freq / 440.0).log2();
    midi.round().clamp(0.0, 127.0) as u8
}

fn midi_to_name(midi: u8) -> String {
    let names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"];
    let octave = (midi / 12) as i32 - 1;
    let note = names[(midi % 12) as usize];
    format!("{}{}", note, octave)
}

fn average(values: &[f64]) -> f64 {
    if values.is_empty() { return 0.0; }
    values.iter().sum::<f64>() / values.len() as f64
}
