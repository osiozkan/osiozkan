//! ffmpeg olmadan ses çözme (symphonia, saf Rust): ffmpeg bulunamayınca dalga formu ve
//! zamanlama yine çalışsın diye. Desteklenen: MKV/MP4/OGG/WAV kapsayıcılarında AAC, FLAC, Vorbis,
//! MP3, ALAC, PCM (Opus yok — o durumda ffmpeg gerekir).
use std::path::Path;
use symphonia::core::audio::SampleBuffer;
use symphonia::core::codecs::{DecoderOptions, CODEC_TYPE_NULL};
use symphonia::core::errors::Error;
use symphonia::core::formats::FormatOptions;
use symphonia::core::io::MediaSourceStream;
use symphonia::core::meta::MetadataOptions;
use symphonia::core::probe::Hint;

/// İlk ses izinin süresi (ms; kapsayıcı başlığından, çözmeden).
pub fn duration_ms(path: &Path) -> Result<i64, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe().format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default()).map_err(|e| format!("kapsayıcı tanınmadı: {e}"))?;
    let t = probed.format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL && t.codec_params.sample_rate.is_some()).ok_or("ses izi yok")?;
    let sr = t.codec_params.sample_rate.unwrap_or(48000).max(1) as i64;
    match t.codec_params.n_frames {
        Some(n) => Ok(n as i64 * 1000 / sr),
        // süre başlıkta yoksa (bazı MKV'ler) çözerek
        None => decode_mono(path, 1000).map(|v| v.len() as i64),
    }
}

/// İlk ses izini tek kanala indirip `rate` örnekleme hızında 16 bit örnekler olarak çözer.
/// Hız düşürme kutu süzgeciyle (dalga formu ve konuşma algılama için yeterli).
pub fn decode_mono(path: &Path, rate: u32) -> Result<Vec<i16>, String> {
    let file = std::fs::File::open(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    let mss = MediaSourceStream::new(Box::new(file), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let probed = symphonia::default::get_probe()
        .format(&hint, mss, &FormatOptions::default(), &MetadataOptions::default())
        .map_err(|e| format!("kapsayıcı tanınmadı: {e}"))?;
    let mut format = probed.format;
    let track = format.tracks().iter().find(|t| t.codec_params.codec != CODEC_TYPE_NULL && t.codec_params.sample_rate.is_some()).ok_or("ses izi yok")?;
    let tid = track.id;
    let src_rate = track.codec_params.sample_rate.unwrap_or(48000);
    let mut dec = symphonia::default::get_codecs().make(&track.codec_params, &DecoderOptions::default()).map_err(|e| format!("ses çözücüsü yok (ffmpeg gerekir): {e}"))?;
    let step = src_rate as f64 / rate.max(1) as f64;
    let mut out: Vec<i16> = Vec::new();
    // kutu süzgeci durumu: (toplam, sayı, sonraki çıkış örneğinin kaynak konumu)
    let (mut acc, mut cnt, mut pos, mut next) = (0f64, 0u32, 0u64, step);
    let mut buf: Option<SampleBuffer<f32>> = None;
    loop {
        let packet = match format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == std::io::ErrorKind::UnexpectedEof => break,
            Err(Error::ResetRequired) => break,
            Err(e) => return Err(format!("okuma hatası: {e}")),
        };
        if packet.track_id() != tid {
            continue;
        }
        let decoded = match dec.decode(&packet) {
            Ok(d) => d,
            Err(Error::DecodeError(_)) => continue, // bozuk paket: atla (ffmpeg de devam eder)
            Err(e) => return Err(format!("çözme hatası: {e}")),
        };
        let spec = *decoded.spec();
        let ch = spec.channels.count().max(1);
        let b = buf.get_or_insert_with(|| SampleBuffer::new(decoded.capacity() as u64, spec));
        if b.capacity() < decoded.capacity() * ch {
            *b = SampleBuffer::new(decoded.capacity() as u64, spec);
        }
        b.copy_interleaved_ref(decoded);
        for frame in b.samples().chunks(ch) {
            acc += frame.iter().map(|&v| v as f64).sum::<f64>() / ch as f64;
            cnt += 1;
            pos += 1;
            if pos as f64 >= next {
                let v = (acc / cnt as f64 * 32767.0).clamp(-32768.0, 32767.0);
                out.push(v as i16);
                acc = 0.0;
                cnt = 0;
                next += step;
            }
        }
    }
    if out.is_empty() {
        return Err("ses çözülemedi".into());
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    #[test]
    fn decodes_wav_and_downsamples() {
        // 44.1 kHz stereo 16 bit WAV: 1 sn, sol kanal 440 Hz sinüs, sağ sessiz
        let sr = 44100u32;
        let n = sr as usize;
        let mut data = Vec::with_capacity(n * 4);
        for i in 0..n {
            let v = ((i as f64 * 440.0 * 2.0 * std::f64::consts::PI / sr as f64).sin() * 20000.0) as i16;
            data.extend_from_slice(&v.to_le_bytes());
            data.extend_from_slice(&0i16.to_le_bytes());
        }
        let mut wav = Vec::new();
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + data.len() as u32).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&2u16.to_le_bytes());
        wav.extend_from_slice(&sr.to_le_bytes());
        wav.extend_from_slice(&(sr * 4).to_le_bytes());
        wav.extend_from_slice(&4u16.to_le_bytes());
        wav.extend_from_slice(&16u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&(data.len() as u32).to_le_bytes());
        wav.extend_from_slice(&data);
        let p = std::env::temp_dir().join(format!("osisub-na-{}.wav", std::process::id()));
        std::fs::write(&p, &wav).unwrap();
        let s = super::decode_mono(&p, 8000).unwrap();
        let _ = std::fs::remove_file(&p);
        assert!((s.len() as i64 - 8000).abs() <= 2, "{}", s.len());
        let peak = s.iter().map(|v| v.unsigned_abs()).max().unwrap();
        // tek kanal sinüs + sessiz kanal ortalaması ≈ 10000 tepe
        assert!(peak > 8000 && peak < 11000, "{peak}");
    }
}

