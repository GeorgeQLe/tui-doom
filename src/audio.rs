#[cfg(feature = "audio")]
use std::f64::consts::TAU;

#[cfg(feature = "audio")]
use std::collections::HashMap;

#[cfg(feature = "audio")]
use rodio::Source;

// ---------------------------------------------------------------------------
// SoundId
// ---------------------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub enum SoundId {
    PistolFire,
    ShotgunFire,
    ChainsawBuzz,
    RocketFire,
    PlasmaFire,
    BFGFire,
    EnemyAlert,
    EnemyPain,
    EnemyDeath,
    ImpFireball,
    DoorOpen,
    Explosion,
    ItemPickup,
    KeyPickup,
    PlayerDamage,
    PlayerDeath,
    SwitchActivate,
}

#[cfg(feature = "audio")]
impl SoundId {
    fn all() -> &'static [SoundId] {
        &[
            SoundId::PistolFire,
            SoundId::ShotgunFire,
            SoundId::ChainsawBuzz,
            SoundId::RocketFire,
            SoundId::PlasmaFire,
            SoundId::BFGFire,
            SoundId::EnemyAlert,
            SoundId::EnemyPain,
            SoundId::EnemyDeath,
            SoundId::ImpFireball,
            SoundId::DoorOpen,
            SoundId::Explosion,
            SoundId::ItemPickup,
            SoundId::KeyPickup,
            SoundId::PlayerDamage,
            SoundId::PlayerDeath,
            SoundId::SwitchActivate,
        ]
    }
}

// ---------------------------------------------------------------------------
// Public API
// ---------------------------------------------------------------------------

pub struct Audio {
    #[cfg(feature = "audio")]
    engine: Option<AudioEngine>,
}

impl Audio {
    pub fn new() -> Self {
        #[cfg(feature = "audio")]
        {
            let engine = AudioEngine::new().ok();
            Audio { engine }
        }

        #[cfg(not(feature = "audio"))]
        {
            Audio {}
        }
    }

    pub fn play(&self, sound: SoundId) {
        #[cfg(feature = "audio")]
        {
            if let Some(ref engine) = self.engine {
                engine.play(sound);
            }
        }

        #[cfg(not(feature = "audio"))]
        {
            let _ = sound;
        }
    }
}

// ---------------------------------------------------------------------------
// AudioEngine (feature-gated)
// ---------------------------------------------------------------------------

#[cfg(feature = "audio")]
struct AudioEngine {
    _stream: rodio::OutputStream,
    stream_handle: rodio::OutputStreamHandle,
    sounds: HashMap<SoundId, SoundData>,
}

#[cfg(feature = "audio")]
struct SoundData {
    samples: Vec<f32>,
    sample_rate: u32,
}

#[cfg(feature = "audio")]
impl AudioEngine {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let (stream, stream_handle) = rodio::OutputStream::try_default()?;

        let mut sounds = HashMap::new();
        for &id in SoundId::all() {
            let samples = generate_sound(id);
            sounds.insert(
                id,
                SoundData {
                    samples,
                    sample_rate: SAMPLE_RATE,
                },
            );
        }

        Ok(AudioEngine {
            _stream: stream,
            stream_handle,
            sounds,
        })
    }

    fn play(&self, sound: SoundId) {
        if let Some(data) = self.sounds.get(&sound) {
            let source =
                rodio::buffer::SamplesBuffer::new(1, data.sample_rate, data.samples.clone());
            self.stream_handle
                .play_raw(source.convert_samples())
                .ok();
        }
    }
}

// ---------------------------------------------------------------------------
// Procedural sound generation (feature-gated)
// ---------------------------------------------------------------------------

#[cfg(feature = "audio")]
const SAMPLE_RATE: u32 = 22050;

#[cfg(feature = "audio")]
const MASTER_VOLUME: f64 = 0.3;

// Simple LCG-based PRNG -- no external rand crate needed.
#[cfg(feature = "audio")]
struct Prng {
    state: u64,
}

