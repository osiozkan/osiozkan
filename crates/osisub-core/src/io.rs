//! Dosya yükleme/kaydetme (uzantıya göre biçim seçimi).
use crate::ass::{decode_bytes, Script};
use crate::{srt, vtt};
use std::path::Path;

pub fn ext_of(p: &Path) -> String {
    p.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Açılabilen altyazı uzantıları (GUI dosya süzgeçleri, sürükle-bırak, toplu dönüştürme).
pub const OPEN_EXTS: &[&str] = &["ass", "ssa", "srt", "vtt", "lrc", "sub", "sbv", "ttml", "dfxp", "itt", "stl", "smi", "sami", "txt", "csv", "tsv", "xlsx"];

/// Başlıksız SubViewer: ilk dolu satır "00:00:01.00,00:00:02.00" biçiminde.
fn looks_subviewer(text: &str) -> bool {
    text.lines().map(str::trim).find(|l| !l.is_empty()).map_or(false, |l| {
        l.split_once(',').map_or(false, |(a, b)| a.contains(':') && b.contains(':') && crate::time::parse_generic(a).is_some() && crate::time::parse_generic(b).is_some())
    })
}

pub fn load_str(text: &str, ext: &str) -> Script {
    match ext {
        "srt" => srt::to_script(text),
        "vtt" => Script::from_dialogues(vtt::parse(text)),
        "lrc" => Script::from_dialogues(crate::formats::parse_lrc(text)),
        "sub" if text.trim_start().starts_with('{') => Script::from_dialogues(crate::formats::parse_microdvd(text, 23.976)),
        "sub" if text.contains("[INFORMATION]") || text.contains("[SUBTITLE]") || looks_subviewer(text) => Script::from_dialogues(crate::formats::parse_subviewer(text)),
        "smi" | "sami" => Script::from_dialogues(crate::formats::parse_sami(text)),
        "sbv" => Script::from_dialogues(crate::formats::parse_sbv(text)),
        "csv" | "tsv" => crate::csvimport::load(text),
        "ttml" | "dfxp" | "xml" | "itt" => Script::from_dialogues(crate::formats::parse_ttml(text)),
        // ASS bölümü olmayan düz metin: her satır bir altyazı (okuma hızıyla zamanlanır)
        "txt" if !text.contains("[Events]") && !text.to_ascii_lowercase().contains("[script info]") => {
            let items = crate::textimport::parse(text, crate::textimport::Split::Lines, true);
            Script::from_dialogues(crate::textimport::to_dialogues(&items, 0, 15.0, 1000, 7000, 100, "Default"))
        }
        _ => Script::parse(text),
    }
}

/// Seçilebilir kodlamalar (etiket, görünen ad).
pub const ENCODINGS: &[(&str, &str)] = &[
    ("utf-8", "UTF-8"),
    ("utf-16le", "UTF-16 LE"),
    ("utf-16be", "UTF-16 BE"),
    ("windows-1254", "Türkçe (Windows-1254)"),
    ("iso-8859-9", "Türkçe (ISO-8859-9)"),
    ("windows-1252", "Batı Avrupa (Windows-1252)"),
    ("windows-1250", "Orta Avrupa (Windows-1250)"),
    ("windows-1251", "Kiril (Windows-1251)"),
    ("shift_jis", "Japonca (Shift-JIS)"),
    ("euc-jp", "Japonca (EUC-JP)"),
    ("gbk", "Çince (GBK)"),
    ("big5", "Çince (Big5)"),
    ("euc-kr", "Korece (EUC-KR)"),
];

/// Baytları açıkça belirtilen kodlamayla çözer (`label` encoding_rs etiketi).
pub fn decode_with(bytes: &[u8], label: &str) -> Result<String, String> {
    let enc = encoding_rs::Encoding::for_label(label.as_bytes()).ok_or_else(|| format!("bilinmeyen kodlama: {}", label))?;
    let (text, _, _) = enc.decode(bytes);
    Ok(text.into_owned())
}

/// Belirtilen kodlamayla dosya yükle (BOM varsa BOM önceliklidir).
pub fn load_with_encoding(path: &Path, label: &str) -> Result<Script, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    if ext_of(path) == "xlsx" {
        return crate::xlsx::load_full(&bytes);
    }
    if crate::stl::is_stl(&bytes) {
        return crate::stl::parse(&bytes);
    }
    Ok(load_str(&decode_with(&bytes, label)?, &ext_of(path)))
}

