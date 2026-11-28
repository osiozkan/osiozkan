//! Perspektif uydurma: düz bir dikdörtgeni (metin/çizim kutusu) ekrandaki 4 köşeli bir dörtgene
//! oturtan `\frx \fry \frz \fscx \fscy \fax \pos \org` değerlerini bulur. İleri model libass'ın
//! dönüşüm zinciridir (ölçek → eğme → `\org` çevresinde frz, frx, fry → 20000 birim kamera
//! uzaklığıyla izdüşüm); ters çözüm Levenberg–Marquardt ile yapılır.
//!
//! Kamera uzaklığı libass'ta 20000 (26.6 sabit nokta) = **312.5 render pikseli**dir; betik
//! koordinatında `312.5 × PlayResY / LayoutResY` (LayoutRes yoksa render yüksekliği). Bu yüzden
//! perspektifli satırlar betiğe `LayoutResX/Y` yazılarak oynatıcı çözünürlüğünden bağımsız yapılır.
//! (libass çıktısıyla karşılaştırıldı: aynı ve yarım render çözünürlüğünde IoU ≥ 0.99.)

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Params {
    pub pos: (f64, f64),
    pub frx: f64,
    pub fry: f64,
    pub frz: f64,
    pub fscx: f64,
    pub fscy: f64,
    pub fax: f64,
}

/// libass kamera uzaklığı (render pikseli).
pub const DIST_PX: f64 = 312.5;

/// Betik koordinatında kamera uzaklığı.
pub fn dist_for(play_res_y: f64, layout_res_y: f64) -> f64 {
    DIST_PX * play_res_y / layout_res_y.max(1.0)
}

/// `\an7` ile `pos`'a konmuş w×h kutunun bir noktasının (u,v) ekrandaki izdüşümü.
pub fn project(p: &Params, org: (f64, f64), dist: f64, u: f64, v: f64) -> (f64, f64) {
    // libass: eğme ölçekten önce (fax × fscx/fscy ölçekli uzayda) → x = (u + fax·v)·fscx
    let (x, y) = ((u + p.fax * v) * p.fscx / 100.0, v * p.fscy / 100.0);
    let (px, py) = (p.pos.0 + x - org.0, p.pos.1 + y - org.1);
    let (frx, fry, frz) = (p.frx.to_radians(), p.fry.to_radians(), p.frz.to_radians());
    let (sx, cx) = (-frx.sin(), frx.cos());
    let (sy, cy) = (fry.sin(), fry.cos());
    let (sz, cz) = (-frz.sin(), frz.cos());
    let x2 = px * cz - py * sz;
    let y2 = px * sz + py * cz;
    let y3 = y2 * cx;
    let z3 = y2 * sx;
    let x4 = x2 * cy - z3 * sy;
    let z4 = x2 * sy + z3 * cy;
    let k = dist / (z4 + dist);
    (org.0 + x4 * k, org.1 + y3 * k)
}

/// Kutunun dört köşesinin izdüşümü (sol üst, sağ üst, sağ alt, sol alt).
pub fn corners(p: &Params, org: (f64, f64), dist: f64, w: f64, h: f64) -> [(f64, f64); 4] {
    [project(p, org, dist, 0.0, 0.0), project(p, org, dist, w, 0.0), project(p, org, dist, w, h), project(p, org, dist, 0.0, h)]
}

fn to_vec(p: &Params) -> [f64; 8] {
    [p.pos.0, p.pos.1, p.frx, p.fry, p.frz, p.fscx, p.fscy, p.fax]
}
fn from_vec(v: &[f64; 8]) -> Params {
    Params { pos: (v[0], v[1]), frx: v[2], fry: v[3], frz: v[4], fscx: v[5], fscy: v[6], fax: v[7] }
}