#[cfg(feature = "audio")]
impl Prng {
    fn new(seed: u64) -> Self {
        Prng {
            state: seed.wrapping_add(1),
        }
    }

    /// Returns a pseudo-random f64 in -1.0..1.0
    fn next_f64(&mut self) -> f64 {
        // LCG constants from Numerical Recipes
        self.state = self
            .state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        // Take upper bits, map to -1..1
        let bits = (self.state >> 33) as i32;
        bits as f64 / (i32::MAX as f64)
    }
}

/// Generate a buffer of mono f32 samples.
/// The closure `f` receives `(time_in_seconds, &mut Prng)` and returns a
/// sample in -1.0..1.0 (before master volume scaling).
#[cfg(feature = "audio")]
fn generate_samples(
    duration: f64,
    sample_rate: u32,
    seed: u64,
    f: impl Fn(f64, &mut Prng) -> f64,
) -> Vec<f32> {
    let num_samples = (duration * sample_rate as f64) as usize;
    let mut rng = Prng::new(seed);
    let mut out = Vec::with_capacity(num_samples);
    for i in 0..num_samples {
        let t = i as f64 / sample_rate as f64;
        let sample = f(t, &mut rng) * MASTER_VOLUME;
        out.push(sample.clamp(-1.0, 1.0) as f32);
    }
    out
}

// ---- waveform helpers ----

#[cfg(feature = "audio")]
#[inline]
fn sine(t: f64, freq: f64) -> f64 {
    (t * freq * TAU).sin()
}

#[cfg(feature = "audio")]
#[inline]
fn square(t: f64, freq: f64) -> f64 {
    if (t * freq * TAU).sin() > 0.0 {
        1.0
    } else {
        -1.0
    }
}

#[cfg(feature = "audio")]
#[inline]
fn saw(t: f64, freq: f64) -> f64 {
    (t * freq % 1.0) * 2.0 - 1.0
}

#[cfg(feature = "audio")]
#[inline]
fn exp_decay(t: f64, rate: f64) -> f64 {
    (-t * rate).exp()
}

#[cfg(feature = "audio")]
#[inline]
fn lerp(a: f64, b: f64, frac: f64) -> f64 {
    a + (b - a) * frac
}

// ---------------------------------------------------------------------------
// Sound recipes
// ---------------------------------------------------------------------------

#[cfg(feature = "audio")]
fn generate_sound(id: SoundId) -> Vec<f32> {
    match id {
        SoundId::PistolFire => gen_pistol_fire(),
        SoundId::ShotgunFire => gen_shotgun_fire(),
        SoundId::ChainsawBuzz => gen_chainsaw_buzz(),
        SoundId::RocketFire => gen_rocket_fire(),
        SoundId::PlasmaFire => gen_plasma_fire(),
        SoundId::BFGFire => gen_bfg_fire(),
        SoundId::EnemyAlert => gen_enemy_alert(),
        SoundId::EnemyPain => gen_enemy_pain(),
        SoundId::EnemyDeath => gen_enemy_death(),
        SoundId::ImpFireball => gen_imp_fireball(),
        SoundId::DoorOpen => gen_door_open(),
        SoundId::Explosion => gen_explosion(),
        SoundId::ItemPickup => gen_item_pickup(),
        SoundId::KeyPickup => gen_key_pickup(),
        SoundId::PlayerDamage => gen_player_damage(),
        SoundId::PlayerDeath => gen_player_death(),
        SoundId::SwitchActivate => gen_switch_activate(),
    }
}

// -- Weapons --

#[cfg(feature = "audio")]
fn gen_pistol_fire() -> Vec<f32> {
    generate_samples(0.15, SAMPLE_RATE, 100, |t, rng| {
        let noise = rng.next_f64();
        let sq = square(t, 120.0);
        let mix = noise * 0.7 + sq * 0.3;
        mix * exp_decay(t, 20.0)
    })
}

