//! Excel (.xlsx) içe/dışa aktarma — elektronik tabloda çeviri yapan ekipler için (Subtitle Edit
//! Excel import/export). Bağımlılıksız küçük bir okuyucu: ZIP merkezi dizini + raw deflate
//! (miniz_oxide), `xl/sharedStrings.xml`, ilk çalışma sayfası ve hücre biçimleri (zaman biçimli
//! sayılar gün kesridir: 0.5 = 12:00:00). Sütunlar CSV içe aktarmayla aynı kurallarla bulunur.
use crate::ass::{Entry, Script};
use crate::csvimport::{self, Columns};

/// ZIP girdisi: ad → açılmış içerik.
fn zip_entries(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let u16le = |p: usize| -> Result<usize, String> { data.get(p..p + 2).map(|b| u16::from_le_bytes([b[0], b[1]]) as usize).ok_or_else(|| "bozuk ZIP".to_string()) };
    let u32le = |p: usize| -> Result<usize, String> { data.get(p..p + 4).map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize).ok_or_else(|| "bozuk ZIP".to_string()) };
    // merkezi dizin sonu (EOCD) imzası, sondan geriye (yorum en çok 64 KB)
    let lo = data.len().saturating_sub(22 + 65535);
    let eocd = (lo..data.len().saturating_sub(21)).rev().find(|&p| data[p..p + 4] == [0x50, 0x4b, 0x05, 0x06]).ok_or("ZIP değil (xlsx bekleniyordu)")?;
    let count = u16le(eocd + 10)?;
    let mut p = u32le(eocd + 16)?;
    let mut out = vec![];
    for _ in 0..count {
        if u32le(p)? != 0x0201_4b50 {
            return Err("bozuk ZIP merkezi dizini".into());
        }
        let method = u16le(p + 10)?;
        let csize = u32le(p + 20)?;
        let (nlen, xlen, clen) = (u16le(p + 28)?, u16le(p + 30)?, u16le(p + 32)?);
        let local = u32le(p + 42)?;
        let name = String::from_utf8_lossy(data.get(p + 46..p + 46 + nlen).ok_or("bozuk ZIP")?).into_owned();
        p += 46 + nlen + xlen + clen;
        if u32le(local)? != 0x0403_4b50 {
            return Err("bozuk ZIP yerel başlığı".into());
        }
        let start = local + 30 + u16le(local + 26)? + u16le(local + 28)?;
        let raw = data.get(start..start + csize).ok_or("bozuk ZIP verisi")?;
        let body = match method {
            0 => raw.to_vec(),
            8 => miniz_oxide::inflate::decompress_to_vec(raw).map_err(|e| format!("açılamadı ({}): {:?}", name, e))?,
            m => return Err(format!("desteklenmeyen sıkıştırma {} ({})", m, name)),
        };
        out.push((name, body));
    }
    Ok(out)
}