/// Köşe hataları + düzenlileştirme: aşırı eğme/3B açı yerine sade çözüm tercih edilir
/// (aynı dörtgene uyan dejenere çözümler — ör. fry ≈ 90°, dev \fscx — libass'ta görünmez).
const NRES: usize = 11;
fn residual(v: &[f64; 8], org: (f64, f64), dist: f64, w: f64, h: f64, quad: &[(f64, f64); 4]) -> [f64; NRES] {
    let c = corners(&from_vec(v), org, dist, w, h);
    let mut r = [0.0; NRES];
    for i in 0..4 {
        r[2 * i] = c[i].0 - quad[i].0;
        r[2 * i + 1] = c[i].1 - quad[i].1;
    }
    r[8] = v[7] * 2.0; // fax
    r[9] = (v[2] / 60.0).powi(3) * 2.0; // frx
    r[10] = (v[3] / 60.0).powi(3) * 2.0; // fry
    r
}

/// 8×8 doğrusal sistem (Gauss eleme, kısmi pivot).
fn solve8(mut a: [[f64; 8]; 8], mut b: [f64; 8]) -> Option<[f64; 8]> {
    for c in 0..8 {
        let p = (c..8).max_by(|&i, &j| a[i][c].abs().partial_cmp(&a[j][c].abs()).unwrap())?;
        if a[p][c].abs() < 1e-14 {
            return None;
        }
        a.swap(c, p);
        b.swap(c, p);
        for r in c + 1..8 {
            let f = a[r][c] / a[c][c];
            for k in c..8 {
                a[r][k] -= f * a[c][k];
            }
            b[r] -= f * b[c];
        }
    }
    let mut x = [0.0; 8];
    for c in (0..8).rev() {
        let s: f64 = (c + 1..8).map(|k| a[c][k] * x[k]).sum();
        x[c] = (b[c] - s) / a[c][c];
    }
    Some(x)
}

/// Dörtgenin ağırlık merkezi (varsayılan `\org`).
pub fn centroid(q: &[(f64, f64); 4]) -> (f64, f64) {
    (q.iter().map(|p| p.0).sum::<f64>() / 4.0, q.iter().map(|p| p.1).sum::<f64>() / 4.0)
}

/// `quad` (sol üst, sağ üst, sağ alt, sol alt — ekran koordinatı) için w×h kutuyu oturtan değerler.
/// `dist`: betik koordinatında kamera uzaklığı (`dist_for`).
/// Dönüş: (değerler, `\org`, en büyük köşe hatası piksel). Uygun çözüm yoksa `None`.
pub fn fit(quad: &[(f64, f64); 4], w: f64, h: f64, dist: f64) -> Option<(Params, (f64, f64), f64)> {
    fit_org(quad, w, h, dist, centroid(quad))
}

