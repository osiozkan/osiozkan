# Yol haritası

Öncelik sırası yukarıdan aşağıya. Tamamlananlar `[x]`.

## Sıradaki geceler için öncelikli öneriler
1. **Kullanıcının kendi Lua betikleri** ile regresyon testi (en kritik; betikler depoya eklenmeli → `crates/osisub-lua/tests/fixtures/`). Google Drive'da `assmotion-devam-*.zip` arşivleri görüldü (1.4–2.5 MB; bağlama çekilemedi) — kullanıcı betikleri depoya koyarsa doğrudan test edilir. gerçek ASSFoundation / Aegisub-Motion ile uçtan uca deneme.
2. **Gerçek makinede doğrulama:** ses aygıtı (F5, tuşla zamanlama gecikmesi), Windows paketi (gömülü ffmpeg ile video/ses), macOS'ta GUI. Gece paketleri artık her gece Actions'ta (Release).
3. Video araçları, VobSub OCR ve `SubInspector` karşılığı tamam.
4. Paketler: Windows'a whisper-cli + Tesseract; macOS paketine ffmpeg 6.0 + ffprobe 4.4 0.7.0'da eklendi (ffmpeg-static/ffprobe-static; GitHub macOS runner'ında çalıştırılarak doğrulandı).
5. libmpv ile donanım hızlandırmalı oynatma.
6. Karaoke: furigana tamam (okunuş romajiden otomatik: kanji zamanlayıcı); romaji satırı olmayan şarkılar için kanji okunuş sözlüğü düşünülebilir.

## Subtitle Edit eşdeğerliği (2026-11-27 denetimi)
- [x] Yazım: Tümünü değiştir / Her zaman kullan / elle düzeltme
- [x] Kopyala-yapıştır çeviri; yerel YZ (OpenAI uyumlu: Ollama, LM Studio) MT sağlayıcısı
- [x] Yinelenen sözcükler (QC notu), sözcük taşı (komşu satırlar), sessizliğe atla, çok noktalı senkron, özel QC kuralları
- [x] Belirme efekti (daktilo/sözcük/solma — tek satır), arka plan kutusu (libass sınırları), özel metin biçimiyle dışa aktarma
- [x] YZ ile çeviri gözden geçirme (SE AiReview: cümle birimleri, bağlam satırları, yalnız değişen satırlar JSON, tek tek kabul/ret)
- [x] Numaralı kısayollar: konuşan 1–10, stil 1–10, sarmala 1–8 (öncesi/sonrası etiket), renk 1–8; konuşan seçici (satır sayılarıyla)
- [x] Başka altyazıyla nokta senkronu (çok noktalı senkronda hedef = referans altyazının satırı)
- [x] Tuşa bas/bırak ile zamanlama (F8) (oynatırken bas = başlangıç, bırak = bitiş, sonraki satır)
- [x] CSV/TSV içe aktarma (sütun eşleme: başlangıç/bitiş/metin/konuşan/stil, başlık satırı, ayraç); Excel .xlsx aç/kaydet (0.12.0; bağımlılıksız okuyucu, zaman biçimli hücreler, terim sözlüğü)

## Aegisub eşdeğerliği (2026-11-23 komut denetimi)
- [x] Kare komutları: split before/after, snap to scene, shift to frame, start/length ±10 ms, lead in/out, boundary/large frame steps, select visible, insert at video time, grid move up/down, video jump start/end
- [x] Videoya hizala (time/align), ızgara katlamaları (grid/fold/*; `_aegi_folddata`), Replace Next + F3, split preserve, clear text, revert / insert original, `\2c` düğmesi
- [x] Betik özellikleri iletişim kutusu + çözünürlük uyuşmazlığı sorusu, stil katalogları (.sty) + stil sırası, sort selected / text with tags
- [x] Kare PNG kaydet/kopyala, ses klibi WAV, spektrum 0–11 kHz, perspektif `\move` + keep `\org`, vektör kırpma nokta ekle / yeni şekil, kırpma tüm seçime
- [x] Lua `aegisub.gui.*`, `set_status_text`, `project_properties` tam alanlar
- [x] Karaoke kipi (0.11.0): dalga formunda hece seçimi, `time/next|prev` heceden heceye, başlangıç/uzunluk ±10 ms ve `/shift` seçili heceye (AudioTimingControllerKaraoke birebir)
- [x] Perspektif: `\org` "no \fax" kipi, dış düzlem (outer/lock outer; Extradata `_aegi_perspective_ambient_plane`), düzlem ızgarası (0.12.0)
- [x] Vektör kırpma serbest çizim (0.10.0), Ctrl+tık çizgi ↔ eğri (0.11.0)
- [x] Video yakınlaştırma ön ayarları (50/100/200 %), altyazıyı saydam arka planla kare olarak kaydet (`video/frame/save/subs`) (0.10.0)
- [x] Ctrl+←/→ (satır sınırı) varsayılan tuşu (0.11.0): metin kutusu odaktayken ok/Home/End tuşlu kısayollar tetiklenmez

## 0.12.0 (2026-11-28)
- [x] Çalışma düzenleri (Çeviri / Zamanlama / Tipografi / Kalite kontrol), başlangıç ekranında seçim
- [x] Önceki bölümden yeni bölüm (GUI + CLI `new-episode`)
- [x] Karaoke hece sınırı anahtar kareye/playhead'e yapışır
- [x] Bağımsız veri kaybı incelemesi (10 bulgu; 9'u düzeltildi — bkz. DEVLOG)
- [ ] MarginT/MarginB ayrı değerleri (V4++) kayıtta MarginV'ye iner (Aegisub da öyle; bilinçli bırakıldı)
- [ ] SRT'de düz ters bölü (`C:\new`) ASS'te `\n` olur (ASS'te kaçışı yok)

## Çekirdek
- [x] ASS/SSA oku-yaz, bilinmeyen bölümleri koru, CRLF algıla, UTF-8/16/Windows-1254
- [x] SRT/VTT oku-yaz, temel HTML etiketi ↔ ASS dönüşümü
- [x] QC: çakışma, süre, okuma hızı, satır uzunluğu, bilinmeyen stil, boşluk
- [x] "Yayına hazır mı?" kontrol listesi (Araçlar menüsü, komut paleti): başlık / zamanlama / metin / çevrilmemiş / etiket / notlar / ad-çeviri tutarlılığı / yazım — TAMAM ya da sorun sayısı, Göster ile Kalite sekmesinde süzülmüş
- [x] QC video süresi: video bittikten sonra başlayan / bitimden >1 sn sonra biten satırlar (video açıkken; CLI `check --video`)
- [x] QC kural profilleri: Netflix (yetişkin/çocuk), Fansub, TV yayını (EBU), varsayılan — Kalite sekmesi açılır listesi, CLI `check --profile`
- [x] QC raporu (HTML, tek dosya; Kalite sekmesi → Raporu kaydet, CLI `check --report`): başlık + kategoriye göre satır sorunları, açık/koyu tema
- [x] QC betik başlığı: PlayRes yok/en-boy oranı videoyla uyuşmuyor, ScaledBorderAndShadow, YCbCr Matrix (HD video + TV.601), yinelenen stil adı; tek tıkla düzeltme (Kalite sekmesi), CLI check
- [x] QC kare denetimleri (video açıkken): sahne değişimine ≤3 kare yakın başlangıç/bitiş (sahne taşması), aynı stilde 1-2 karelik boşluk (titreme); CLI `check --video`
- [x] QC anime uyumu: tipografi (\pos/\move/\clip/\org/çizim), karaoke (\k) ve fx satırları okuma hızı/uzunluk/süre/çakışma uyarısı almaz; çakışma artık stil+katman başına ZAMAN sırasıyla (dosya sırası değil) denetlenir
- [x] Subtitle Edit toplu işlemleri (core::batch; Zamanlama → Toplu satır işlemleri…, CLI `fix --merge-same/--merge-short/--recalc`): aynı metinli ardışık satırları birleştir, kısa satırları birleştir, süreleri okuma hızına göre yeniden hesapla (yalnızca uzat, sonraki satıra boşluk)
- [x] Toplu araçlar: kaydır, doğrusal senkron, fps dönüşümü, kareye oturt, sırala, yinelenen/boş sil, çakışma düzelt, Türkçe harf
- [x] Override etiketi ayrıştırıcı/yazıcı (gidiş-dönüş güvenli), başlangıç bloğu get/set, temizleyici
- [x] Harf dönüştür (core::casing; Düzen menüsü, kısayol komutları): BÜYÜK/küçük/Başlık/Cümle — Türkçe i/İ ı/I, etiketler/\N/çizimler korunur
- [x] Sık hataları düzelt (core::fixes): bozuk Türkçe karakter onarımı, boşluk/noktalama, diyalog çizgisi, cümle başı büyük harf (i/İ), işitme engelli notları, süre/boşluk
- [x] Ekran genişliği denetimi (gerçek yazı tipiyle; osisub_lua::fonts::width_issues): PlayResX − kenar boşluklarını aşan satırlar (oynatıcı fazladan satıra kırar / WrapStyle 2'de taşar); GUI'de belge durunca arka planda otomatik (<5000 satır), CLI `check --width`
- [x] Türkçe yaygın yazım hataları (core::trfix; Sık hataları düzelt, CLI `fixes --tr`, Kalite sekmesinde not): herşey/birşey/hiçbirşey, yada, şuan, malesef, herkez, yanlız, yalnış, orjinal, deyil… ve bitişik kişi ekli soru eki (gelecekmisin → gelecek misin); konuşma dili biçimlerine ve ek olabilecek -mi'ye dokunmaz
- [x] Çeviri tutarlılığı (core::consistency; referans yüklüyken Kalite notu, CLI `check --ref`): referansta aynı (≥3 sözcük) satırların farklı çevirileri — azınlıktakiler en sık çeviriyle birlikte gösterilir
- [x] Ad tutarlılığı denetimi (core::names; Kalite sekmesinde not, CLI `check`): sık geçen özel adın tek tük bir harf farklı yazımları (Hinata ×40 ↔ Hinta ×1); Türkçe ek (Hinata'ya) ve saygı eki (Hinata-kun) ayrılır; küçük harfle de geçen sıradan sözcükler ve eş sıklıktaki farklı adlar uyarılmaz
- [x] Çevrilmemiş satır denetimi (core::untranslated; Kalite sekmesi, CLI `check --ref`): referansla aynı metin, Japonca kalmış, Türkçe belgede İngilizce kalmış satır (tipografi/karaoke hariç)
- [x] Gereksiz etiketleri sil (core::tagclean; Kalite sekmesi, CLI `fixes --redundant`; Aegisub Clean Tags): blok içinde ezilen ve önceki değeri tekrarlayan etiketler; \\t/\\r/ilk-geçerli etiketler/karaoke/notlar korunur
- [x] Etiket onarımı ve "Notları sil" (Kalite sekmesi, CLI `fixes --tags --notes`)
- [x] Etiket denetimi (core::taglint, QC'de "Etiket"/"Notlar" süzgeci, ızgarada kırmızı altçizgi): eşleşmeyen { }, bilinmeyen/yazım hatalı etiket (\blurr, \fsc100), geçersiz renk/saydamlık, \pos/\move/\fad/\fade/\clip argüman sayısı, satır süresini aşan \fad, satır bittikten sonra başlayan \t/\move, ters zamanlar, \t ile canlandırılamayan etiketler, iç içe \t, birden fazla \pos, bilinmeyen \r stili, karaoke hece toplamı ≠ satır süresi, metinde unutulmuş {not}
- [x] Etiket uygula (HYDRA benzeri; core::tagapply, Araçlar → Etiket uygula / yeniden hesapla): başlangıç bloğu, tüm bloklar, `\t(t1,t2,ivme)`, harf harf degrade (boşluk/\N atlanır, ara etiketler korunur), satırlar boyunca degrade; renk seçici; eşanlamlılar (\c=\1c, \fr=\frz)
- [x] Yeniden hesapla (Recalculator): sayısal etiketleri topla/çarp — satır içi bloklar ve `\t` içleri dahil, \pos/\move/\org için x/y ayrı, etiket yoksa stil değerinden
- [x] Etiketler sekmesi (etiket denetçisi): etkin satırın her bloğu/etiketi ayrı satırda; sayılar sürüklenir, renkler seçiciyle, `\t` için t1/t2/ivme + iç etiketler; etiket sil/ekle; ardışık değişiklikler tek geri-al adımı
- [x] Ekler: [Fonts]/[Graphics] gömme/çıkarma/silme (core::attach, ASS UUencode), "Kullanılan yazı tiplerini göm" (Araçlar → Ekler); ayrıştırıcı "[..]" gibi görünen veri satırlarını bölüm sanmıyor
- [x] ASS Extradata yapılandırılmış erişim (core::extradata; Lua `line.extra` okunur/yazılır, `{=id}` ön eki ayrıştırılır, dosya birleştirmede kimlikler yeniden eşlenir, panoya kimlik yazılmaz)
- [x] Biçimler: LRC (gelişmiş sözcük zamanlı → \kf), MicroDVD, SBV, TTML/DFXP okuma+yazma; TXT/CSV yazma; CLI toplu dönüştürme
- [x] Biçimler: SAMI (.smi okuma/yazma, çok dilli dosyada ilk sınıf), SubViewer 2 (.sub okuma; MicroDVD ile otomatik ayrım)
- [x] Biçimler: EBU STL (ikili, ISO 6937 Türkçe karakterler, uzantı blokları, program başlangıç zaman kodu), iTT (kare zaman kodu), TTML ailesi tam okuyucu (Netflix DFXP tickRate/frameRate, EBU-TT `tt:` ön eki, `dur`, span/stil italik-kalın, üst bölge → `\an8`); SRT/VTT'de `{\an8}` konum korunur (VTT `line:0`)
- [x] PGS (Blu-ray) OCR: yerleşik PGS çözücü (core::pgs: PCS/PDS/ODS/RLE, çoklu nesne, üst konum → \an8) + Tesseract komut satırı (toplu tek süreç; harici, paketlenmez); `.sup` ya da MKV/M2TS izinden; GUI Dosya → Video ile → Resim altyazısını metne çevir (yeni belge ya da referans), CLI `ocr`; gerçek tesseract ile uçtan uca testli
- [x] Bölümler (chapters): "chapter" efektli satırlar → Matroska XML / OGM / MKV'ye gömme; içe aktarma (dosya ya da MKV)
- [x] Sesten altyazı: whisper.cpp (GUI + CLI `transcribe`; sahte ikiliyle testli — gerçek modelle doğrulanmadı, model indirme bu ortamda engelli)
- [x] Saygı ekleri penceresi: ad başına kullanım, tutarsızlık vurgusu, toplu kaldırma
- [x] Toplu (sezon) kalite raporu: tek HTML, özet tablo (GUI toplu dosya penceresi + CLI `qc-report`)
- [x] Ekran çakışması denetimi: konumlu tabela ↔ diyalog, libass ile çizerek (GUI Kalite + CLI `check --collide`)
- [x] OCR hatalarını düzelt (core::ocrfix; Araçlar menüsü, CLI `ocr-fix`; Subtitle Edit OCR fix engine): sözlükte olmayan sözcüklerde rn↔m, l↔I, 0↔O, vv→w, cl→d… (zayıf n↔u/c↔e yalnız 6+ harfte), olağan harf düzeni şartı, tam sözcük önce (l'm → I'm), Türkçe ek korunur; gerçek en_US Hunspell ile doğrulandı
- [x] Gömülü (hardsub) altyazı OCR (core::hardsub + media::hardsub; Dosya → Video ile, komut paleti, CLI `hardsub`): ffmpeg alt/üst bölgeyi 5 kare/sn gri akıtır; parlak bileşenlerden çevresi koyu kenarla çevrili ve harf boyutlu olanlar metin (beyaz zemin, sahne çizgileri, harf iç boşlukları elenir); hücre imzası farkıyla satır sınırları (akış halinde, satır başına bir kare bellekte); gri tonlu 2× görüntü → Tesseract; aynı metinli bitişik satırlar birleşir, OCR gürültüsü temizlenir; referans olarak yüklenebilir. libass ile yakılmış testsrc2 ve sarı/kalın/gölgeli/fade metinli fraktal videoda uçtan uca testli (zaman ±250 ms, metin ≥ %90)
- [x] VobSub (DVD .idx/.sub ve MKV izi) OCR — yerleşik çözücü, ffmpeg dvdsub ile çapraz doğrulandı
- [x] Zamanlama: videodan anahtar kareler, kareye/anahtar kareye yapışma, son-işleyici (lead-in/out, bitişik satır, anahtar kare)
- [x] Timecode dosyaları v1/v2 (VFR, `core::vfr`): Video menüsünden aç/kaydet/kapat; kare adımı, kareye yapışma, `aegisub.frame_from_ms/ms_from_frame`, "Kareye oturt", CLI `--timecodes`
- [x] Kare doğruluğu: Aegisub START/END anlambilimi (iki kare arasının ortası) — F6/F7, kareye yapışma, anahtar kare yapışması, "Kareye oturt", son-işleyici ve Lua `frame_from_ms/ms_from_frame` santisaniye yuvarlamasına dayanıklı (eskiden 23.976'da bazı satırlar bir kare geç başlıyordu); önizleme playhead'deki kareyi gösterir
- [x] VFR: videodan otomatik algılama (ffprobe paket PTS; ms yuvarlaması toleranslı), videoda "kare N VFR" göstergesi; elle yüklenen timecode önceliklidir
- [x] Matroska timestamp v4 dosyaları (sırasız satırlar sıralanır)
- [x] Video ile (osisub-media::mux; Dosya → Video ile, CLI `tracks/extract/mux/burn`): gömülü altyazı izlerini listele/aç/kaydet (ASS kayıpsız), ekli yazı tiplerini çıkar, MKV'ye göm (dil/başlık/varsayılan, mevcut izler korunur, kullanılan yazı tipleri eklenir), videoya yak (x264, ilerleme + iptal, gömülü yazı tipleri fontsdir ile)
- [x] Resim tabanlı altyazı OCR: PGS (bkz. Biçimler); VobSub henüz yok
- [x] Referans altyazı (zamana göre eşleşen satırlar editörde gösterilir)
- [x] Toplu dosya işlemleri (core::filebatch; Dosya menüsü; Subtitle Edit Batch convert): çok dosya/klasör → biçim dönüştür, kaydır, sık hatalar, yorumları sil, yeniden örnekle; çıktı klasörü/son ek, üzerine yazma koruması, arka planda günlüklü
- [x] Düz metin içe aktar (core::textimport; Dosya menüsü, komut paleti, CLI `import-text`; Subtitle Edit Import plain text): satır ya da boş satırlı blok; "Ad: replik" → Konuşan; `#`/`//` yorum; zamanlanmış satırlara sırayla yerleştir (yorum/tabela/karaoke atlanır, baştaki etiket korunur) ya da okuma hızıyla yeni satırlar (xdotool ile doğrulandı)
- [x] Dosyayı böl (core::filesplit; Dosya menüsü, komut paleti, CLI `split`; Subtitle Edit Split): kesme zamanlarında ya da eşit satır sayısıyla, isteğe bağlı zaman sıfırlama; başlık/stiller/ekler her parçada, kullanılmayan Extradata temizlenir, üzerine yazmaz
- [x] Dosya birleştirme (core::merge; Dosya → Başka dosyayı birleştir…, CLI `merge`): stil çakışmasında "Ad (2)" + `\r` başvuruları, farklı çözünürlükte otomatik yeniden örnekleme, zaman kaydırma (OP/ED), gömülü yazı tipleri; toplu işlemlerden sonra etkin satır/seçim içeriğe göre korunur
- [x] Yazı tipi denetimi (kullanılan/eksik yazı tipleri, dosyaları klasöre topla)
- [x] Eksik glif denetimi: yazı tipinde bulunmayan kullanılan karakterler (Türkçe ğ ş İ ı, Japonca…) yazı tipi + stil başına; tıklayınca ilk satıra git; CLI `fonts` raporlar ve hata koduyla çıkar
- [x] Yazım denetimi: Hunspell uyumlu (spellbook), tr_TR indir/seç, öneriler, yoksay, kullanıcı sözlüğü; `FLAG num` bayrak-0 uyumluluğu (LibreOffice tr_TR ile doğrulandı, ~1 sn yükleme)
- [x] Çeviri sekmesi (büyük referans, Enter = kaydet+sonraki, sonraki boş satır), referans sütunu, uzun satır bölme
- [x] Terim sözlüğü denetimi (kaynak = hedef; ekli biçimler kabul; Çeviri sekmesinde satır uyarısı + toplu denetim)
- [x] Noktadan senkron, FPS dönüştürme, kare cinsinden kaydırma, anahtar kare dosyası, Aegisub proje bilgisi (Video File/Active Line), kodlama seçimi/tespiti
- [x] Çeviri belleği (TM): Çeviri sekmesinde bulanık öneriler (%60+, "Kullan"), Enter ile öğrenme, Araçlar → Çeviri belleği (belgeden ekle, TSV içe/dışa aktar); `<veri>/tm.tsv`
- [x] Makine çevirisi bağlayıcıları (osisub-media::mt; Araçlar → Makine çevirisi): DeepL, Google v2, LibreTranslate, Claude (claude-opus-5-5, yapılandırılmış JSON çıktı, effort low, sunucu tarafı fallback); etiketler korunur, referans altyazı kaynak olarak kullanılır; istek/yanıt çevrimdışı testli. CANLI DENENMEDİ (anahtar yok)
- [x] Çeviri sekmesinde "Makine çevirisi" düğmesi (etkin satır)
- [x] Yazım: editörde canlı hatalı sözcük vurgusu (kırmızı altçizgi), etiket/\N renklendirme
- [x] Yazım: ızgarada hata göstergesi (satır numarası kırmızı; sürüm başına önbellekli)
- [x] Yazım: anime uyumu — Japonca saygı ekleri (`Hinata-kun` → gövde denetlenir), sık Japonca sözcükler (senpai, itadakimasu, onii-chan…) hata sayılmaz; tireli bileşiklerde her parça denetlenir
- [x] Yazım: çok dilli — ek sözlük (Yazım sekmesi: seç / en_US indir / kaldır; ayarlarda kalıcı); sözcük herhangi bir sözlükte varsa doğru, öneriler birleşik (gerçek en_US ile testli: `OSISUB_EN_DICT`)
- [x] Karaoke hece modeli (core::karaoke) + GUI sekmesi: böl (|), birleştir, sürükle, ölçekle, harfe göre dağıt
- [x] Karaoke kipi dalga formunda: hece sınırları ve metinleri etkin satırda gösterilir, sınırlar sürüklenerek ayarlanır (toplam süre korunur)
- [x] Karaoke: oynatırken Boşluk ile tuşla zamanlama (gecikme ayarlı; çekirdek `apply_taps` testli)
- [x] Karaoke: otomatik Japonca hece (mora) ayırma — romaji (ki|t|to, shi|n|ji, kyo|u) ve kana (きょ|う, っ ayrı); şablonlayıcı: gerçek kara-templater yerleşik
- [x] Kanji zamanlayıcı (Aegisub Kanji Timer; core::kanjitimer, Araçlar menüsü): romaji `\k` satırının süreleri aynı zamandaki kanji/kana satırına; kana okunuştan (Hepburn/Kunrei, edatlar を/は/へ, っ, ー, küçük kana), kanji dizileri sonraki kanaya kadar otomatik gruplanır; gruplar `ki+mi|no` / `君|の` olarak düzenlenebilir; Uygula ve sonraki
- [x] Karaoke: heceleri sese oturt (spektral akı onset + dinamik programlama)
- [x] Karaoke: tuşla zamanlama gecikmesini sesle otomatik kalibre et (dokunuş ↔ onset ortancası)
- [x] Kanji zamanlayıcıda "Furigana okunuşu ekle": kanji gruplarının okunuşu eşlenen romaji hecelerinden hiragana (`kanjitimer::romaji_to_hiragana`: Hepburn/Kunrei, っ, ん, ō)
- [x] Karaoke: seçili satırların hece türünü toplu değiştir (`\\k`/`\\kf`/`\\ko`; karaoke::set_kind)
- [x] Karaoke: furigana düzeni (core::furigana + fonts::apply_furigana; Araçlar menüsü, komut paleti, CLI `furigana`): `漢字|かんじ` heceleri → okunuşsuz ana satır + hece ortasına `\an2\pos` okunuş satırları (`<stil>-furigana`, %50), hecesiyle vurgulanır; her hizalama/\pos; kaynak `karaoke` yorumu, yeniden çalıştırınca yenilenir; libass render'ıyla görsel doğrulandı

## Lua (Automation 4)
- [x] subs nesnesi, register_macro/filter, dialog.display, re, unicode, lfs, karaskel, utils
- [x] Gerçek yazı tipi ölçüleri (`text_extents`: ttf-parser, GDI/VSFilter uyumlu hücre yüksekliği)
- [x] Yazı tipi dizini önbelleği (`<veri>/font-index-v2.tsv`; aile adları asıl yazılışla; yalnızca değişen dosyalar yeniden okunur, `OSISUB_NO_FONT_CACHE=1` kapatır)
- [x] `kara-templater.lua` yerleşik ve gerçek Aegisub `karaskel-auto4.lua` ile testli
- [x] MoonScript (`.moon`) betikleri, include klasörlerinden `require`
- [ ] Aegisub'ın diğer gelen betiklerinin (strip-tags, select-overlaps, auto-leadin…) otomatik testi — bu gece indirilen betikleri çalıştırmak otomatik mod güvenlik denetimince engellendi; betikler depoya kullanıcı onayıyla eklenmeli
- [x] DependencyControl uyumluluk katmanı (requireModules, registerMacro(s), ConfigHandler, Logger, sürüm denetimi; güncelleme yapmaz) + yedek `json` modülü; Aegisub'ın automation/include ve autoload klasörleri otomatik; `/` ile iç içe makro menüleri
- [x] ffi DLL karşılıkları: `BM.BadMutex`, `PT.PreciseTimer` (yerleşik, DepCtrl sürümlü)
- [x] `SubInspector.Inspector` karşılığı (libass satır sınırları, gerçek saydamlıkla; ms hassasiyetinde)
- [ ] Gerçek ASSFoundation / Aegisub-Motion ile uçtan uca doğrulama (modüller depoda yok)
- [x] Yerleşik dışa aktarım süzgeçleri (core::exportfilters; Dışa aktar penceresi, CLI `export`): yorumları ve kullanılmayan stilleri sil (`\\r` başvuruları korunur), Script Info'yu temizle (proje çöpü dahil), tanımsız stilleri Default yap, notları sil, gereksiz etiketleri sil; Lua süzgeçlerinden sonra çalışır
- [x] Dışa aktarım filtreleri (register_filter): Dosya → Dışa aktar (öncelik sırası, belge değişmez); CLI: `osisub run girdi builtin:kara-templater.lua "Karaoke template" çıktı`
- [x] `aegisub.frame_from_ms/ms_from_frame/video_size/get_audio_selection/project_properties` GUI'den (video+etkin satır)
- [x] `aegisub.get_frame` (arch1t3cht API: width/height/getPixel/getPixelFormatted; altyazılı kare)
- [x] Lua konsolu (Otomasyon sekmesi): tek seferlik kod açık belgede makro olarak çalışır (subs/sel/active, Aegisub API + `require "osisub"`, Ctrl+Enter, geri alınabilir); xdotool ile doğrulandı
- [x] osisub'a özgü Lua API (`require "osisub"`): tags.clean/lint/strip_notes/visible, text.upper/lower/title/sentence (Türkçe), balance/unbreak/tr_fix, furigana, romaji_to_kana, time; compat.lua'da testli
- [x] Betikleri yeniden yükle (motoru sıfırlar); 2026-11-21: betik/include/autoload dosyası kaydedilince otomatik (arka plan izleyici, boştayken çizim yok)
- [x] Betik hata penceresi: hata iletisi + hatalı kaynak satırı (±3), yığın izi, kopyala (Windows yollarındaki boşluklar dahil)
- [x] MoonScript hatalarında .moon satırına eşleme (yükleme ve çalıştırma hataları; hata penceresi .moon kaynağını gösterir)
- [ ] Kullanıcının Lua betikleriyle regresyon test paketi (kullanıcıdan betikler istenmeli)

## Arayüz (GUI)
- [x] Çerçeve: egui/eframe 0.37 (osisub-gui). Başsız ekran görüntüsü: `xvfb-run osisub-gui dosya --screenshot out.png`
- [x] İskelet: menü, ızgara (sanal kaydırma), düzenleme paneli, stil/kalite/otomasyon/bilgi sekmeleri, Lua diyalog köprüsü, geri al/yinele
- [x] Izgara sütunları: Katman, Efekt, Kenar boşlukları (Görünüm → Izgara sütunları; kalıcı); yorum satırlarında KSS gösterilmez
- [x] Pencere boyutu/konumu ve ızgara sütun genişlikleri kalıcı (`<veri>/ui-state.ron`; test kipinde kapalı)
- [x] Izgara: sütun sırası ve göster/gizle (Görünüm → Izgara sütunları; Yukarı/Aşağı, varsayılana dön); yeni "Uz." sütunu (en uzun satır, sınırı aşan kırmızı)
- [x] Düzenleme kutusu araç çubuğu (Aegisub gibi): Kalın/İtalik/Altı/Üstü çizili (seçimi sarar, imleçte çevirir, stil varsayılanını bilir), birincil/kenar/gölge rengi (seçimde önceki renk geri yüklenir), \N; ardışık düğmeler aynı seçime uygulanır; etiket renklendirme, KSS sayacı, stil seçici
- [x] Video önizleme: ffmpeg + libass ile gerçek ASS render'ı (kare başına süreç; yavaş ama doğru)
- [x] Ses dalga formu: kaydır/yakınlaştır, satır bölgeleri, başlangıç/bitiş sürükle (kareye yapışmalı), sağ tık = bitiş, Shift+tık = başlangıç
- [x] Oynatma sırasında akış (kalıcı ffmpeg boru hattı) — önceki geceden; kare önbelleği + 6 karelik ön-yükleme (ileri kare adımı anında)
- [x] Geri kare adımı için ön-yükleme (istenen karenin 3 öncesi + 5 sonrası tek ffmpeg çağrısında)
- [x] Anamorfik videoda PlayRes en-boy QC'si görüntü oranını da kabul eder
- [x] Anamorfik video (SAR ≠ 1, ör. DVD 720×480 → 16:9) doğru en-boy oranıyla gösterilir; Video → En-boy oranı (Otomatik/4:3/16:9/1.85/2.35; Aegisub Override AR)
- [x] Videoyu ayrı pencerede göster (Video menüsü; çift monitör, Aegisub "Detach video"); video araçları ayrı pencerede de çalışır
- [x] Sahte video (Aegisub dummy video; Video → Sahte video aç…, komut paleti): kare hızı/süre/çözünürlük/renk/damalı; Aegisub projelerindeki `?dummy:` otomatik açılır ve kayıtta korunur; ffmpeg ile bir kez üretilip önbelleğe alınır (core::dummy)
- [ ] libmpv ile donanım hızlandırmalı oynatma
- [x] Spektrogram görünümü (rustfft), anahtar kare işaretleri, video+ses satır oynatma (F5; ses harici ffplay)
- [x] Uygulama içi ses oynatma (cpal 0.18 + ffmpeg PCM; ses saati playhead/video/tuşla zamanlamayı sürer; aygıt yoksa ffplay'e düşer). HENÜZ GERÇEK AYGITTA TEST EDİLMEDİ (kum havuzunda ses aygıtı yok); mantık sahte çıkışla testli
- [x] Playhead'den sürekli oynatma (Shift+F5, Video menüsü, kısayol komutu)
- [x] Oynatma hızı (0.25–2x, perde korunur; ffmpeg atempo) ve ses seviyesi (Video menüsü, kalıcı); ses saati hızla ölçekli
- [x] Basılı tutarak oynat (komut `hold_play`, varsayılan Ctrl+Boşluk; playhead'den çalar, bırakınca durur ve playhead orada kalır; xdotool ile doğrulandı)
- [x] ffmpeg olmadan ses (0.12.0; symphonia: MKV/MP4/OGG/WAV içinde AAC, FLAC, Vorbis, MP3, ALAC, PCM — dalga formu, konuşma algılama, zamanlama; Opus ve video için ffmpeg gerekir; ffmpeg çözümüyle karşılaştırmalı test MEDIA_TEST=1)
- [x] OP/ED yerleştir (Dosya menüsü, komut paleti, CLI `song`): önceki bölüme göre zamanlanmış şarkı dosyası, eski bölümün sesi yeni bölümün sesinde FFT çapraz-ilintiyle bulunarak yerleştirilir (osisub-media::resync::locate; gerçek ffmpeg sesiyle uçtan uca testli: kayma birebir, eşleşme %100) ya da playhead'e; stiller/yazı tipleri birleştirilir, eklenen satırlar seçilir, düşük eşleşmede uyarı
- [x] Sesle yeniden zamanlama (TV → BD; osisub-media::resync, Zamanlama menüsü, CLI `resync`): satır grupları eski seste → yeni seste FFT çapraz-ilinti; eklenen/çıkarılan sahne ve gecikme; güvensiz eşleşmede önceki kayma (günlükte raporlanır)
- [x] Konuşmaya yapıştır (Zamanlama → Sesten satır oluştur penceresi): başlangıç/bitiş ±250 ms içindeki konuşma sınırına
- [x] Ses zamanlama kısayolları (Aegisub varsayılanları S/H/Q/W/E/D/Z/X; Aegisub hotkey.json eşlemesi; yeniden atanabilir)
- [x] Stil önizlemesi (libass, Türkçe örnek metin, düzenlenebilir)
- [x] Stil düzenleyicide yazı tipi seçici: kurulu aileler (asıl yazılışla, biçem varyantları gizli) yazarak süzülür; kurulu olmayan yazı tipi uyarısı
- [x] Stil yöneticisi: yeniden adlandırma `\r` başvurularını da günceller; "Kullanılmayanları sil"
- [x] Renk seçici iyileştirmeleri (color_ui; düzenleme kutusu, Etiketler sekmesi, stil yöneticisi): videodan pipet (altyazısız kare, 3×3 ortalama, Esc iptal), sağ tık menüsü: `#RRGGBB` / `rgb()` / ASS girişi, ASS/HTML kopyala, son 16 renk; stilde ayrı saydamlık (α) alanı
- [x] Konum aracı: videoda \pos sürükle (varsayılan konum stil/hizalamadan türetilir)
- [x] Video araçları: \pos, \clip (dikdörtgen, köşe tutamaçları), \frz (Shift=15°), \fscx/\fscy
- [x] Video araçları: \move (başlangıç/bitiş tutamaçları, ikisini birlikte taşıma, sağ tık = \pos)
- [x] Video araçları: \org sürükleme (döndürme aracında beyaz nokta)
- [x] Video araçları: vektör \clip/\iclip (core::drawing: m/l/b korunur, ölçek parametresi; tıkla = nokta ekle, sürükle, sağ tık = sil)
- [x] Video önizlemede yakınlaştırma (1600%e kadar, imleç etrafında) ve kaydırma; araçlar yakınlaştırılmış görüntüde doğru çalışır
- [x] Video araçları: 3B döndürme \frx/\fry (yatay/dikey sürükle, Shift = 15°)
- [x] Hareket izleme verisi uygulama (core::motion; Araçlar → Hareket izleme verisi uygula…, CLI `motion`): Mocha/AE Transform Data → kare kare \pos/\fscx/\fscy/\frz (+\bord/\shad/\blur), kaynak çözünürlük ölçeklemesi, \t/\fad kaydırma, \move → \pos; VFR uyumlu
- [x] Hareket izleme: \clip/\iclip izleme (dikdörtgen; dönüşte vektöre çevrilir; vektör kırpma ölçek parametresiyle)
- [x] Hareket izleme: köşe pini (Mocha "CC Power Pin" / AE "Corner Pin" verisi; core::motion::apply_corner_pin): satır kutusu her karede dörtgene perspektifle oturtulur, \clip homografiyle taşınır; GUI aynı pencere (otomatik algılama) + CLI `motion`; libass render'ıyla IoU ≥ 0.999
- [x] Hareket izleme: doğrusal kip (\move + \t, satır bölünmez; GUI onay kutusu, CLI `--linear`)
- [x] Tipografi yardımcıları (core::typeset; Araçlar → Degrade / parıltı…): kırpma şeritleriyle degrade (renk/saydamlık/sayısal etiketler, yatay/dikey, ivme), parıltı katmanı
- [x] Metin → çizim (\p1) dönüştürme (gerçek yazı tipi konturları; hizalama, çok satır, \fscx/\fscy/\fsp, döndürmede \org korunur; libass çıktısıyla piksel karşılaştırması IoU ≥ 0.97, sınır kutuları birebir) + vektör kırpma olarak kopyalama; CLI `to-drawing`, `shape`
- [x] Perspektife oturt (Araçlar menüsü / kısayol komutu / CLI `perspective`): 4 noktalı vektör kırpma → \frx\fry\frz\fscx\fscy\fax\org\pos; libass dönüşüm zinciriyle Levenberg–Marquardt; video açıksa `LayoutResX/Y` yazılır (perspektif oynatıcı çözünürlüğünden bağımsız); libass render'ıyla IoU ≥ 0.999
- [x] Perspektif video aracı (Video aracı: Perspektif; kısayol komutu `tool_persp`, Aegisub `video/tool/perspective`): 4 köşe tutamacı + içeriden taşıma, her sürüklemede canlı oturtma; dörtgen satırın perspektif etiketlerinden geri hesaplanır (yoksa 4 noktalı kırpma ya da konum çevresinde kutu); LayoutRes otomatik eklenir; sağ tık = perspektifi kaldır (xdotool ile doğrulandı)
- [x] Video aracı: \p çizim noktalarını düzenleme (\an7, döndürmesiz; ölçek ve \p düzeyi hesaba katılır; ekle/taşı/sil)
- [x] Vektör kırpma ve çizim araçlarında Ctrl+tık: düz parçayı kübik eğriye (b) çevir (core::drawing::line_to_bezier)
- [x] Çizim aracı her hizalama, ölçek, \fax/\fay eğme ve \frx/\fry/\frz (\org) ile çalışır (core::drawxf; libass çıktısıyla 7 durumda ≤ 2 px doğrulandı: hizalama yalnızca sınır kutusu boyutunu kullanır, eğme çizimin başlangıcına göre)
- [x] Eğme video aracı (\fax üst tutamaç, \fay sağ tutamaç; 0.01 adım, Shift 0.05; sağ tık kaldırır; komut `tool_shear`; xdotool ile doğrulandı)
- [x] Makro menüsü, Lua diyalog penceresi (otomasyon sekmesi)
- [x] Çoklu değiştir (core::multireplace; Araçlar menüsü, komut paleti, CLI `replace-rules`; Subtitle Edit Multiple replace): sıralı kurallar (regex/harf/sözcük, aç/kapa), kural başına canlı eşleşme sayısı, etiket ve yorum korunur, `<veri>/multireplace.tsv` kalıcı, TSV içe/dışa aktarma
- [x] Bul/Değiştir (regex, Türkçe i/İ, alan/kapsam seçimi), çözünürlük yeniden örnekleme
- [x] Sürüm karşılaştırma (Dosya → Başka sürümle karşılaştır; CLI `compare`); sözcük düzeyinde farklı HTML rapor (pencerede *HTML rapor kaydet*, CLI `compare --report`): zaman örtüşmesiyle eşleme, eklenen/silinen/metin-zaman-stil değişimi, tıklayınca satıra git
- [x] Zamanlama: "Video karesinde böl", "Çoğalt ve 1 kare kaydır" (kare kare tipografi)
- [x] İmleçte böl (düzenleme kutusu sağ tık; süre metne orantılı ya da video karesinde; kısayol atanabilir)
- [x] Aegisub satır işlemleri (core::lineops): Çakışan satırları seç (select-overlaps), Satırları yeniden birleştir (Recombine Lines: örtüşen "A" / "A\\NB" / "B" → her cümle tek satır), zamanları ardışık yap (bitişi uzat / başlangıcı çek), iki satırı değiş tokuş et; Düzen/Zamanlama menüleri, kısayol atanabilir
- [x] Yer imleri listesini panoya kopyala (ekibe QC notu)
- [x] Yer imleri (Subtitle Edit Bookmarks; core::bookmarks): satır Extradata'sında (`osisub.bookmark`, not ile) — satırla birlikte taşınır, Aegisub korur; Ctrl+F2 koy/kaldır, F2/Shift+F2 gez, Düzen → Yer imleri listesi (not düzenle, git, kaldır); ızgarada `» N` (xdotool ile doğrulandı)
- [x] Izgarada etiket gösterimi: Göster / Sadeleştir (`{…}`) / Gizle (Görünüm menüsü, kalıcı; Aegisub tag hiding)
- [x] Satırları seç (Aegisub Select Lines): metin/stil/konuşan/efekt; içerir/tam/regex; ters; diyalog/yorum; yeni/ekle/çıkar/kesişim (Düzen menüsü)
- [x] Lua makrolarına kısayol atama (Otomasyon sekmesi; settings.json `macro_hotkeys`)
- [x] Otomasyon: elle yüklenen betikler kalıcı (settings.json `scripts`), "Yüklü betik dosyaları" listesi + Kaldır; aynı betiği yeniden yüklemek motoru tazeler
- [x] Yerleşik komutlara kısayol atama (Yardım → Kısayolları düzenle; 19 komut)
- [x] Aegisub kısayol profilini içe aktarma (hotkey.json; 3.0 nesne ve 3.2 "Ctrl-K" biçimleri, Lua makro kısayolları dahil)
- [x] Belgeye bağlı betikler (Aegisub "Automation Scripts" alanı: `~` göreli, `$` otomasyon tabanı, `/` mutlak; açılışta yüklenir, Otomasyon sekmesinde "belgeye bağlı")
- [x] Çeviri sekmesi: önceki/sonraki referans satırı bağlam olarak, çeviri ilerleme çubuğu (dolu ve referanstan farklı satırlar), Orijinali ekle (Ctrl+I)
- [x] Videodaki altyazı izleri penceresi: metin izini tek tıkla referans yap; PGS izinde OCR… (OCR penceresi iz ve dil seçili açılır)
- [x] Referans altyazıyı video önizlemesinde göster (Video menüsü; üstte gri italik, yalnızca önizlemeye eklenir, kalıcı ayar)
- [x] Satırları böl (core::splitlines; Düzen → Satırları böl, komut paleti): `\N` noktalarından (süre metne orantılı ya da aynı zaman; baştaki etiketler ve açık italik/kalın taşınır) ve karaoke hecelerine (Aegisub Split by karaoke)
- [x] Satır dengeleme (core::linebreak; Düzen menüsü, komut paleti, Sık hataları düzelt, CLI `fixes --balance N`): en çok iki dengeli satır, noktalamada kırma, ilk satır bağlaçla bitmez / bağlaçtan önce kırılır, diyalog çizgisinde kırılır, kısa metin tek satır; tipografi/karaoke atlanır; satır sonlarını kaldır
- [x] Stil yardımcısı (Aegisub Styling Assistant; Düzen menüsü): satır metni büyük, stil süzgeci, Enter = uygula + sonraki satır (medya açıksa oynatır), PgUp/PgDn
- [x] Önceki/sonraki anahtar kareye git (Video menüsü, kısayol komutları, Aegisub `video/frame/next/keyframe`); güvenli alan kılavuzu (%90/%80)
- [x] Üzerine yapıştır (Aegisub Paste Over, Ctrl+Shift+V / Düzen menüsü): panodaki satırların seçilen alanları (zaman, stil, konuşan, kenar, efekt, metin) seçili satırlara; sistem panosundan okunur
- [x] Lua `clipboard.get/set` GUI'de gerçek sistem panosuna bağlı (arboard; eskiden yalnızca betik içi bellekti)
- [x] Geri al/yinele, otomatik kayıt, kalıcı ayarlar, son açılanlar, sürükle-bırak, sağ tık menüsü, kopyala/kes/yapıştır
- [x] Kayıt yedekleri (core::backup; Aegisub autoback): her kayıttan önce önceki hal `<veri>/autoback`'e zaman damgalı (dosya başına son 20, yol özetiyle ayrılır); Dosya → Yedekler: karşılaştır / yeni belge olarak aç (xdotool ile doğrulandı)
- [x] Çökme sonrası otomatik kayıttan kurtarma, çökme günlüğü, kaydedilmemiş değişiklik onayı
- [x] Geçmiş penceresi (Düzen → Geçmiş…): geri alma listesi, tıklayınca o duruma git (geri al/yinele)
- [x] Uygulama içi kullanım kılavuzu (F1 / Yardım menüsü; KULLANIM.md ikiliye gömülü, aranabilir)
- [x] Araç çubuğu (Görünüm → Araç çubuğu; aç, kaydet, geri al/yinele, bul, satırı oynat, kaydır, yer imi, kalite, yayına hazır mı, komut paleti)
- [x] Başlangıç ekranında *Hızlı başla* iş akışları (ham videodan çeviri → iz/hardsub, metin yerleştir, Whisper, OCR)
- [x] Komut paleti (Ctrl+Shift+P; komutlar, pencereler, sekmeler, Lua makroları; Türkçe duyarsız bulanık arama)
- [x] Türkçe + İngilizce arayüz (2026-11-21; `i18n.rs`: `tr()` / `trf!` / `tr_msg`, ~1090 metin `i18n/en.jsonl`'de, çevirisiz metin testi; Görünüm → Arayüz dili), açık/koyu tema

## Kalite / doğrulama
- [x] 2026-11-21 bağımsız kod incelemeleri (alt ajanlar, her bulgu yeniden üretilip testle düzeltildi): ayrıştırıcılar (SRT/VTT/ASS/kodlama, 11), Lua Automation 4 uyumu (7+4), zamanlama/karaoke (6), belge/geri al/pano (6), Türkçe metin düzeltmeleri/QC (10), ffmpeg medya katmanı (5)
- [x] İncelemeler (2026-11-22): karaoke şablonları, yazım denetimi, OCR, yeniden örnekleme/yazı tipi/stil, Lua API (arch1t3cht kaynağıyla)
- [ ] Sıradaki inceleme alanları: video araçları (sürükleme/vektör kırpma), ses/dalga formu etkileşimi, çeviri sekmesi, toplu dosya işlemleri

## Performans
- [x] Büyük dosya ölçümleri: çekirdek `cargo test --release -p osisub-core --test perf -- --ignored --nocapture` (100k satır: QC 0.31 sn → 2026-11-20'de etiket/yazım/ad denetimleriyle 0.71 sn, yazma 0.07 sn, okuma 0.12 sn); arayüz `OSISUB_FRAME_LOG=1` ile kare süresi — 50k satırlık tipografi dosyasında (release) medyan 2.1 ms, yazarken en kötü 11 ms, kaydırma/gezinme ≤ 7 ms (2026-11-12); 2026-11-20 (yer imi önbelleği, etiket kipi, araç çubuğu sonrası) medyan 2.1 ms, p95 4.2 ms
- [x] Geri alma belleği: satır sayısını değiştiren işlemler artık yalnızca değişen aralığı saklar (ortak önek/sonek); toplu ekleme/silme splice ile O(n); >5000 girdilik adımlar en fazla 8 tane tutulur
- [x] Açılış süresi (release, yazılım GL): ilk kare 144 ms, 50k satırlık dosyayla 189 ms
- [x] Boşta CPU: arayüz artık boştayken çizmiyor (eskiden her karede pencere başlığı gönderildiği için ~100 kare/sn sürekli çizim vardı); Lua işçisi olayları, arka plan işleri ve otomatik kayıt zamanlayıcısı arayüzü kendisi uyandırır
- [x] Bellek ayak izi ölçümü (2026-11-13, release, yazılım GL): boş arayüz ~135 MB (çoğu Mesa), 50k satırlık 6 MB dosya +23 MB
- [x] Lua toplu erişim ölçümü: 50k satırın hepsini okuyup yazan makro 0.57 sn, yalnızca okuma 0.37 sn (release) — ayrı toplu API gerekmedi

## Dağıtım
- [x] GitHub Actions: Linux/Windows/macOS derleme + test + ui-e2e (.github/workflows/ci.yml; her push'ta yeşil)
- [ ] Sürüm etiketleri, değişiklik günlüğü