#[cfg(feature = "audio")]
fn gen_shotgun_fire() -> Vec<f32> {
    generate_samples(0.3, SAMPLE_RATE, 200, |t, rng| {
        let noise = rng.next_f64();
        let sw = saw(t, 80.0);
        // Click burst around 0.0..0.02s
        let click = if t < 0.02 { 1.0 } else { 0.0 };
        // Second burst at 0.15s (the pump "chunk")
        let click2 = if (0.15..0.17).contains(&t) {
            rng.next_f64() * 0.5
        } else {
            0.0
        };
        let mix = noise * 0.5 + sw * 0.3 + click * 0.2 + click2;
        mix * exp_decay(t, 10.0) * 1.2
    })
}

#[cfg(feature = "audio")]
fn gen_chainsaw_buzz() -> Vec<f32> {
    generate_samples(0.2, SAMPLE_RATE, 300, |t, rng| {
        let sw = saw(t, 60.0);
        let noise = rng.next_f64() * 0.3;
        (sw * 0.7 + noise) * 0.8
    })
}

#[cfg(feature = "audio")]
fn gen_rocket_fire() -> Vec<f32> {
    generate_samples(0.4, SAMPLE_RATE, 400, |t, rng| {
        let dur = 0.4;
        let frac = t / dur;
        let freq = lerp(200.0, 60.0, frac);
        let sweep = sine(t, freq);
        let noise = rng.next_f64() * 0.4;
        (sweep * 0.6 + noise) * exp_decay(t, 5.0)
    })
}

#[cfg(feature = "audio")]
fn gen_plasma_fire() -> Vec<f32> {
    generate_samples(0.12, SAMPLE_RATE, 500, |t, rng| {
        let dur = 0.12;
        let frac = t / dur;
        let freq = lerp(800.0, 2800.0, frac);
        let s = sine(t, freq);
        let noise = rng.next_f64() * 0.1;
        (s * 0.8 + noise) * exp_decay(t, 12.0)
    })
}

#[cfg(feature = "audio")]
fn gen_bfg_fire() -> Vec<f32> {
    generate_samples(0.5, SAMPLE_RATE, 600, |t, _rng| {
        let dur = 0.5;
        let frac = t / dur;
        let bass_freq = lerp(100.0, 40.0, frac);
        let high_freq = lerp(400.0, 1200.0, frac);
        let bass = sine(t, bass_freq);
        let high = sine(t, high_freq) * 0.4;
        (bass * 0.6 + high) * exp_decay(t, 3.0)
    })
}

// -- Enemy --

#[cfg(feature = "audio")]
fn gen_enemy_alert() -> Vec<f32> {
    generate_samples(0.3, SAMPLE_RATE, 700, |t, rng| {
        let noise = rng.next_f64();
        // Amplitude modulation at 15 Hz
        let am = (sine(t, 15.0) * 0.5 + 0.5).max(0.0);
        noise * am * exp_decay(t, 5.0)
    })
}

#[cfg(feature = "audio")]
fn gen_enemy_pain() -> Vec<f32> {
    generate_samples(0.2, SAMPLE_RATE, 800, |t, _rng| {
        let dur = 0.2;
        let frac = t / dur;
        let freq = lerp(400.0, 200.0, frac);
        sine(t, freq) * exp_decay(t, 10.0)
    })
}

#[cfg(feature = "audio")]
fn gen_enemy_death() -> Vec<f32> {
    generate_samples(0.4, SAMPLE_RATE, 900, |t, rng| {
        let dur = 0.4;
        let frac = t / dur;
        let freq = lerp(300.0, 80.0, frac);
        let tone = sine(t, freq);
        // Trailing noise fades in as tone fades
        let noise = rng.next_f64() * frac * 0.5;
        (tone * 0.6 + noise) * exp_decay(t, 4.0)
    })
}

#[cfg(feature = "audio")]
fn gen_imp_fireball() -> Vec<f32> {
    generate_samples(0.25, SAMPLE_RATE, 950, |t, rng| {
        let dur = 0.25;
        let frac = t / dur;
        // Ascending then descending whoosh
        let freq = if frac < 0.5 {
            lerp(200.0, 600.0, frac * 2.0)
        } else {
            lerp(600.0, 300.0, (frac - 0.5) * 2.0)
        };
        let tone = sine(t, freq);
        let noise = rng.next_f64() * 0.2;
        (tone * 0.6 + noise) * exp_decay(t, 6.0)
    })
}

