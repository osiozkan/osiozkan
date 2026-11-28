//! Önceki bölümden yeni bölüm: dizinin bir sonraki bölümüne başlarken önceki bölümün başlığı,
//! stilleri, gömülü yazı tipleri/görselleri ve (isteğe bağlı) OP/ED gibi tekrar eden satırları
//! alınır; diyaloglar ve bölüme özgü bilgiler (video/ses yolu, anahtar kareler, playhead) atılır.
use crate::ass::{Entry, Script, SEC_GARBAGE};

#[derive(Clone, Debug, Default)]
pub struct Options {
    /// Bu stillerdeki satırlar korunur (ör. "OP", "ED", "OP Romaji"); büyük/küçük harf duyarsız.
    pub keep_styles: Vec<String>,
    /// Yorum satırları (çeviri notları, şablon satırları — `template`/`code` efektli karaoke şablonları) korunur
    pub keep_templates: bool,
}

/// Stil adı OP/ED şarkısına benziyor mu (öneri listesi için).
pub fn looks_like_song_style(name: &str) -> bool {
    let n = crate::qc::tr_lower(name);
    let words: Vec<&str> = n.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    words.iter().any(|w| matches!(*w, "op" | "ed" | "opening" | "ending" | "insert" | "song" | "şarkı" | "sarki" | "romaji" | "kanji" | "karaoke" | "kara"))
        || n.starts_with("op") && n[2..].chars().next().map_or(false, |c| c.is_ascii_digit())
        || n.starts_with("ed") && n[2..].chars().next().map_or(false, |c| c.is_ascii_digit())
}

pub fn from_previous(prev: &Script, o: &Options) -> Script {
    let keep: Vec<String> = o.keep_styles.iter().map(|s| crate::qc::tr_lower(s.trim())).collect();
    let mut s = prev.clone();
    s.entries.retain(|e| match e {
        Entry::Dialogue(d) => {
            keep.contains(&crate::qc::tr_lower(d.style.trim()))
                || o.keep_templates && d.comment && {
                    let ef = d.effect.trim_start().to_ascii_lowercase();
                    ef.starts_with("template") || ef.starts_with("code")
                }
        }
        // video/ses yolu, anahtar kareler, playhead, etkin satır: bölüme özgü
        Entry::Unknown { section, .. } if section == SEC_GARBAGE => false,
        _ => true,
    });
    // katlamalar (Aegisub folds) ve yer imleri eski satırlara aitti; temizle
    s.clean_extradata();
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_header_styles_fonts_and_song_lines() {
        let prev = Script::parse("[Script Info]\nTitle: Dizi 01\nPlayResX: 1920\nPlayResY: 1080\n\n[V4+ Styles]\nFormat: Name, Fontname, Fontsize, PrimaryColour, SecondaryColour, OutlineColour, BackColour, Bold, Italic, Underline, StrikeOut, ScaleX, ScaleY, Spacing, Angle, BorderStyle, Outline, Shadow, Alignment, MarginL, MarginR, MarginV, Encoding\nStyle: Default,Arial,60,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,2,2,10,10,10,1\nStyle: OP,Arial,50,&H00FFFFFF,&H000000FF,&H00000000,&H00000000,0,0,0,0,100,100,0,0,1,2,2,8,10,10,10,1\n\n[Fonts]\nfontname: a.ttf\n!!!!\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.00,0:00:03.00,Default,,0,0,0,,{=1}Merhaba\nDialogue: 0,0:01:00.00,0:01:03.00,op,,0,0,0,,Şarkı\nComment: 0,0:00:00.00,0:00:00.00,OP,,0,0,0,template line,{\\k}\n\n[Aegisub Project Garbage]\nVideo File: 01.mkv\n\n[Aegisub Extradata]\nData: 1,osisub.bookmark,e\n");
        let s = from_previous(&prev, &Options { keep_styles: vec!["OP".into()], keep_templates: true });
        let out = s.to_ass_string();
        assert!(out.contains("Title: Dizi 01") && out.contains("Style: OP,") && out.contains("fontname: a.ttf"), "{out}");
        assert!(!out.contains("Merhaba") && !out.contains("01.mkv") && !out.contains("osisub.bookmark"), "{out}");
        assert!(out.contains("Şarkı") && out.contains("template line"), "{out}");
        let s2 = from_previous(&prev, &Options::default());
        assert_eq!(s2.dialogues().count(), 0);
        assert!(looks_like_song_style("OP Romaji") && looks_like_song_style("ED2") && looks_like_song_style("Kara-Kanji"));
        assert!(!looks_like_song_style("Default") && !looks_like_song_style("Opaque sign") && !looks_like_song_style("Edit"));
    }
}
