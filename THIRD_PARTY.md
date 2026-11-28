# Üçüncü taraf bileşenler

osisub'a gömülü olarak dağıtılan Lua kaynakları ve lisansları:

| Bileşen | Konum | Lisans |
|---|---|---|
| Aegisub `karaskel-auto4.lua`, `kara-templater.lua` (Niels Martin Hansen, Rodrigo Braz Monteiro) | `crates/osisub-lua/lua/karaskel.lua`, `crates/osisub-lua/lua/autoload/kara-templater.lua` | BSD 3 maddeli (dosya başlığında) |
| MoonScript 0.5.0 derleyicisi (Leaf Corcoran) | `crates/osisub-lua/lua/vendor/moonscript/` | MIT (`vendor/moonscript/LICENSE`) |
| LuLPeg (Pierre-Yves Gérardy; LPeg'in saf Lua sürümü, Roberto Ierusalimschy) | `crates/osisub-lua/lua/vendor/lulpeg.lua` | Romantic WTF Public License / MIT (dosya sonunda) |


## FFmpeg (yalnızca Windows paketi)
Windows sürüm paketi `ffmpeg/` klasöründe BtbN/FFmpeg-Builds'in GPL derlemesini (ffmpeg, ffprobe, ffplay) getirir; ayrı programlar olarak çağrılır. Lisans: GPL-3.0 (paketteki `ffmpeg/LICENSE.txt`), kaynak: https://ffmpeg.org ve https://github.com/BtbN/FFmpeg-Builds. macOS sürüm paketi (indirilebildiyse) `ffmpeg/` klasöründe statik ffmpeg (https://github.com/eugeneware/ffmpeg-static, b6.0) ve ffprobe (npm `ffprobe-static` 3.1.0) derlemelerini getirir; GPL, kaynak: https://ffmpeg.org . İnternetten indirilen imzasız ikililer için macOS ilk açılışta uyarabilir: `xattr -dr com.apple.quarantine <paket klasörü>`. osisub ffmpeg'i önce `OSISUB_FFMPEG`/`OSISUB_FFPROBE`/`OSISUB_FFPLAY`, sonra programın yanındaki `ffmpeg/` klasörü, sonra PATH'te arar.

## Tesseract OCR (harici, isteğe bağlı)
PGS/VobSub/hardsub OCR için `tesseract` komutu çağrılır (Apache-2.0). Windows gece paketinde `tesseract/` klasöründe UB Mannheim derlemesi ve tessdata_fast `eng`/`tur`/`jpn` verisi bulunur (Apache-2.0; https://github.com/UB-Mannheim/tesseract, https://github.com/tesseract-ocr/tessdata_fast). Diğer sistemlerde kullanıcı kurar (`OSISUB_TESSERACT` ile yol verilebilir; Windows'ta `Program Files\Tesseract-OCR` de aranır).

## Rust kütüphaneleri (seçme)
Ses çözme yedeği için **Symphonia** (MPL-2.0, https://github.com/pdeljanov/Symphonia) değiştirilmeden bağlanır; Excel okuma/yazma için **miniz_oxide** (MIT/Zlib/Apache-2.0). Diğer Rust bağımlılıklarının lisansları `Cargo.lock`'taki sürümlerin kaynaklarında yer alır (çoğu MIT/Apache-2.0).
