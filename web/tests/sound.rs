use stirling_samurai::synth::*;

fn samples(wav: &[u8]) -> Vec<f32> {
    wav[44..].chunks(4).map(|s| i16::from_le_bytes([s[0], s[1]]) as f32 / 32768.0).collect()
}

fn loudness(s: &[f32]) -> f32 {
    (s.iter().map(|v| v * v).sum::<f32>() / s.len() as f32).sqrt()
}

#[test]
fn tunes_are_audible_throughout_and_loop_without_a_click() {
    for track in Track::ALL {
        let mut composer = Composer::new(track);
        let mut longest = std::time::Duration::ZERO;
        let wav = loop {
            let start = std::time::Instant::now();
            let done = composer.work();
            longest = longest.max(start.elapsed());
            if let Some(wav) = done {
                break wav;
            }
        };
        // Generous, for slow test machines: a step should take a few milliseconds.
        assert!(longest.as_millis() < 60, "{track:?} stops the picture for {longest:?}");
        if let Ok(dir) = std::env::var("SAVE_SOUNDS") {
            std::fs::write(format!("{dir}/{track:?}.wav"), &wav).expect("save");
        }
        let s = samples(&wav);
        let seconds = s.len() / RATE;
        assert!((25..100).contains(&seconds), "{track:?} lasts {seconds}s");
        for (i, part) in s.chunks(RATE * 2).enumerate() {
            assert!(loudness(part) > 0.015, "{track:?} fades out at {}s", i * 2);
        }
        let usual = s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        let seam = (s[0] - s[s.len() - 1]).abs();
        assert!(seam <= usual, "{track:?} clicks: {seam} against {usual}");
        assert!(s.iter().filter(|v| v.abs() > 0.97).count() < s.len() / 1000, "{track:?} clips");
    }
}

#[test]
fn effects_start_at_once_and_end_quietly() {
    for (i, cue) in Cue::ALL.into_iter().enumerate() {
        assert_eq!(cue as usize, i);
        for version in 0..cue.versions() {
            let wav = effect(cue, version);
            if let Ok(dir) = std::env::var("SAVE_SOUNDS") {
                std::fs::write(format!("{dir}/{cue:?}{version}.wav"), &wav).expect("save");
            }
            let s = samples(&wav);
            let peak = s.iter().fold(0.0f32, |m, v| m.max(v.abs()));
            let first = s.iter().position(|v| v.abs() > peak * 0.1).expect("sound") as f32 / RATE as f32;
            assert!(peak > 0.5 && first < 0.09, "{cue:?} peak {peak}, starts at {first}s");
            assert!(loudness(&s[s.len() - 200..]) < 0.06, "{cue:?} is cut off");
        }
    }
}