/// XML metin varlıklarını çözer (`&amp;`, `&#10;`, `&#x41;`).
fn unescape(s: &str) -> String {
    if !s.contains('&') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i..];
        let Some(j) = rest.find(';').filter(|&j| j < 12) else {
            out.push('&');
            rest = &rest[1..];
            continue;
        };
        let ent = &rest[1..j];
        let ch = match ent {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ if ent.starts_with("#x") || ent.starts_with("#X") => u32::from_str_radix(&ent[2..], 16).ok().and_then(char::from_u32),
            _ if ent.starts_with('#') => ent[1..].parse().ok().and_then(char::from_u32),
            _ => None,
        };
        match ch {
            Some(c) => {
                out.push(c);
                rest = &rest[j + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// `<tag ...>` açılış etiketinden öznitelik değeri.
fn attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let mut s = tag;
    loop {
        let i = s.find(name)?;
        let before_ok = i == 0 || s.as_bytes()[i - 1].is_ascii_whitespace();
        let after = &s[i + name.len()..];
        if before_ok && after.starts_with("=\"") {
            let v = &after[2..];
            return v.find('"').map(|e| &v[..e]);
        }
        s = &s[i + name.len()..];
    }
}

/// Bir öğenin (ör. `si`) tüm `<t>` metinlerini birleştirir (zengin metin parçaları; `rPh` fonetik
/// okunuşları — Japonca dosyalarda furigana — atlanır).
fn texts_of(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(i) = rest.find("<t") {
        let after = &rest[i + 2..];
        if !(after.starts_with('>') || after.starts_with(' ')) {
            rest = after;
            continue;
        }
        // okunuş (rPh) içindeyse atla
        let before = &xml[..xml.len() - rest.len() + i];
        let in_rph = before.rfind("<rPh").map_or(false, |a| before[a..].find("</rPh>").is_none());
        let Some(gt) = after.find('>') else { break };
        if after[..gt].ends_with('/') {
            rest = &after[gt + 1..];
            continue;
        }
        let body = &after[gt + 1..];
        let Some(end) = body.find("</t>") else { break };
        if !in_rph {
            out.push_str(&unescape(&body[..end]));
        }
        rest = &body[end + 4..];
    }
    out
}

/// `<name ...>...</name>` ya da `<name .../>` bloklarını sırayla gezer: (açılış etiketi, iç metin).
fn elements<'a>(xml: &'a str, name: &str) -> Vec<(&'a str, &'a str)> {
    let open = format!("<{}", name);
    let close = format!("</{}>", name);
    let mut out = vec![];
    let mut rest = xml;
    while let Some(i) = rest.find(&open) {
        let after = &rest[i + open.len()..];
        if !(after.starts_with('>') || after.starts_with(' ') || after.starts_with('/')) {
            rest = after;
            continue;
        }
        let Some(gt) = after.find('>') else { break };
        let tag = &after[..gt];
        if tag.ends_with('/') {
            out.push((tag, ""));
            rest = &after[gt + 1..];
            continue;
        }
        let body = &after[gt + 1..];
        let Some(end) = body.find(&close) else { break };
        out.push((tag, &body[..end]));
        rest = &body[end + close.len()..];
    }
    out
}

/// "B12" → sütun dizini 1 (0 tabanlı).
fn col_index(r: &str) -> Option<usize> {
    let letters: String = r.chars().take_while(|c| c.is_ascii_alphabetic()).collect();
    if letters.is_empty() {
        return None;
    }
    Some(letters.bytes().fold(0usize, |a, b| a * 26 + (b.to_ascii_uppercase() - b'A' + 1) as usize) - 1)
}

/// Biçim kodu zaman/tarih mi (Excel: h, s ya da [h] içeren; tırnak içi ve renk köşeli parantezleri hariç).
fn is_time_format(code: &str) -> bool {
    let mut q = false;
    let mut br = String::new();
    let mut in_br = false;
    for c in code.chars() {
        match c {
            '"' => q = !q,
            '[' if !q => {
                in_br = true;
                br.clear();
            }
            ']' if !q && in_br => {
                in_br = false;
                if matches!(br.to_ascii_lowercase().as_str(), "h" | "hh" | "m" | "mm" | "s" | "ss") {
                    return true;
                }
            }
            _ if in_br => br.push(c),
            'h' | 'H' | 's' | 'S' if !q => return true,
            _ => {}
        }
    }
    false
}

/// styles.xml → her hücre biçimi (cellXfs sırası) zaman biçimi mi.
fn time_styles(styles: &str) -> Vec<bool> {
    let custom: Vec<(u32, bool)> = elements(styles, "numFmt").iter().filter_map(|(t, _)| Some((attr(t, "numFmtId")?.parse().ok()?, is_time_format(&unescape(attr(t, "formatCode")?))))).collect();
    let Some((_, xfs)) = elements(styles, "cellXfs").into_iter().next() else { return vec![] };
    elements(xfs, "xf")
        .iter()
        .map(|(t, _)| {
            let id: u32 = attr(t, "numFmtId").and_then(|v| v.parse().ok()).unwrap_or(0);
            // yerleşik zaman biçimleri: 18–22 (h:mm…, m/d/yy h:mm), 45–47 (mm:ss, [h]:mm:ss, mm:ss.0)
            matches!(id, 18..=22 | 45..=47) || custom.iter().any(|&(i, t)| i == id && t)
        })
        .collect()
}

/// Gün kesri → `H:MM:SS.mmm` (csvimport::parse_time okur).
fn day_fraction_to_time(v: f64) -> String {
    let ms = (v.fract().abs() * 86_400_000.0).round() as i64 + (v.trunc() as i64).max(0) * 86_400_000;
    format!("{}:{:02}:{:02}.{:03}", ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60, ms % 1000)
}

/// İlk çalışma sayfasının hücreleri (satır satır; boş hücreler "" ile doldurulur).
pub fn read_rows(data: &[u8]) -> Result<Vec<Vec<String>>, String> {
    let entries = zip_entries(data)?;
    let get = |n: &str| entries.iter().find(|(k, _)| k.eq_ignore_ascii_case(n)).map(|(_, v)| String::from_utf8_lossy(v).into_owned());
    let shared: Vec<String> = get("xl/sharedStrings.xml").map(|x| elements(&x, "si").iter().map(|(_, b)| texts_of(b)).collect()).unwrap_or_default();
    let tstyles = get("xl/styles.xml").map(|s| time_styles(&s)).unwrap_or_default();
    // ilk sayfa: workbook.xml'deki ilk <sheet>'in r:id'si → rels hedefi; bulunamazsa sheet1
    let sheet_path = (|| {
        let wb = get("xl/workbook.xml")?;
        let (tag, _) = elements(&wb, "sheet").into_iter().next()?;
        let rid = attr(tag, "r:id")?;
        let rels = get("xl/_rels/workbook.xml.rels")?;
        let (rt, _) = elements(&rels, "Relationship").into_iter().find(|(t, _)| attr(t, "Id") == Some(rid))?;
        let target = attr(rt, "Target")?;
        Some(if let Some(abs) = target.strip_prefix('/') { abs.to_string() } else { format!("xl/{}", target) })
    })()
    .unwrap_or_else(|| "xl/worksheets/sheet1.xml".into());
    let sheet = get(&sheet_path).or_else(|| get("xl/worksheets/sheet1.xml")).ok_or("çalışma sayfası bulunamadı")?;
    let mut rows = vec![];
    for (rtag, rbody) in elements(&sheet, "row") {
        // atlanan boş satırlar (r="5" sonra r="8") korunmaz: altyazı için önemsiz
        let _ = rtag;
        let mut row: Vec<String> = vec![];
        for (ctag, cbody) in elements(rbody, "c") {
            let idx = attr(ctag, "r").and_then(col_index).unwrap_or(row.len());
            let v = elements(cbody, "v").first().map(|(_, b)| unescape(b)).unwrap_or_default();
            let val = match attr(ctag, "t") {
                Some("s") => v.trim().parse::<usize>().ok().and_then(|i| shared.get(i).cloned()).unwrap_or_default(),
                Some("inlineStr") => elements(cbody, "is").first().map(|(_, b)| texts_of(b)).unwrap_or_default(),
                Some("str") | Some("e") => v,
                Some("b") => (if v == "1" { "TRUE" } else { "FALSE" }).to_string(),
                _ => {
                    let timey = attr(ctag, "s").and_then(|s| s.parse::<usize>().ok()).and_then(|s| tstyles.get(s).copied()).unwrap_or(false);
                    match v.parse::<f64>() {
                        Ok(f) if timey => day_fraction_to_time(f),
                        _ => v,
                    }
                }
            };
            if idx >= row.len() {
                row.resize(idx + 1, String::new());
            }
            row[idx] = val;
        }
        rows.push(row);
    }
    Ok(rows)
}

/// .xlsx dosyasını belgeye çevirir (CSV ile aynı sütun tahmini).
pub fn load(data: &[u8]) -> Result<Script, String> {
    let rows = read_rows(data)?;
    let Some(first) = rows.first() else { return Ok(csvimport::to_script(vec![])) };
    let (cols, header) = match csvimport::guess_columns(first) {
        Some(c) => (c, true),
        None => (Columns { start: 0, end: 1, text: first.len().saturating_sub(1).max(2), actor: None, style: None }, false),
    };
    let (d, _) = csvimport::to_dialogues(&rows, header, &cols);
    if d.is_empty() && rows.len() > header as usize {
        return Err("zaman sütunları okunamadı (Başlangıç/Bitiş/Metin başlıkları bekleniyor)".into());
    }
    Ok(csvimport::to_script(d))
}

// ---------------------------------------------------------------- dışa aktarma

fn crc32(data: &[u8]) -> u32 {
    let mut table = [0u32; 256];
    for (i, t) in table.iter_mut().enumerate() {
        let mut c = i as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 { 0xEDB8_8320 ^ (c >> 1) } else { c >> 1 };
        }
        *t = c;
    }
    !data.iter().fold(!0u32, |c, &b| table[((c ^ b as u32) & 0xff) as usize] ^ (c >> 8))
}

