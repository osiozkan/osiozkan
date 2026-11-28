//! Satır bölme araçları (Aegisub "Split lines"): satır sonlarından (`\N`) ve karaoke hecelerinden.
use crate::ass::Dialogue;
use crate::tags::{self, Part};

/// Metni üst düzeydeki `\N`/`\n` sınırlarından parçalara ayırır (etiket blokları içinde değil).
fn split_text(text: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    for p in tags::split(text) {
        match p {
            Part::Block(b) => {
                let last = parts.last_mut().unwrap();
                last.push('{');
                last.push_str(b);
                last.push('}');
            }
            Part::Text(t) => {
                let t = t.replace("\\n", "\\N");
                let mut it = t.split("\\N");
                if let Some(first) = it.next() {
                    parts.last_mut().unwrap().push_str(first);
                }
                for rest in it {
                    parts.push(rest.to_string());
                }
            }
        }
    }
    parts
}

/// Metnin sonunda geçerli olan etiket durumu (blok gövdesi olarak): her etiketin son değeri
/// (\pos/\an gibi ilk-geçerlilerde ilki), `\r` sıfırlar; karaoke (`\k`) ve `\t` taşınmaz,
/// yalnız satırın baştaki `\t`'leri (tüm satırı canlandıran) korunur.
fn carried_state(text: &str) -> String {
    use crate::overrides::{self, Seg, Tag};
    let mut st: Vec<Tag> = Vec::new();
    for (bi, g) in overrides::parse(text).into_iter().enumerate() {
        let Seg::Block(tags) = g else { continue };
        for t in tags {
            let n = t.name.as_str();
            if n == "r" {
                st.retain(|x| overrides::first_wins(&x.name));
                if !t.arg.trim().is_empty() { st.push(t); }
                continue;
            }
            if matches!(n, "k" | "kf" | "ko" | "K" | "kt" | "" | "p") || (n == "t" && bi != 0) {
                continue;
            }
            if n == "t" {
                st.push(t);
                continue;
            }
            if overrides::first_wins(n) {
                if !st.iter().any(|x| x.name == n) { st.push(t); }
                continue;
            }
            st.retain(|x| x.name != n);
            st.push(t);
        }
    }
    // \t'ler sona (önlerine konan sabit değerler animasyonu iptal etmesin)
    let (ts, rest): (Vec<Tag>, Vec<Tag>) = st.into_iter().partition(|t| t.name == "t");
    overrides::block_to_string(&rest.into_iter().chain(ts).collect::<Vec<_>>())
}

/// Satırı `\N` noktalarından ayrı olaylara böler. `keep_times`: her parça aynı zamanı alır
/// (üst/alt aynı anda); değilse süre görünür karakter sayısına göre paylaşılır. Bölünecek bir şey
/// yoksa tek öğeli liste döner. Boş parçalar atlanır.
pub fn split_at_breaks(d: &Dialogue, keep_times: bool) -> Vec<Dialogue> {
    let parts = split_text(&d.text);
    if parts.len() < 2 {
        return vec![d.clone()];
    }
    let mut texts: Vec<String> = Vec::new();
    for (k, p) in parts.iter().enumerate() {
        let body = if k == 0 {
            p.clone()
        } else {
            // önceki parçaların sonundaki geçerli biçim durumu (renk, italik, konum, yazı tipi…) taşınır;
            // eskiden ilk blok aynen kopyalanıyordu (`{\i1}İtalik{\i0} düz\Nikinci` ikinciyi italik yapıyordu)
            let state = carried_state(&parts[..k].concat());
            let pre = if state.is_empty() { String::new() } else { format!("{{{}}}", state) };
            // parçanın kendi baştaki bloğu durumla birleşsin (`{..}{..}` yerine tek blok)
            let pt = p.trim_start();
            if !pre.is_empty() && pt.starts_with('{') && !pt.starts_with("{\\{") {
                crate::overrides::clean(&format!("{}{}", pre, pt))
            } else {
                format!("{}{}", pre, pt)
            }
        };
        texts.push(body.trim_end().to_string());
    }
    let texts: Vec<String> = texts.into_iter().filter(|t| !tags::visible_text(t).trim().is_empty()).collect();
    if texts.len() < 2 {
        return vec![d.clone()];
    }
    let lens: Vec<usize> = texts.iter().map(|t| tags::visible_text(t).trim().chars().count().max(1)).collect();
    let total: usize = lens.iter().sum();
    let dur = d.duration().max(0);
    let mut t = d.start_time;
    let mut acc = 0usize;
    let n = texts.len();
    texts
        .into_iter()
        .enumerate()
        .map(|(k, text)| {
            let (s, e) = if keep_times {
                (d.start_time, d.end_time)
            } else {
                acc += lens[k];
                let e = if k + 1 == n { d.end_time } else { d.start_time + (dur as f64 * acc as f64 / total as f64).round() as i64 };
                let s = t;
                t = e;
                (s, e)
            };
            Dialogue { start_time: s, end_time: e, text, ..d.clone() }
        })
        .collect()
}