/// `fit`, ama `\org` verilen noktada sabit (Aegisub perspektif aracı "\org'u koru" kipi;
/// izlenen tabelada \org kareden kareye oynamasın diye).
pub fn fit_org(quad: &[(f64, f64); 4], w: f64, h: f64, dist: f64, org: (f64, f64)) -> Option<(Params, (f64, f64), f64)> {
    if w <= 0.0 || h <= 0.0 {
        return None;
    }
    let d = |a: (f64, f64), b: (f64, f64)| ((a.0 - b.0).powi(2) + (a.1 - b.1).powi(2)).sqrt();
    let top = (quad[1].0 - quad[0].0, quad[1].1 - quad[0].1);
    let init = Params {
        pos: quad[0],
        frx: 0.0,
        fry: 0.0,
        frz: -top.1.atan2(top.0).to_degrees(),
        fscx: (d(quad[0], quad[1]) + d(quad[3], quad[2])) / 2.0 / w * 100.0,
        fscy: (d(quad[0], quad[3]) + d(quad[1], quad[2])) / 2.0 / h * 100.0,
        fax: 0.0,
    };
    // \frz başlangıcıyla pos'u, dönmüş kutunun sol üstü quad[0]'a gelecek biçimde düzelt
    let mut v = to_vec(&init);
    let mut lambda = 1e-3;
    let cost = |r: &[f64; NRES]| r.iter().map(|x| x * x).sum::<f64>();
    let mut r = residual(&v, org, dist, w, h, quad);
    let mut c = cost(&r);
    let steps = [0.01, 0.01, 1e-4, 1e-4, 1e-4, 1e-3, 1e-3, 1e-6];
    for _ in 0..500 {
        if c < 1e-12 {
            break;
        }
        // sayısal Jacobi
        let mut j = [[0.0; 8]; NRES];
        for k in 0..8 {
            let mut vp = v;
            vp[k] += steps[k];
            let rp = residual(&vp, org, dist, w, h, quad);
            for i in 0..NRES {
                j[i][k] = (rp[i] - r[i]) / steps[k];
            }
        }
        let mut jtj = [[0.0; 8]; 8];
        let mut jtr = [0.0; 8];
        for a in 0..8 {
            for b in 0..8 {
                jtj[a][b] = (0..NRES).map(|i| j[i][a] * j[i][b]).sum();
            }
            jtr[a] = -(0..NRES).map(|i| j[i][a] * r[i]).sum::<f64>();
        }
        let mut improved = false;
        for _ in 0..12 {
            let mut m = jtj;
            for a in 0..8 {
                m[a][a] += lambda * (1.0 + jtj[a][a]);
            }
            let Some(dx) = solve8(m, jtr) else {
                lambda *= 10.0;
                continue;
            };
            let mut nv = v;
            for k in 0..8 {
                nv[k] += dx[k];
            }
            // açıları makul aralıkta tut (|frx|,|fry| < 89°)
            nv[2] = nv[2].clamp(-89.0, 89.0);
            nv[3] = nv[3].clamp(-89.0, 89.0);
            let nr = residual(&nv, org, dist, w, h, quad);
            let nc = cost(&nr);
            if nc < c {
                v = nv;
                r = nr;
                c = nc;
                lambda = (lambda / 3.0).max(1e-12);
                improved = true;
                break;
            }
            lambda *= 4.0;
        }
        if !improved {
            break;
        }
    }
    let p = from_vec(&v);
    let err = corners(&p, org, dist, w, h).iter().zip(quad.iter()).map(|(a, b)| d(*a, *b)).fold(0.0, f64::max);
    (err.is_finite() && p.fscx > 0.0 && p.fscy > 0.0).then_some((p, org, err))
}

fn n(v: f64, dec: usize) -> String {
    let s = format!("{:.*}", dec, v);
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s };
    if s == "-0" { "0".into() } else { s }
}

/// Bulunan değerlerin ASS etiketleri (`\an7` dahil).
pub fn tags(p: &Params, org: (f64, f64)) -> String {
    format!(
        "\\an7\\pos({},{})\\org({},{})\\frx{}\\fry{}\\frz{}\\fscx{}\\fscy{}\\fax{}",
        n(p.pos.0, 2),
        n(p.pos.1, 2),
        n(org.0, 2),
        n(org.1, 2),
        n(p.frx, 3),
        n(p.fry, 3),
        n(p.frz, 3),
        n(p.fscx, 3),
        n(p.fscy, 3),
        n(p.fax, 5)
    )
}

/// Satırın başlangıç bloğuna perspektif etiketlerini yazar (eski konum/dönüş/ölçek etiketleri silinir).
/// Satırda `\move` varsa korunur: başlangıç noktası yeni konum olur, hareket farkı ve zamanlar
/// aynı kalır (Aegisub perspektif aracı gibi; araç `\move` başlangıcını esas alır).
pub fn apply(text: &str, p: &Params, org: (f64, f64)) -> String {
    use crate::overrides as ov;
    let mv: Option<Vec<f64>> = ov::get_initial(text, "move").and_then(|t| t.args().iter().map(|a| a.trim().parse::<f64>().ok()).collect());
    let mut out = text.to_string();
    for nm in ["pos", "move", "org", "frx", "fry", "frz", "fr", "fscx", "fscy", "fax", "fay", "an", "a"] {
        out = ov::remove_initial(&out, nm);
    }
    for t in ov::parse_block(&tags(p, org)) {
        if t.name == "pos" {
            if let Some(m) = mv.as_ref().filter(|m| m.len() == 4 || m.len() == 6) {
                let (x, y) = p.pos;
                let (dx, dy) = (m[2] - m[0], m[3] - m[1]);
                let mut a = format!("({},{},{},{}", n(x, 2), n(y, 2), n(x + dx, 2), n(y + dy, 2));
                if m.len() == 6 {
                    a += &format!(",{},{}", n(m[4], 0), n(m[5], 0));
                }
                out = ov::set_initial(&out, "move", &(a + ")"));
                continue;
            }
        }
        out = ov::set_initial(&out, &t.name, &t.arg);
    }
    out
}