#[cfg(test)]
mod media_tests {
    /// Gerçek kapsayıcı/codec'lerle ffmpeg çözümüne karşı (MEDIA_TEST=1; ffmpeg gerekir).
    #[test]
    fn matches_ffmpeg_on_real_codecs() {
        if std::env::var("MEDIA_TEST").is_err() || !crate::ffmpeg_available() {
            return;
        }
        let dir = std::env::temp_dir().join(format!("osisub-na2-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for (name, args) in [("a.mkv", vec!["-c:a", "aac"]), ("b.mkv", vec!["-c:a", "flac"]), ("c.mp4", vec!["-c:a", "aac"]), ("d.ogg", vec!["-c:a", "libvorbis"]), ("e.mp3", vec!["-c:a", "libmp3lame"])] {
            let p = dir.join(name);
            let mut cmd = std::process::Command::new(crate::ffmpeg_bin());
            cmd.args(["-v", "error", "-y", "-f", "lavfi", "-i", "aevalsrc=0.5*sin(2*PI*300*t)*lt(mod(t\\,1)\\,0.5)|0.3*sin(2*PI*500*t):s=48000:d=4"]).args(&args).arg(&p);
            if !cmd.status().map(|s| s.success()).unwrap_or(false) {
                eprintln!("{name}: ffmpeg kodlayıcı yok, atlandı");
                continue;
            }
            let ours = super::decode_mono(&p, 8000).unwrap_or_else(|e| panic!("{name}: {e}"));
            let theirs = crate::load_audio_ffmpeg(&p, 8000).unwrap().samples;
            // 10 ms blok zarfları karşılaştırılır (kodlayıcı gecikmesi ±40 ms içinde)
            let env = |v: &[i16]| v.chunks(80).map(|c| c.iter().map(|x| x.unsigned_abs() as f64).sum::<f64>() / c.len() as f64).collect::<Vec<f64>>();
            let (a, b) = (env(&ours), env(&theirs));
            assert!((a.len() as i64 - b.len() as i64).abs() <= 10, "{name}: uzunluk {} / {}", a.len(), b.len());
            let best = (-6i64..=6).map(|sh| {
                let n = a.len().min(b.len()) as i64 - 12;
                (6..n).map(|i| (a[i as usize] - b[(i + sh) as usize]).abs()).sum::<f64>() / (n - 6) as f64
            }).fold(f64::MAX, f64::min);
            let mean = b.iter().sum::<f64>() / b.len() as f64;
            assert!(best < mean * 0.15, "{name}: fark {best:.0} / ort {mean:.0}");
        }
        let _ = std::fs::remove_dir_all(&dir);
    }
}