/// Sıkıştırmasız (stored) ZIP; xlsx okuyucuların hepsi kabul eder.
fn zip_store(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut out = vec![];
    let mut central = vec![];
    for (name, body) in files {
        let off = out.len() as u32;
        let crc = crc32(body);
        let mut h = vec![];
        h.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        h.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0x21, 0]); // sürüm, bayrak, yöntem=0, saat, tarih (1980-01-01)
        h.extend_from_slice(&crc.to_le_bytes());
        h.extend_from_slice(&(body.len() as u32).to_le_bytes());
        h.extend_from_slice(&(body.len() as u32).to_le_bytes());
        h.extend_from_slice(&(name.len() as u16).to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&h);
        out.extend_from_slice(name.as_bytes());
        out.extend_from_slice(body);
        central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        central.extend_from_slice(&[20, 0]);
        central.extend_from_slice(&h[4..30]);
        central.extend_from_slice(&[0; 10]); // yorum uzunluğu, disk, iç/dış öznitelik
        central.extend_from_slice(&off.to_le_bytes());
        central.extend_from_slice(name.as_bytes());
    }
    let (cd_off, cd_len) = (out.len() as u32, central.len() as u32);
    out.extend_from_slice(&central);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&cd_len.to_le_bytes());
    out.extend_from_slice(&cd_off.to_le_bytes());
    out.extend_from_slice(&[0; 2]);
    out
}

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            c if (c as u32) < 0x20 && c != '\n' && c != '\t' => {}
            c => o.push(c),
        }
    }
    o
}