/// Vektör kırpmadan dörtgen: ilk 4 nokta (m x y l x y x y x y). Sıra saat yönünde değilse
/// düzeltilir; sol üst köşe en küçük x+y olan noktadır.
pub fn quad_from_clip(drawing: &str) -> Option<[(f64, f64); 4]> {
    let pts: Vec<(f64, f64)> = crate::drawing::points(&crate::drawing::parse(drawing)).into_iter().map(|(_, _, p)| p).collect();
    if pts.len() < 4 {
        return None;
    }
    let mut q = [pts[0], pts[1], pts[2], pts[3]];
    // ekran koordinatında (y aşağı) saat yönü: alan işareti pozitif
    let area: f64 = (0..4).map(|i| q[i].0 * q[(i + 1) % 4].1 - q[(i + 1) % 4].0 * q[i].1).sum();
    if area < 0.0 {
        q.swap(1, 3);
    }
    let start = (0..4).min_by(|&a, &b| (q[a].0 + q[a].1).partial_cmp(&(q[b].0 + q[b].1)).unwrap()).unwrap();
    q.rotate_left(start);
    Some(q)
}

// ---------------------------------------------------------------- dış düzlem (Aegisub ambient plane)
//
// Aegisub perspektif aracının "dış düzlem" kipi: satırın dörtgeni (iç) daha büyük bir düzlem
// dörtgeninin (dış; ör. tabelanın tamamı ya da bina cephesi) içinde (u,v) dikdörtgeni olarak
// tutulur. Dış köşeleri sürüklemek iç dörtgeni aynı düzlemde taşır; kilitliyken dış düzlem
// yerinde kalır ve iç köşeler o düzlemde kayar. Dış düzlem satırın Extradata'sına Aegisub ile
// aynı anahtar ve biçimde yazılır ("x;y|x;y|x;y|x;y", betik koordinatı).

pub type Quad = [(f64, f64); 4];

/// Aegisub `_aegi_perspective_ambient_plane` Extradata anahtarı.
pub const PLANE_KEY: &str = "_aegi_perspective_ambient_plane";

/// Birim kareyi (0,0)(1,0)(1,1)(0,1) dörtgene götüren izdüşüm matrisi (Heckbert).
fn square_to_quad(q: &Quad) -> [f64; 9] {
    let [(x0, y0), (x1, y1), (x2, y2), (x3, y3)] = *q;
    let (dx1, dx2, dx3) = (x1 - x2, x3 - x2, x0 - x1 + x2 - x3);
    let (dy1, dy2, dy3) = (y1 - y2, y3 - y2, y0 - y1 + y2 - y3);
    let (g, h) = if dx3.abs() < 1e-12 && dy3.abs() < 1e-12 {
        (0.0, 0.0)
    } else {
        let den = dx1 * dy2 - dx2 * dy1;
        ((dx3 * dy2 - dx2 * dy3) / den, (dx1 * dy3 - dx3 * dy1) / den)
    };
    [x1 - x0 + g * x1, x3 - x0 + h * x3, x0, y1 - y0 + g * y1, y3 - y0 + h * y3, y0, g, h, 1.0]
}

fn apply_h(m: &[f64; 9], (u, v): (f64, f64)) -> (f64, f64) {
    let w = m[6] * u + m[7] * v + m[8];
    ((m[0] * u + m[1] * v + m[2]) / w, (m[3] * u + m[4] * v + m[5]) / w)
}

/// Dörtgen içi (u,v) → ekran noktası (Aegisub UVToXY).
pub fn uv_to_xy(q: &Quad, uv: (f64, f64)) -> (f64, f64) {
    apply_h(&square_to_quad(q), uv)
}

