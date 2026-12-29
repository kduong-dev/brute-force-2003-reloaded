//! Atlas and Phoenix recording mix from #983, sound/scripts/fly3.py. Only the player's banks supply PCM.
//! The worker builds the layers once. No FFT or file access on the audio or render thread.
use super::super::data_dir;
use bf_viewer::bf::{archive::Archive, audio};
use rustfft::{num_complex::Complex32 as C, FftPlanner};
use std::f32::consts::{FRAC_PI_2, TAU};

/// The three m09_c engine recordings are mono at 44.1 kHz.
const RATE: usize = 44100;
/// A 0.37 s Hann window and eight overlapping frames as in the reference.
const N: usize = 16384;
/// The reference synthesis hop in samples.
const H: usize = N / 8;

/// Unpack the mono PCM produced by audio::xwb_wav. Reject unexpected formats before cutting by time.
fn mono(w: &[u8]) -> Option<Vec<f32>> {
    if w.get(22..24)? != 1u16.to_le_bytes() || w.get(24..28)? != (RATE as u32).to_le_bytes() {
        return None;
    }
    Some(
        w.get(44..)?
            .chunks_exact(2)
            .map(|x| i16::from_le_bytes([x[0], x[1]]) as f32 / 32768.)
            .collect(),
    )
}

/// Decode just the named effects from m09_c's English language bank.
fn recordings() -> Option<[Vec<f32>; 3]> {
    let dir = data_dir();
    let names = ["dropship_takeoff_1", "dropship_land_1", "ship_ambience_rumble-01"];
    let mut waves = [None, None, None];
    let mut take = |bytes: &[u8]| {
        for (name, fmt, range) in audio::xwb_entries(bytes) {
            let Some(i) = names.iter().position(|n| name.eq_ignore_ascii_case(n)) else {
                continue;
            };
            let Some(w) = audio::xwb_wav(bytes, fmt, range) else { continue };
            waves[i] = mono(&w);
        }
        waves.iter().all(Option::is_some)
    };
    if let Ok(ar) = Archive::open(&dir.join("ml-sounds/en/m09_c-en.tgz"), |n| n.ends_with(".xwb")) {
        for n in ar.find("", ".xwb") {
            if ar.get(&n).is_some_and(&mut take) {
                break;
            }
        }
    }
    if std::env::var_os("BF_SOUND_LOG").is_some() {
        println!("ship sound: m09_c sample counts {:?}", waves.each_ref().map(|v| v.as_ref().map(Vec::len)))
    }
    let [a, b, c] = waves;
    Some([a?, b?, c?])
}

/// Analysis and resynthesis share the Hann window and the FFT plans.
struct Spectrum {
    window: Vec<f32>,
    fft: std::sync::Arc<dyn rustfft::Fft<f32>>,
    inverse: std::sync::Arc<dyn rustfft::Fft<f32>>,
}

impl Spectrum {
    /// Plan both transforms on the loading worker.
    fn new() -> Self {
        let mut p = FftPlanner::new();
        Self {
            window: (0..N).map(|i| 0.5 - 0.5 * (TAU * i as f32 / N as f32).cos()).collect(),
            fft: p.plan_fft_forward(N),
            inverse: p.plan_fft_inverse(N),
        }
    }

    /// Window one frame and transform to frequency bins.
    fn bins(&self, x: &[f32]) -> Vec<C> {
        let mut y: Vec<_> = self.window.iter().zip(x).map(|(w, a)| C::new(w * a, 0.)).collect();
        self.fft.process(&mut y);
        y
    }

    /// Mirror the positive frequencies and overlap-add. Eight Hann windows squared sum to three.
    fn mix(&self, bins: &mut [C], out: &mut [f32]) {
        for i in 1..N / 2 {
            bins[N - i] = bins[i].conj()
        }
        self.inverse.process(bins);
        for ((y, b), w) in out.iter_mut().zip(bins).zip(&self.window) {
            *y += b.re * w / (3. * N as f32)
        }
    }