fn col_name(mut i: usize) -> String {
    let mut s = vec![];
    loop {
        s.push(b'A' + (i % 26) as u8);
        if i < 26 {
            break;
        }
        i = i / 26 - 1;
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}

/// Diyalog satırlarını tabloya yazar: # / Başlangıç / Bitiş / Stil / Konuşan / Metin (+ Not:
/// yorum satırları). Zamanlar Excel zaman biçimiyle (`[h]:mm:ss.000`) — tabloda düzenlenip geri
/// içe aktarılabilir. `\N` hücrede satır sonu olur.
pub fn to_bytes(s: &Script) -> Vec<u8> {
    let header = ["#", "Start", "End", "Style", "Actor", "Text", "Comment"];
    let mut rows = String::new();
    let cell_s = |r: usize, c: usize, v: &str| format!("<c r=\"{}{}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>", col_name(c), r, esc(v));
    rows.push_str("<row r=\"1\">");
    for (c, h) in header.iter().enumerate() {
        rows.push_str(&cell_s(1, c, h));
    }
    rows.push_str("</row>");
    let mut r = 1;
    for d in s.entries.iter().filter_map(|e| if let Entry::Dialogue(d) = e { Some(d) } else { None }) {
        r += 1;
        let day = |ms: i64| ms as f64 / 86_400_000.0;
        rows.push_str(&format!(
            "<row r=\"{r}\"><c r=\"A{r}\"><v>{}</v></c><c r=\"B{r}\" s=\"1\"><v>{}</v></c><c r=\"C{r}\" s=\"1\"><v>{}</v></c>{}{}{}{}</row>",
            r - 1,
            day(d.start_time),
            day(d.end_time),
            cell_s(r, 3, &d.style),
            cell_s(r, 4, &d.actor),
            cell_s(r, 5, &d.text.replace("\\N", "\n")),
            if d.comment { cell_s(r, 6, "x") } else { String::new() },
        ));
    }
    let sheet = format!(
        "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><cols><col min=\"1\" max=\"1\" width=\"6\" customWidth=\"1\"/><col min=\"2\" max=\"3\" width=\"13\" customWidth=\"1\"/><col min=\"4\" max=\"5\" width=\"14\" customWidth=\"1\"/><col min=\"6\" max=\"6\" width=\"70\" customWidth=\"1\"/></cols><sheetData>{}</sheetData></worksheet>",
        rows
    );
    let files: Vec<(&str, Vec<u8>)> = vec![
        ("[Content_Types].xml", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.styles+xml\"/></Types>".to_vec()),
        ("_rels/.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>".to_vec()),
        ("xl/workbook.xml", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets><sheet name=\"Subtitles\" sheetId=\"1\" r:id=\"rId1\"/></sheets></workbook>".to_vec()),
        ("xl/_rels/workbook.xml.rels", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles\" Target=\"styles.xml\"/></Relationships>".to_vec()),
        ("xl/styles.xml", b"<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<styleSheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><numFmts count=\"1\"><numFmt numFmtId=\"164\" formatCode=\"[h]:mm:ss.000\"/></numFmts><fonts count=\"1\"><font><sz val=\"11\"/><name val=\"Calibri\"/></font></fonts><fills count=\"2\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill></fills><borders count=\"1\"><border/></borders><cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs><cellXfs count=\"2\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\"/><xf numFmtId=\"164\" fontId=\"0\" fillId=\"0\" borderId=\"0\" xfId=\"0\" applyNumberFormat=\"1\"/></cellXfs><cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>".to_vec()),
        ("xl/worksheets/sheet1.xml", sheet.into_bytes()),
    ];
    zip_store(&files)
}

/// İçe aktarılan tablodaki "Comment" sütunu (x/1/true) satırı yorum yapar; `load` sonrası uygulanır.
pub fn apply_comment_column(rows: &[Vec<String>], script: &mut Script) {
    let Some(h) = rows.first() else { return };
    let Some(ci) = h.iter().position(|c| matches!(crate::qc::tr_lower(c.trim()).as_str(), "comment" | "yorum")) else { return };
    let marks: Vec<bool> = rows.iter().skip(1).map(|r| matches!(r.get(ci).map(|s| s.trim().to_ascii_lowercase()).as_deref(), Some("x" | "1" | "true" | "evet" | "yes"))).collect();
    let mut k = 0;
    for e in script.entries.iter_mut() {
        if let Entry::Dialogue(d) = e {
            if marks.get(k).copied().unwrap_or(false) {
                d.comment = true;
            }
            k += 1;
        }
    }
}

/// Dosyadan: satırlar + yorum sütunu.
pub fn load_full(data: &[u8]) -> Result<Script, String> {
    let mut s = load(data)?;
    if let Ok(rows) = read_rows(data) {
        // yalnız zamanı okunabilen satırlar diyalog oldu: yorum işaretlerini aynı süzgeçle eşle
        let header = rows.first().map_or(false, |f| csvimport::guess_columns(f).is_some());
        if header {
            let c = csvimport::guess_columns(&rows[0]).unwrap();
            let kept: Vec<Vec<String>> = std::iter::once(rows[0].clone())
                .chain(rows.iter().skip(1).filter(|r| csvimport::parse_time(r.get(c.start).map_or("", |s| s)).is_some() && csvimport::parse_time(r.get(c.end).map_or("", |s| s)).is_some()).cloned())
                .collect();
            apply_comment_column(&kept, &mut s);
        }
    }
    Ok(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ass::Dialogue;

    fn sample() -> Script {
        Script::parse("[Script Info]\nScriptType: v4.00+\n\n[Events]\nFormat: Layer, Start, End, Style, Name, MarginL, MarginR, MarginV, Effect, Text\nDialogue: 0,0:00:01.50,0:00:03.20,Default,Ali,0,0,0,,Merhaba & <dünya>\\Nikinci satır\nComment: 0,1:02:03.04,1:02:05.00,Sign,,0,0,0,,{\\an8}TABELA \"x\"\n")
    }

    #[test]
    fn roundtrip_export_import() {
        let s = sample();
        let bytes = to_bytes(&s);
        let back = load_full(&bytes).unwrap();
        let d: Vec<&Dialogue> = back.entries.iter().filter_map(|e| if let Entry::Dialogue(d) = e { Some(d) } else { None }).collect();
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].start_time, d[0].end_time), (1500, 3200));
        assert_eq!(d[0].text, "Merhaba & <dünya>\\Nikinci satır");
        assert_eq!(d[0].actor, "Ali");
        assert!(!d[0].comment);
        assert_eq!((d[1].start_time, d[1].end_time), (3_723_040, 3_725_000));
        assert_eq!(d[1].style, "Sign");
        assert_eq!(d[1].text, "{\\an8}TABELA \"x\"");
        assert!(d[1].comment);
    }

    #[test]
    fn crc_known_value() {
        assert_eq!(crc32(b"123456789"), 0xCBF4_3926);
    }

    #[test]
    fn time_formats() {
        assert!(is_time_format("[h]:mm:ss.000"));
        assert!(is_time_format("hh:mm:ss"));
        assert!(!is_time_format("0.00"));
        assert!(!is_time_format("\"h\"0"));
        assert!(!is_time_format("[Red]0.0"));
        assert!(is_time_format("[mm]:ss"));
        assert_eq!(day_fraction_to_time(0.5), "12:00:00.000");
        assert_eq!(day_fraction_to_time(1.5 / 86400.0), "0:00:01.500");
    }

    #[test]
    fn shared_strings_rich_text_and_phonetic() {
        let si = "<r><t>Kon</t></r><r><t xml:space=\"preserve\">nichi &amp; wa</t></r><rPh sb=\"0\" eb=\"1\"><t>こん</t></rPh>";
        assert_eq!(texts_of(si), "Konnichi & wa");
        assert_eq!(col_index("AB12"), Some(27));
        assert_eq!(col_name(27), "AB");
        assert_eq!(unescape("a&#10;b&#x41;&bogus;"), "a\nbA&bogus;");
    }

    /// Excel'in kendi ürettiği biçim: deflate sıkıştırma, paylaşılan dizgiler, zaman biçimli hücreler
    /// ve atlanmış boş hücreler (gerçek dosya olmadan elle kurulur).
    #[test]
    fn deflated_shared_strings_sheet() {
        let comp = |b: &[u8]| miniz_oxide::deflate::compress_to_vec(b, 6);
        let shared = br#"<sst><si><t>Start</t></si><si><t>End</t></si><si><t>Translation</t></si><si><t>Selam</t></si></sst>"#;
        let styles = br#"<styleSheet><numFmts><numFmt numFmtId="170" formatCode="hh:mm:ss.00"/></numFmts><cellXfs count="2"><xf numFmtId="0"/><xf numFmtId="170"/></cellXfs></styleSheet>"#;
        let sheet = br#"<worksheet><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="D1" t="s"><v>2</v></c></row><row r="2"><c r="A2" s="1"><v>2.3148148148148147E-5</v></c><c r="B2" s="1"><v>4.6296296296296294E-5</v></c><c r="D2" t="s"><v>3</v></c></row><row r="3"><c r="A3"><v>5</v></c><c r="B3"><v>6.25</v></c><c r="D3" t="inlineStr"><is><t>Saniye</t></is></c></row></sheetData></worksheet>"#;
        // stored ZIP yazıcısını kullanıp sonra elle deflate'li girdiler kur
        let mut files: Vec<(String, Vec<u8>, Vec<u8>)> = vec![];
        for (n, b) in [("xl/sharedStrings.xml", &shared[..]), ("xl/styles.xml", &styles[..]), ("xl/worksheets/sheet1.xml", &sheet[..])] {
            files.push((n.to_string(), b.to_vec(), comp(b)));
        }
        let mut out = vec![];
        let mut central = vec![];
        for (name, raw, c) in &files {
            let off = out.len() as u32;
            let mut h = vec![];
            h.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
            h.extend_from_slice(&[20, 0, 0, 0, 8, 0, 0, 0, 0x21, 0]);
            h.extend_from_slice(&crc32(raw).to_le_bytes());
            h.extend_from_slice(&(c.len() as u32).to_le_bytes());
            h.extend_from_slice(&(raw.len() as u32).to_le_bytes());
            h.extend_from_slice(&(name.len() as u16).to_le_bytes());
            h.extend_from_slice(&0u16.to_le_bytes());
            out.extend_from_slice(&h);
            out.extend_from_slice(name.as_bytes());
            out.extend_from_slice(c);
            central.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
            central.extend_from_slice(&[20, 0]);
            central.extend_from_slice(&h[4..30]);
            central.extend_from_slice(&[0; 10]);
            central.extend_from_slice(&off.to_le_bytes());
            central.extend_from_slice(name.as_bytes());
        }
        let (o, l) = (out.len() as u32, central.len() as u32);
        out.extend_from_slice(&central);
        out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
        out.extend_from_slice(&[0; 4]);
        out.extend_from_slice(&3u16.to_le_bytes());
        out.extend_from_slice(&3u16.to_le_bytes());
        out.extend_from_slice(&l.to_le_bytes());
        out.extend_from_slice(&o.to_le_bytes());
        out.extend_from_slice(&[0; 2]);
        let rows = read_rows(&out).unwrap();
        assert_eq!(rows[0], vec!["Start", "End", "", "Translation"]);
        let s = load(&out).unwrap();
        let d: Vec<&Dialogue> = s.entries.iter().filter_map(|e| if let Entry::Dialogue(d) = e { Some(d) } else { None }).collect();
        assert_eq!(d.len(), 2);
        assert_eq!((d[0].start_time, d[0].end_time, d[0].text.as_str()), (2000, 4000, "Selam"));
        // biçimsiz sayı: saniye
        assert_eq!((d[1].start_time, d[1].end_time, d[1].text.as_str()), (5000, 6250, "Saniye"));
    }

    #[test]
    fn not_a_zip() {
        assert!(load(b"hello world, this is not a zip file at all").is_err());
    }
}