// -- Environment --

#[cfg(feature = "audio")]
fn gen_door_open() -> Vec<f32> {
    generate_samples(0.5, SAMPLE_RATE, 1000, |t, rng| {
        let dur = 0.5;
        let frac = t / dur;
        // Amplitude ramp: up then down (triangle envelope)
        let env = if frac < 0.4 {
            frac / 0.4
        } else {
            1.0 - (frac - 0.4) / 0.6
        };
        let noise = rng.next_f64();
        // Low-pass approximation: mix noise with a low rumble
        let rumble = sine(t, 80.0) * 0.3;
        (noise * 0.5 + rumble) * env
    })
}

#[cfg(feature = "audio")]
fn gen_explosion() -> Vec<f32> {
    generate_samples(0.6, SAMPLE_RATE, 1100, |t, rng| {
        let noise = rng.next_f64();
        let rumble = sine(t, 40.0);
        // Fast attack (first 0.02s), slow decay
        let env = if t < 0.02 {
            t / 0.02
        } else {
            exp_decay(t - 0.02, 4.0)
        };
        (noise * 0.6 + rumble * 0.5) * env * 1.3
    })
}

#[cfg(feature = "audio")]
fn gen_switch_activate() -> Vec<f32> {
    generate_samples(0.15, SAMPLE_RATE, 1200, |t, _rng| {
        if t < 0.02 {
            // Sharp click at 2000 Hz
            sine(t, 2000.0) * 0.9
        } else if t < 0.12 {
            // 500 Hz tone
            sine(t, 500.0) * 0.6 * exp_decay(t - 0.02, 15.0)
        } else {
            // Tail off
            sine(t, 500.0) * 0.2 * exp_decay(t - 0.02, 15.0)
        }
    })
}

// -- Pickups --

#[cfg(feature = "audio")]
fn gen_item_pickup() -> Vec<f32> {
    generate_samples(0.2, SAMPLE_RATE, 1300, |t, _rng| {
        let freq = if t < 0.1 { 440.0 } else { 660.0 };
        // Small fade at note transitions
        let note_t = if t < 0.1 { t } else { t - 0.1 };
        let env = if note_t < 0.005 {
            note_t / 0.005
        } else {
            exp_decay(note_t - 0.005, 8.0)
        };
        sine(t, freq) * env * 0.8
    })
}

#[cfg(feature = "audio")]
fn gen_key_pickup() -> Vec<f32> {
    generate_samples(0.3, SAMPLE_RATE, 1400, |t, _rng| {
        let note_dur = 0.1;
        let (freq, note_t) = if t < note_dur {
            (330.0, t)
        } else if t < note_dur * 2.0 {
            (440.0, t - note_dur)
        } else {
            (550.0, t - note_dur * 2.0)
        };
        // Slight fade per note
        let env = if note_t < 0.005 {
            note_t / 0.005
        } else {
            exp_decay(note_t - 0.005, 6.0)
        };
        square(t, freq) * env * 0.5
    })
}

// -- Player --

#[cfg(feature = "audio")]
fn gen_player_damage() -> Vec<f32> {
    generate_samples(0.15, SAMPLE_RATE, 1500, |t, rng| {
        let noise = rng.next_f64();
        // 100 Hz amplitude modulation
        let am = (sine(t, 100.0) * 0.5 + 0.5).max(0.0);
        noise * am * exp_decay(t, 15.0)
    })
}

#[cfg(feature = "audio")]
fn gen_player_death() -> Vec<f32> {
    generate_samples(0.5, SAMPLE_RATE, 1600, |t, rng| {
        let dur = 0.5;
        let frac = t / dur;
        let freq = lerp(400.0, 60.0, frac);
        let tone = sine(t, freq);
        let noise = rng.next_f64() * 0.3;
        (tone * 0.6 + noise) * exp_decay(t, 3.5)
    })
}