    /// Keep peaks 1.8 to 3.2 times above their 61-bin neighbourhood median. The remainder is jet noise.
    fn split(&self, x: &[f32]) -> (Vec<f32>, Vec<f32>) {
        let mut tones = vec![0.; x.len()];
        for start in (0..=x.len() - N).step_by(H) {
            let mut b = self.bins(&x[start..]);
            let mag: Vec<_> = b[..=N / 2].iter().map(|c| c.norm()).collect();
            for i in 0..=N / 2 {
                let mut local: [f32; 61] = std::array::from_fn(|j| mag[(i + j).saturating_sub(30).min(N / 2)]);
                let median = *local.select_nth_unstable_by(30, f32::total_cmp).1;
                b[i] *= ((mag[i] / median.max(1e-9) - 1.8) / 1.4).clamp(0., 1.);
            }
            self.mix(&mut b, &mut tones[start..]);
        }
        let noise = x.iter().zip(&tones).map(|(x, t)| x - t).collect();
        (tones, noise)
    }

    /// Advance by one eighth hop through the recording, but a whole hop in phase. Reverse the scan
    /// for the return leg, keeping the phases advancing. Crossfade the wrap over two seconds.
    fn stretch(&self, x: &[f32]) -> Vec<f32> {
        let steps = (x.len() - N - H) / (H / 8);
        let mut y = vec![0.; (2 * steps - 2) * H + N];
        let mut phase = vec![C::new(1., 0.); N / 2 + 1];
        for (j, p) in (0..steps).chain((1..steps - 1).rev()).enumerate() {
            let mut a = self.bins(&x[p * H / 8..]);
            let b = self.bins(&x[p * H / 8 + H..]);
            for i in 0..=N / 2 {
                // Rotate a unit phasor by the measured change. Normalising each step avoids
                // both accumulated gain drift and three trigonometric calls per bin.
                let next = if j == 0 { a[i] } else { phase[i] * (b[i] * a[i].conj()) };
                let length = next.norm();
                if length > 1e-20 {
                    phase[i] = next / length;
                }
                a[i] = phase[i] * ((a[i].norm() + b[i].norm()) * 0.5);
            }
            self.mix(&mut a, &mut y[j * H..]);
        }
        let mut y = y[N..y.len() - N].to_vec();
        let end = y.len() - 2 * RATE;
        for i in 0..2 * RATE {
            let k = i as f32 / (2 * RATE - 1) as f32;
            y[i] = y[i] * k.sqrt() + y[end + i] * (1. - k).sqrt();
        }
        y.truncate(end);
        y
    }
}

/// Remove slow level changes with a centred RMS envelope, preserving the beating within each window.
fn level(mut x: Vec<f32>, seconds: f32) -> Vec<f32> {
    let half = (seconds * RATE as f32 / 2.) as usize;
    let mut sum = vec![0f64];
    for a in &x {
        sum.push(sum.last().unwrap() + (*a as f64).powi(2))
    }
    for (i, a) in x.iter_mut().enumerate() {
        let (lo, hi) = (i.saturating_sub(half), (i + half).min(sum.len() - 1));
        *a /= (((sum[hi] - sum[lo]) / (hi - lo) as f64).sqrt() as f32).max(1e-6);
    }
    x
}

/// A repeatable 64 s bed of 1.2–2.6 s excerpts with 450 ms equal-power joins, including the wrap.
fn pieces(sources: &[Vec<f32>]) -> Vec<f32> {
    let mut seed = 11u32;
    let mut pick = |n: usize| {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed as u64 * n as u64 >> 32) as usize
    };
    let mut y = vec![0.; 64 * RATE];
    let mut power = vec![0.; y.len()];
    let fade = RATE * 45 / 100;
    let mut at = 0;
    let mut recent = std::collections::VecDeque::new();
    while at < y.len() {
        let s = pick(sources.len());
        let n = RATE * 12 / 10 + pick(RATE * 14 / 10);
        let start = pick(sources[s].len() - n);
        if recent.iter().any(|&(k, a)| k == s && start.abs_diff(a) < RATE * 6 / 10) {
            continue;
        }
        recent.push_back((s, start));
        if recent.len() > 2 {
            recent.pop_front();
        }
        for i in 0..n {
            let w = (FRAC_PI_2 * i.min(n - 1 - i).min(fade) as f32 / fade as f32).sin();
            let k = (at + i) % y.len();
            y[k] += w * sources[s][start + i];
            power[k] += w * w;
        }
        at += n - fade;
    }
    for (a, p) in y.iter_mut().zip(power) {
        *a /= p.max(0.3).sqrt()
    }
    y
}