/// Ekran noktası → dörtgen içi (u,v) (Aegisub XYToUV). Dejenere dörtgende NaN.
pub fn xy_to_uv(q: &Quad, p: (f64, f64)) -> (f64, f64) {
    let m = square_to_quad(q);
    // 3×3 tersi (eşlenik matris; ölçek önemsiz)
    let inv = [
        m[4] * m[8] - m[5] * m[7],
        m[2] * m[7] - m[1] * m[8],
        m[1] * m[5] - m[2] * m[4],
        m[5] * m[6] - m[3] * m[8],
        m[0] * m[8] - m[2] * m[6],
        m[2] * m[3] - m[0] * m[5],
        m[3] * m[7] - m[4] * m[6],
        m[1] * m[6] - m[0] * m[7],
        m[0] * m[4] - m[1] * m[3],
    ];
    apply_h(&inv, p)
}

/// İki köşeden eksene hizalı dikdörtgen (sol üst, sağ üst, sağ alt, sol alt).
pub fn make_rect(a: (f64, f64), b: (f64, f64)) -> Quad {
    [(a.0, a.1), (b.0, a.1), (b.0, b.1), (a.0, b.1)]
}

/// Köşegenlerin kesişimi (Aegisub QuadMidpoint).
pub fn quad_midpoint(q: &Quad) -> (f64, f64) {
    uv_to_xy(q, (0.5, 0.5))
}

/// Dörtgen dışbükey mi (köşegenler içeride kesişir; Aegisub sürüklemede bunu ister).
pub fn is_convex(q: &Quad) -> bool {
    let cross = |a: (f64, f64), b: (f64, f64), c: (f64, f64)| (b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0);
    let s: Vec<f64> = (0..4).map(|i| cross(q[i], q[(i + 1) % 4], q[(i + 2) % 4])).collect();
    s.iter().all(|&x| x > 0.0) || s.iter().all(|&x| x < 0.0)
}

/// İç dörtgenin dış düzlemdeki (u,v) dikdörtgeni `c1`–`c2` iken dış dörtgen (Aegisub UpdateOuter).
pub fn outer_from_inner(inner: &Quad, c1: (f64, f64), c2: (f64, f64)) -> Quad {
    let (dx, dy) = (c2.0 - c1.0, c2.1 - c1.1);
    let uv = make_rect((-c1.0 / dx, -c1.1 / dy), ((1.0 - c1.0) / dx, (1.0 - c1.1) / dy));
    [uv_to_xy(inner, uv[0]), uv_to_xy(inner, uv[1]), uv_to_xy(inner, uv[2]), uv_to_xy(inner, uv[3])]
}

/// Dış dörtgen ve (u,v) dikdörtgeninden iç dörtgen (Aegisub UpdateInner).
pub fn inner_from_outer(outer: &Quad, c1: (f64, f64), c2: (f64, f64)) -> Quad {
    let uv = make_rect(c1, c2);
    [uv_to_xy(outer, uv[0]), uv_to_xy(outer, uv[1]), uv_to_xy(outer, uv[2]), uv_to_xy(outer, uv[3])]
}

/// İç dörtgenin dış düzlemdeki konumu: (c1, c2) = sol üst ve sağ alt köşelerin (u,v)'si.
pub fn plane_coords(outer: &Quad, inner: &Quad) -> Option<((f64, f64), (f64, f64))> {
    let (c1, c2) = (xy_to_uv(outer, inner[0]), xy_to_uv(outer, inner[2]));
    let ok = [c1.0, c1.1, c2.0, c2.1].iter().all(|v| v.is_finite()) && (c2.0 - c1.0).abs() > 1e-9 && (c2.1 - c1.1).abs() > 1e-9;
    ok.then_some((c1, c2))
}

/// Aegisub biçimi: "x;y|x;y|x;y|x;y" (iki ondalık).
pub fn format_plane(q: &Quad) -> String {
    q.iter().map(|p| format!("{:.2};{:.2}", p.0, p.1)).collect::<Vec<_>>().join("|")
}