/// Karaoke satırını her hece bir olay olacak şekilde böler (Aegisub "Split by karaoke").
/// Baştaki karaoke dışı etiketler (konum, renk…) korunur; hece metninden `\k` atılır.
pub fn split_karaoke(d: &Dialogue) -> Vec<Dialogue> {
    let syl = tags::karaoke_syllables(&d.text);
    if syl.len() < 2 {
        return vec![d.clone()];
    }
    // baştaki bloktan karaoke etiketlerini çıkar
    let lead = match tags::split(&d.text).first() {
        Some(Part::Block(b)) => {
            let kept: Vec<&str> = b.split('\\').skip(1).filter(|t| !(t.starts_with('k') || t.starts_with('K')) || t.starts_with("kt")).collect();
            if kept.is_empty() {
                String::new()
            } else {
                format!("{{\\{}}}", kept.join("\\"))
            }
        }
        _ => String::new(),
    };
    let mut out = Vec::new();
    let mut t = d.start_time;
    for (cs, text) in syl {
        let dur = cs * 10;
        let s = t;
        t += dur;
        let vis = tags::strip_tags(&text);
        if vis.trim().is_empty() {
            continue;
        }
        out.push(Dialogue { start_time: s, end_time: t.min(d.end_time.max(s)), text: format!("{}{}", lead, vis.trim()), ..d.clone() });
    }
    if out.is_empty() {
        vec![d.clone()]
    } else {
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(t: &str) -> Dialogue {
        Dialogue { start_time: 1000, end_time: 4000, text: t.into(), ..Default::default() }
    }

    #[test]
    fn splits_at_breaks_proportionally() {
        let v = split_at_breaks(&d("{\\an8\\pos(10,10)}Birinci satır{\\i1}\\Nikinci{\\i0} uzun satır"), false);
        assert_eq!(v.len(), 2);
        assert_eq!(v[0].text, "{\\an8\\pos(10,10)}Birinci satır{\\i1}");
        assert_eq!(v[1].text, "{\\an8\\pos(10,10)\\i1}ikinci{\\i0} uzun satır");
        // ilk blok aynen kopyalanmaz: kapanmış italik taşınmaz, satır içi renk taşınır
        let w = split_at_breaks(&d("{\\i1}Ital{\\i0} normal\\Nikinci"), true);
        assert_eq!(w[1].text, "{\\i0}ikinci");
        let w = split_at_breaks(&d("a {\\c&H0000FF&}kırmızı\\Nhâlâ kırmızı"), true);
        assert_eq!(w[1].text, "{\\c&H0000FF&}hâlâ kırmızı");
        // 13 / 17 karakter → 3000 ms paylaşımı
        assert_eq!((v[0].start_time, v[0].end_time, v[1].start_time, v[1].end_time), (1000, 2300, 2300, 4000));
        let k = split_at_breaks(&d("a\\Nb\\N\\Nc"), true);
        assert_eq!(k.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["a", "b", "c"]);
        assert!(k.iter().all(|x| (x.start_time, x.end_time) == (1000, 4000)));
        assert_eq!(split_at_breaks(&d("tek satır"), false).len(), 1);
        // etiket içindeki \N bölünmez (çizim/clip koordinatı değil, metin)
        assert_eq!(split_at_breaks(&d("{\\clip(m 0 0 l 1 1)}a b"), false).len(), 1);
    }

    #[test]
    fn splits_karaoke_syllables() {
        let v = split_karaoke(&d("{\\an8\\k20}ka{\\k30}ra{\\k0}{\\k50}o ke"));
        assert_eq!(v.iter().map(|x| (x.start_time, x.end_time, x.text.as_str())).collect::<Vec<_>>(), vec![(1000, 1200, "{\\an8}ka"), (1200, 1500, "{\\an8}ra"), (1500, 2000, "{\\an8}o ke")]);
        assert_eq!(split_karaoke(&d("düz metin")).len(), 1);
    }
}