/// Three low-pass stages for cabin damping and for isolating the upper engine whine.
fn low(x: &[f32], hz: f32) -> Vec<f32> {
    let k = 1. - (-TAU * hz / RATE as f32).exp();
    let mut y = x.to_vec();
    for _ in 0..3 {
        let mut state = 0.;
        for a in x.iter().rev().take(1024).rev() {
            state += k * (a - state)
        }
        for v in &mut y {
            state += k * (*v - state);
            *v = state
        }
    }
    y
}

/// Pack one mono layer as a Bevy source. Loops use half rate to limit retained PCM.
fn wave(x: &[f32], gain: f32, half: bool) -> Vec<u8> {
    let step = if half { 2 } else { 1 };
    let pcm: Vec<_> = x
        .chunks_exact(step)
        .map(|a| (a.iter().sum::<f32>() * gain * 32767. / step as f32) as i16)
        .collect();
    audio::wav_bytes((RATE / step) as u32, &pcm)
}

/// Normalise each layer to the reference RMS before runtime gain and distance.
fn normalise(x: &mut [f32], target: f32) {
    let rms = (x.iter().map(|a| a * a).sum::<f32>() / x.len() as f32).sqrt();
    for a in x {
        *a *= target / rms.max(1e-6)
    }
}

/// The two original transitions, four pitched layers, air, muffled hover and cabin rumble.
/// A player on the cabin deck can only be in a stationary hover in the current single-pilot mode.
pub(super) fn build(send: impl Fn(Vec<Vec<u8>>)) -> Option<()> {
    let [off, land, rum] = recordings()?;
    if off.len() < 8 * RATE || land.len() < 10 * RATE || rum.len() < 17 * RATE {
        return None;
    }
    // An immediate lift-off can play while the much longer steady loops are still being made.
    send(vec![wave(&off, 1., false), wave(&land, 1., false)]);
    let spec = Spectrum::new();
    let (lh, ln) = spec.split(&land[..10 * RATE]);
    let (oh, on) = spec.split(&off[..8 * RATE]);
    let mut out = Vec::with_capacity(7);
    let cut = |x: &[f32], a: f32, b: f32| x[(a * RATE as f32) as usize..(b * RATE as f32) as usize].to_vec();
    let mut high = cut(&oh, 5.9, 8.);
    for (a, b) in high.iter_mut().zip(low(&oh[(5.9 * RATE as f32) as usize..], 1700.)) {
        *a -= b
    }
    let mut cabin = Vec::new();
    for (i, x) in [cut(&lh, 1.9, 4.7), cut(&oh, 0.2, 4.9), cut(&oh, 4.3, 7.), low(&high, 9000.)]
        .into_iter()
        .enumerate()
    {
        let mut y = spec.stretch(&level(x, if i < 2 { 1.2 } else { 0.8 }));
        normalise(&mut y, if i == 3 { 0.017 } else { 0.15 });
        if i == 0 {
            cabin = wave(&low(&y, 300.), 0.75, true)
        }
        out.push(wave(&y, 1., true));
    }
    let mut noise = pieces(&[level(cut(&ln, 0.4, 9.6), 1.2), level(cut(&on, 0.3, 4.9), 1.2)]);
    normalise(&mut noise, 0.066);
    out.push(wave(&noise, 1., true));
    out.push(cabin);
    let mut rumble = pieces(&[level(cut(&rum, 1.5, 17.), 3.)]);
    normalise(&mut rumble, 0.11);
    out.push(wave(&rumble, 0.8, true));
    send(out);
    Some(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Stretching a sine must preserve the engine frequency across the loop join.
    #[test]
    fn pitch_survives_stretch() {
        let x: Vec<_> = (0..RATE).map(|i| (TAU * 300. * i as f32 / RATE as f32).sin()).collect();
        let y = Spectrum::new().stretch(&x);
        let count = y.windows(2).filter(|w| w[0] < 0. && w[1] >= 0.).count();
        assert!((count as f32 * RATE as f32 / y.len() as f32 - 300.).abs() < 1.);
        assert!((y[0] - y[y.len() - 1]).abs() < 0.1);
    }
}