pub fn parse_plane(s: &str) -> Option<Quad> {
    let pts: Vec<(f64, f64)> = s
        .split('|')
        .map(|f| {
            let (x, y) = f.split_once(';')?;
            Some((x.trim().parse().ok()?, y.trim().parse().ok()?))
        })
        .collect::<Option<_>>()?;
    let q: Quad = pts.try_into().ok()?;
    q.iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some(q)
}

/// Aegisub PERSP_ORGMODE_NOFAX: `\fax` = 0 olacak biçimde `\org` (olabildiğince dörtgen
/// merkezine yakın). Dörtgen betik koordinatında, `dist` betik koordinatında kamera uzaklığı.
/// Aegisub `InnerToText` hesabının birebir aktarımı.
pub fn nofax_org(q: &Quad, dist: f64) -> (f64, f64) {
    let sub = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0, a.1 - b.1);
    let dot = |a: (f64, f64), b: (f64, f64)| a.0 * b.0 + a.1 * b.1;
    let (q0, q1, q2, q3) = (q[0], q[1], q[2], q[3]);
    let diag = sub(q2, q0);
    let (s2, s3) = (sub(q1, q2), sub(q3, q2));
    // [s2 s3]·(z1,z3) = -diag
    let det = s2.0 * s3.1 - s3.0 * s2.1;
    let (z1, z3) = ((-diag.0 * s3.1 + s3.0 * diag.1) / det, (s2.0 * -diag.1 + diag.0 * s2.1) / det);
    let mid = quad_midpoint(q);
    let (v1, v3) = (sub(q1, q0), sub(q3, q0));
    let a = (1.0 - z1) * (1.0 - z3);
    let b = (z1 * v1.0 + z3 * v3.0 - z1 * z3 * (v1.0 + v3.0), z1 * v1.1 + z3 * v3.1 - z1 * z3 * (v1.1 + v3.1));
    let c = z1 * z3 * dot(v1, v3) + (z1 - 1.0) * (z3 - 1.0) * dist * dist;
    let mut t = sub(q0, mid);
    if a.abs() < 1e-12 {
        let bb = dot(b, b);
        if bb != 0.0 {
            let k = (c - dot(t, b)) / bb;
            t = (t.0 + b.0 * k, t.1 + b.1 * k);
        }
    } else {
        let cc = (b.0 / (2.0 * a), b.1 / (2.0 * a));
        let sqr = (dot(b, b) / (4.0 * a) - c) / a;
        if sqr <= 0.0 {
            // Aegisub burada \org'u çemberin merkezine koyar
            return cc;
        }
        let r = sqr.sqrt();
        let d = sub(t, cc);
        let l = dot(d, d).sqrt();
        t = if l == 0.0 { (cc.0 + r, cc.1) } else { (cc.0 + d.0 / l * r, cc.1 + d.1 / l * r) };
    }
    let o = sub(q0, t);
    if o.0.is_finite() && o.1.is_finite() { o } else { mid }
}