pub fn load(path: &Path) -> Result<Script, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("{}: {}", path.display(), e))?;
    if ext_of(path) == "xlsx" {
        return crate::xlsx::load_full(&bytes);
    }
    // İkili EBU STL: uzantıdan bağımsız imzayla tanınır.
    if crate::stl::is_stl(&bytes) {
        return crate::stl::parse(&bytes);
    }
    Ok(load_str(&decode_bytes(&bytes), &ext_of(path)))
}

pub fn to_string(s: &Script, ext: &str) -> String {
    match ext {
        "srt" => srt::write(s),
        "vtt" => vtt::write(s),
        "lrc" => crate::formats::write_lrc(s),
        "sub" => crate::formats::write_microdvd(s, 23.976),
        "sbv" => crate::formats::write_sbv(s),
        "smi" | "sami" => crate::formats::write_sami(s),
        "ttml" | "dfxp" => crate::formats::write_ttml(s),
        "itt" => crate::ttml::write(s, crate::ttml::Profile::Itt { fps: 24000.0 / 1001.0 }),
        "txt" => crate::formats::write_txt(s),
        "csv" => crate::formats::write_csv(s),
        _ => s.to_ass_string(),
    }
}

/// Dosya baytları: metin biçimleri UTF-8, EBU STL ikili.
pub fn to_bytes(s: &Script, ext: &str) -> Vec<u8> {
    match ext {
        "stl" => crate::stl::write(s, 25.0),
        "xlsx" => crate::xlsx::to_bytes(s),
        _ => to_string(s, ext).into_bytes(),
    }
}

/// Önce geçici dosyaya yazıp yeniden adlandırır; yarım kalan yazma asıl dosyayı bozmaz.
pub fn save(s: &Script, path: &Path) -> Result<(), String> {
    let ext = ext_of(path);
    // .sub iki biçim olabilir: diskteki dosya SubViewer ise SubViewer olarak yaz (sessizce MicroDVD'ye çevirme)
    let out = if ext == "sub" && std::fs::read(path).map_or(false, |b| { let t = decode_bytes(&b); t.contains("[INFORMATION]") || t.contains("[SUBTITLE]") || looks_subviewer(&t) }) {
        crate::formats::write_subviewer(s).into_bytes()
    } else {
        to_bytes(s, &ext)
    };
    let tmp = path.with_extension(format!("{}.tmp", ext_of(path)));
    std::fs::write(&tmp, out).map_err(|e| format!("{}: {}", tmp.display(), e))?;
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {}", path.display(), e))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn explicit_encodings() {
        // "İyi şarkı" Windows-1254 baytları
        let bytes = [0xDD, b'y', b'i', b' ', 0xFE, b'a', b'r', b'k', 0xFD];
        assert_eq!(decode_with(&bytes, "windows-1254").unwrap(), "İyi şarkı");
        // Shift-JIS "日本語"
        let sj = [0x93, 0xFA, 0x96, 0x7B, 0x8C, 0xEA];
        assert_eq!(decode_with(&sj, "shift_jis").unwrap(), "日本語");
        assert!(decode_with(&bytes, "yok-boyle").is_err());
    }

    #[test]
    fn save_load() {
        let dir = std::env::temp_dir().join(format!("osisub_io_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let p = dir.join("t.ass");
        let s = Script::new_default();
        save(&s, &p).unwrap();
        assert_eq!(load(&p).unwrap().entries, s.entries);
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn subviewer_kaydi_bicimini_korur() {
        let d = std::env::temp_dir().join(format!("osisub-sv-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        let p = d.join("a.sub");
        std::fs::write(&p, "00:00:01.00,00:00:02.00\nMerhaba\n\n").unwrap();
        let sc = load(&p).unwrap();
        assert_eq!(sc.dialogues().count(), 1);
        save(&sc, &p).unwrap();
        let t = std::fs::read_to_string(&p).unwrap();
        assert!(!t.trim_start().starts_with('{'), "MicroDVD'ye çevrilmemeli: {t}");
        assert_eq!(load(&p).unwrap().dialogues().next().unwrap().text, "Merhaba");
        let _ = std::fs::remove_dir_all(&d);
    }
}