/// Düzlem ızgarası: dörtgenin düzleminde `n`×`n` hücre, kenarlardan `ext` hücre taşan çizgiler
/// (perspektifi göz kararı oturtmak için; Aegisub perspective grid). Her çizgi: (başlangıç, bitiş,
/// merkeze uzaklığa göre 0–1 solukluk).
pub fn grid_lines(q: &Quad, n: usize, ext: usize) -> Vec<((f64, f64), (f64, f64), f32)> {
    let n = n.max(1) as f64;
    let e = ext as f64;
    let (lo, hi) = (-e / n, 1.0 + e / n);
    let mut out = vec![];
    let total = (n + 2.0 * e) as i64;
    for k in 0..=total {
        let t = lo + k as f64 / n;
        let fade = 1.0 - ((t - 0.5).abs() - 0.5).max(0.0) / (e / n + 1e-9) * 0.85;
        let fade = fade.clamp(0.1, 1.0) as f32;
        // çizgileri parça parça izdüşür (ufuk çizgisinin ötesine geçmesin: w ≤ 0 olan noktalar atlanır)
        for (a, b) in [((t, lo), (t, hi)), ((lo, t), (hi, t))] {
            let m = square_to_quad(q);
            let w = |p: (f64, f64)| m[6] * p.0 + m[7] * p.1 + m[8];
            if w(a) > 1e-6 && w(b) > 1e-6 {
                out.push((apply_h(&m, a), apply_h(&m, b), fade));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn homography_roundtrip_and_plane() {
        let outer: Quad = [(100.0, 80.0), (900.0, 120.0), (860.0, 700.0), (140.0, 620.0)];
        for uv in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)] {
            let p = uv_to_xy(&outer, uv);
            let k = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)].iter().position(|x| *x == uv).unwrap();
            assert!((p.0 - outer[k].0).abs() < 1e-9 && (p.1 - outer[k].1).abs() < 1e-9);
        }
        let back = xy_to_uv(&outer, uv_to_xy(&outer, (0.3, 0.7)));
        assert!((back.0 - 0.3).abs() < 1e-9 && (back.1 - 0.7).abs() < 1e-9);
        // iç ↔ dış: iç dörtgen dış düzlemde (0.25,0.25)-(0.75,0.75)
        let (c1, c2) = ((0.25, 0.25), (0.75, 0.75));
        let inner = inner_from_outer(&outer, c1, c2);
        let o2 = outer_from_inner(&inner, c1, c2);
        for i in 0..4 {
            assert!((o2[i].0 - outer[i].0).abs() < 1e-6 && (o2[i].1 - outer[i].1).abs() < 1e-6, "{o2:?}");
        }
        let (d1, d2) = plane_coords(&outer, &inner).unwrap();
        assert!((d1.0 - 0.25).abs() < 1e-9 && (d2.1 - 0.75).abs() < 1e-9);
        // Aegisub kayıt biçimi
        let s = format_plane(&outer);
        assert_eq!(s, "100.00;80.00|900.00;120.00|860.00;700.00|140.00;620.00");
        assert_eq!(parse_plane(&s), Some(outer));
        assert_eq!(parse_plane("1;2|3;4|5;6"), None);
        assert!(is_convex(&outer));
        assert!(!is_convex(&[(0.0, 0.0), (10.0, 0.0), (0.0, 10.0), (10.0, 10.0)]));
        // eksene hizalı karede orta nokta
        assert_eq!(quad_midpoint(&make_rect((0.0, 0.0), (10.0, 20.0))), (5.0, 10.0));
    }

    #[test]
    fn nofax_org_gives_zero_fax() {
        let dist = dist_for(720.0, 720.0);
        let q: Quad = [(400.0, 200.0), (820.0, 240.0), (800.0, 420.0), (430.0, 380.0)];
        let (w, h) = (300.0, 60.0);
        let org = nofax_org(&q, dist);
        let (p, _, err) = fit_org(&q, w, h, dist, org).unwrap();
        assert!(err < 0.5, "hata {err}");
        assert!(p.fax.abs() < 0.01, "fax {} org {:?}", p.fax, org);
        // merkezli kipte genelde fax ≠ 0 (karşılaştırma: kip gerçekten fark yaratıyor)
        let (pc, _, _) = fit(&q, w, h, dist).unwrap();
        assert!(pc.fax.abs() > 0.01, "merkez fax {}", pc.fax);
    }

    #[test]
    fn grid_lines_stay_in_front_of_camera() {
        let q: Quad = [(0.0, 0.0), (100.0, 0.0), (100.0, 100.0), (0.0, 100.0)];
        let g = grid_lines(&q, 4, 2);
        assert_eq!(g.len(), 2 * 9);
        assert!(g.iter().all(|l| l.2 > 0.0 && l.2 <= 1.0));
        // orta çizgiler tam parlak, en dıştakiler soluk
        assert!(g.iter().any(|l| (l.0 .0 - 50.0).abs() < 1e-9 && l.2 == 1.0));
    }

    #[test]
    fn apply_keeps_move() {
        let p = Params { pos: (100.0, 50.0), frx: 10.0, fry: 0.0, frz: 0.0, fscx: 100.0, fscy: 100.0, fax: 0.0 };
        let out = apply("{\\move(10,20,110,40,0,500)\\c&H0000FF&}Yazı", &p, (120.0, 60.0));
        assert!(out.contains("\\move(100,50,200,70,0,500)"), "{out}");
        assert!(!out.contains("\\pos"), "{out}");
        assert!(out.contains("\\c&H0000FF&") && out.ends_with("}Yazı"), "{out}");
        let out = apply("{\\move(0,0,5,5)}A", &p, (120.0, 60.0));
        assert!(out.contains("\\move(100,50,105,55)"), "{out}");
        let out = apply("{\\pos(1,2)\\fscx50}A", &p, (120.0, 60.0));
        assert!(out.contains("\\pos(100,50)") && out.contains("\\fscx100") && !out.contains("move"), "{out}");
    }

    #[test]
    fn identity_and_known_transform_roundtrip() {
        // 2B ölçek+dönüş: tam çözülmeli
        let truth = Params { pos: (300.0, 200.0), frx: 0.0, fry: 0.0, frz: 15.0, fscx: 120.0, fscy: 80.0, fax: 0.0 };
        let org = (350.0, 230.0);
        let q = corners(&truth, org, 312.5, 200.0, 50.0);
        let (p, _, err) = fit(&q, 200.0, 50.0, 312.5).unwrap();
        assert!(err < 0.01, "hata {err}: {p:?}");
        // 3B: frx/fry'li bir dörtgen
        let truth = Params { pos: (500.0, 300.0), frx: 25.0, fry: -35.0, frz: 8.0, fscx: 140.0, fscy: 110.0, fax: 0.1 };
        let q = corners(&truth, (620.0, 340.0), 625.0, 300.0, 80.0);
        let (p, org, err) = fit(&q, 300.0, 80.0, 625.0).unwrap();
        assert!(err < 0.05, "hata {err}: {p:?}");
        let back = corners(&p, org, 625.0, 300.0, 80.0);
        for (a, b) in back.iter().zip(q.iter()) {
            assert!((a.0 - b.0).abs() < 0.05 && (a.1 - b.1).abs() < 0.05);
        }
    }

    #[test]
    fn fit_with_kept_org() {
        let truth = Params { pos: (500.0, 300.0), frx: 20.0, fry: -25.0, frz: 5.0, fscx: 130.0, fscy: 100.0, fax: 0.05 };
        let org = (700.0, 380.0);
        let q = corners(&truth, org, 625.0, 300.0, 80.0);
        let (p, o, err) = fit_org(&q, 300.0, 80.0, 625.0, org).unwrap();
        assert_eq!(o, org);
        assert!(err < 0.05, "hata {err}: {p:?}");
    }

    #[test]
    fn freehand_trapezoid() {
        // elle çizilmiş yamuk (perspektifli tabela)
        let q = [(400.0, 300.0), (800.0, 260.0), (820.0, 420.0), (390.0, 400.0)];
        let (p, _, err) = fit(&q, 400.0, 100.0, 312.5).unwrap();
        assert!(p.frx.abs() < 80.0 && p.fry.abs() < 80.0 && p.fscx < 1000.0, "{p:?}");
        assert!(err < 0.5, "hata {err}: {p:?}");
        assert!(tags(&p, centroid(&q)).starts_with("\\an7\\pos("));
    }

    #[test]
    fn dist_scales_with_layout_res() {
        assert_eq!(dist_for(720.0, 360.0), 625.0);
        assert_eq!(dist_for(1080.0, 1080.0), 312.5);
    }

    #[test]
    fn quad_from_vector_clip() {
        // saat yönünün tersi verilen ve sol üstten başlamayan
        let q = quad_from_clip("m 820 420 l 800 260 400 300 390 400").unwrap();
        assert_eq!(q, [(400.0, 300.0), (800.0, 260.0), (820.0, 420.0), (390.0, 400.0)]);
        assert!(quad_from_clip("m 0 0 l 1 1").is_none());
    }
}
