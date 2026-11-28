# osisub — Claude için proje notları

Bu depo kökündeki `README.md` kullanıcının **GitHub profil sayfasıdır; dokunma.** Proje: **osisub**, Rust ile yazılmış anime altyazı stüdyosu (Aegisub + Subtitle Edit'in iyi yönleri, Aegisub Lua betiklerini çalıştırır). Kullanıcı Türk; arayüz ve belgeler **Türkçe**. Çalışma dalı: o gecenin zamanlanmış görevinin verdiği dal (`tools/ship.sh` geçerli dala push eder; önceki geceler `claude/vibrant-clarke-2e8jtn`, `-6oujog`, `-dsxf2y`, `-xt32gt` (2026-11-12, v0.5.0), `-u7myjw` (2026-11-13), `-g5biih` (2026-11-15, v0.6.0), `-er83om` (2026-11-20, v0.7.0), `-e4mle3` (2026-11-21), `-0m2nvf` (2026-11-22, v0.9.0), `-otq6e9` (2026-11-23, v0.10.0), `-45iosu` (2026-11-27, v0.11.0), `-en50dx` (2026-11-28, v0.12.0); yeni gece en son dalı main'e değil o dala göre ileri sarmalı) (başka dala push etme, PR yalnızca istenirse).

## Gece rutini (zamanlanmış çalışma)
1. Önce `docs/DEVLOG.md` ve `docs/ROADMAP.md` oku; kaldığın yerden devam et. `CHANGELOG.md`'de sürüm notu tut.
2. Küçük adımlarla ilerle; her adımda `tools/ship.sh "mesaj"` (derle + test + commit + push; hata varsa durur). **Derleme kırıkken asla commit etme.**
3. Kullanıcı görünür değişikliklerini ekran görüntüsüyle doğrula (aşağıya bak), `docs/ROADMAP.md` ve `docs/DEVLOG.md`'yi güncelle.
4. Gece sonu sürüm commit'inin iletisine `[nightly]` ekle: `.github/workflows/release.yml` Linux/Windows/macOS paketlerini derleyip Actions çalıştırmasına ek (artifact) olarak yükler (30 gün). Bağlantıyı bildirime koy.
5. Bitişte (sabah 06:00'dan önce) özet için `PushNotification` gönder (`<routine_summary>` içinde); sorun yoksa sessiz kalma — gece sonu özeti kullanıcının beklediği sonuçtur.

## Mimari
Rust workspace (`crates/`): `osisub-core` (biçimler, QC, düzeltmeler, karaoke, arama, zamanlama…), `osisub-lua` (LuaJIT, Aegisub Automation 4 API), `osisub-doc` (belge/undo/pano/Lua worker), `osisub-media` (ffmpeg: dalga/video/ses saati), `osisub-spell` (Hunspell/spellbook), `osisub-cli`, `osisub-gui` (egui/eframe 0.37; `app.rs` + `app/{grid,tabs,windows}.rs`, `media_ui.rs`, `dialog_ui.rs`, `style_ui.rs`, `settings.rs`). Ayrıntı: `docs/OSISUB.md`.

## Komutlar
```
cargo test --workspace --exclude osisub-gui      # tüm testler
cargo build -p osisub-gui                        # GUI (release ~2.5 dk)
tools/ship.sh "commit mesajı"                    # derle+test+commit+push
tools/ui-e2e.sh target/debug/osisub-gui examples/demo.ass   # uçtan uca GUI testi (xvfb+xdotool)
MEDIA_TEST=1 tools/ui-smoke.sh target/debug/osisub-gui examples/demo.ass out.png --media video.mkv
```
Başsız GUI görüntüsü: `LIBGL_ALWAYS_SOFTWARE=1 xvfb-run -a -s "-screen 0 1400x900x24" target/debug/osisub-gui dosya.ass [--media v.mkv] [--ref r.srt] [--tab styles|translate|karaoke|spell|quality|automation|info] [--line N] [--open find|timing|resample|fonts|fixes|stats|vad|pos|clip|rotate|scale|play|spectrum|spell] --screenshot out.png` (sonra `Read` ile görüntüyü incele). Ortam kurulumu: `apt-get install xvfb xdotool libxkbcommon-x11-0 ffmpeg libasound2-dev`.
Test medyası üretmek: `ffmpeg -f lavfi -i testsrc2=size=1920x1080:rate=24:duration=16 -f lavfi -i "aevalsrc=...:s=44100:d=16" -shortest demo.mkv`.
Gerçek tr_TR sözlük testi: `OSISUB_TR_DICT=<klasör> cargo test --release -p osisub-spell` (ek sözlük: `OSISUB_EN_DICT=<en_US klasörü>`) (sözlük depoya konmaz; LibreOffice/dictionaries'den indirilir).

## Tuzaklar / öğrenilenler
- egui 0.37 API'si eğitim verisinden farklı: `Panel::top("id").show(ui, …)`, `App::ui(&mut self, ui, frame)`, `Id::unique`, `ctx.global_style_mut`, `ui.fonts_mut`, `ui.close()`. Emin değilsen `~/.cargo/registry/src/*/egui-0.37.0` kaynağına bak.
- Emoji/simge karakterleri (⚠ 🔍 ▶) varsayılan fontta yok → kutu çıkar; düz metin kullan.
- Seçilebilir etiketler Ctrl+C'yi tüketir: `selectable_labels=false` (theme.rs).
- Xvfb'de klavye odağı için `xdotool search --onlyvisible` + `windowfocus` gerekir; tıklamadan önce `mousemove` + kısa bekleme.
- `-copyts` olmadan ffmpeg `-ss` altyazı zamanını kaydırır (önizleme yanlış satırı gösterir).
- Menü sırası değişirse `tools/ui-e2e.sh` içindeki tıklama koordinatları (Otomasyon menüsü) kayar.
- `pkill -f osisub-gui` kendi kabuğunu da öldürür; PID ile öldür.
- Yeni Lua API'si eklerken `crates/osisub-lua/tests/fixtures/compat.lua`'ya test ekle.
- egui `Response::lost_focus()` bellekten canlı okunur: aynı karede `request_focus()` çağırdıktan sonra false döner — önce denetle, sonra odağı geri iste.
- egui `drag_started()` sürükleme eşiği aşıldıktan sonra gelir: tutamaç isabet testinde `ui.input(|i| i.pointer.press_origin())` kullan.
- Kare zamanları: altyazı zamanı yazarken asla ham `Framerate::time_at` kullanma; `time_at_start/time_at_end` (Aegisub START/END, iki kare arası orta nokta) ve `frame_at_start/frame_at_end` kullan — ASS santisaniye yuvarlaması tam kare zamanını sonraki kareye itebilir. `core::vfr` testleri bu özelliği korur.
- Medya açıkken kaydetme `[Aegisub Project Garbage]` satırlarını olaylardan ÖNCE ekler: entry indeksleri kayar (etkin satır/seçim kaydırılmalı, `doc.rev` artırılmalı).
- Otomatik mod güvenlik denetimi internetten yeni indirilen betikleri/kodu ÇALIŞTIRMAYI engelleyebilir (2026-11-10'da Aegisub autoload betikleri engellendi). Üçüncü taraf kod gerekiyorsa önce kullanıcıya sor / depoya kullanıcı eklesin.
- Tipografi/karaoke/fx satırları (`qc::is_typeset`, `qc::is_karaoke`, efekt "fx") QC ve toplu zamanlama işlemlerinde diyalogdan ayrı tutulur; yeni toplu işlem eklerken bunu koru.
- `osisub_media::ffmpeg_available()` önbellekli; ffmpeg çağıran şeyleri arayüz karesinde doğrudan çağırma, iş parçacığına at.
- Boştayken çizim YOK (2026-11-13'e kadar her karede `ViewportCommand::Title` gönderildiği için ~100 kare/sn sürekli çiziliyordu). Yeni arka plan işi eklerken sonuç gelince `ctx.request_repaint()` çağır ya da bekleyen alıcıyı `schedule_wakeups`'a ekle; her karede viewport komutu GÖNDERME. Teşhis: `OSISUB_FRAME_LOG=2` yeniden çizimi isteyen kod yerlerini yazar.
- Arayüz performansı: `OSISUB_FRAME_LOG=1 osisub-gui dosya 2>>log` her karenin süresini yazar (stderr'i `2>>` ile ekle kipinde aç, yoksa işaretler ezilir).
- `cargo test -p osisub-gui` GUI ikilisini (target/debug/osisub-gui) güncellemez; ekran görüntüsünden önce `cargo build -p osisub-gui`.
- Ayarlar `$HOME/.config/osisub` altında: GUI testlerinde `HOME=<geçici>` ver (gerçek ayarları kirletme).
- Windows: `tools/win-check.sh` (mingw + wine64 + xvfb) CLI çıktısını Linux'la bayt bayt karşılaştırır ve GUI'yi wine'da açar (2026-11-11 hepsi TAMAM). Wine tuzağı: ekransız başlamış wineserver varken GUI takılır → `wineserver -w`.
- ffmpeg `setpts` değeri girişin zaman tabanına yuvarlanır: ms hassasiyeti için önce `settb=1/1000` (render_coverage).
- huggingface.co bu ortamda engelli (Whisper modeli indirilemez); whisper testleri sahte `whisper-cli` betiğiyle.
- CI her push'ta çalışır (Linux/macOS/Windows testleri + ui-e2e); push sonrası `mcp__github__actions_list` ile sonucuna bak.
- ffmpeg dönme meta verisine göre kareyi otomatik döndürür: ffprobe boyutlarıyla crop/scale yapan yerlerde `-noautorotate`.
- egui: her karede yeniden kurulan `TextEdit` tamponu yazılanı kaybeder; düzenleme tamponunu uygulama durumunda tut (yer imi notu hatası).
- Japonca yazı tipi testleri: `apt-get install fonts-ipafont-gothic`; Tesseract: `tesseract-ocr` (eng); en_US Hunspell: `hunspell-en-us` (/usr/share/hunspell).
- **Arayüz dili (i18n.rs):** arayüz metinleri `tr("Türkçe metin")` ile sarılır, anahtar Türkçe metnin kendisi; İngilizcesi `crates/osisub-gui/i18n/en.jsonl` (`["tr","en"]` satırları). `kaynaktaki_metinlerin_cevirisi_var` testi çevirisiz `tr("…")` metninde düşer — yeni düğme/etiket eklerken çevirisini de ekle. Kalıp: `format!` içeren metinler henüz çevrilmiyor; çekirdekten (QC iletileri) gelen metinler Türkçe. Ekran görüntüsü: `OSISUB_LANG=en`.
- Lua renkleri: Aegisub `ass_color` `%02X` ile KESER (yuvarlamaz); iletişim kutusu renk değeri `#RRGGBB(AA)` döner; stil tablosunda renkler `&HAABBGGRR&`. Yeni Lua davranışını Aegisub kaynağına (auto4_lua*.cpp, automation/include/*.lua) göre doğrula.
- Lua `subs` dizinleri ham `entries` dizini DEĞİL: Aegisub gibi `Entry::Unknown` (Script Info yorumları, Garbage, Fonts, Extradata) gizli. Ham↔Lua: `subs::lua_index_of` / `raw_index_of`; motor seçimi çevirir. Lua'ya yeni satır erişimi eklerken bu eşlemeyi kullan.
- Aegisub davranışını doğrularken kaynak: `github.com/arch1t3cht/Aegisub` (auto4_lua*.cpp, automation/include/aegisub/*.moon); alt ajan bu gece indirip karşılaştırdı.
- Playhead'in karesi `fr.frame_at(playhead)`; `fr.snap()` ASS-güvenli START (önceki kareyle orta nokta) döndürür, `frame_at(snap(..))` BİR KARE ERKEN verir (2026-11-23 hatası).
- Girdi ekleyen/silen düzenlemeleri (Script Info, Extradata) `doc.edit` + `tx.insert` ile değil `apply_new_script` ile yap: seçim/etkin satır yalnız orada yeniden eşlenir.
- Aegisub kaynağı gerekiyorsa: `git clone --depth 1 https://github.com/arch1t3cht/Aegisub /tmp/claude-0/aegisub-src` (komutlar `src/command/*.cpp`, varsayılan tuşlar `src/libresrc/default_hotkey.json`).
- GUI testlerinde ayar klasörünü silme (`rm -rf $HOME` güvenlik denetimince engellenir): her test için yeni `HOME=<scratchpad>/homeN`. Xvfb'de xdotool `type` Türkçe harfleri yazamaz.
- Yerel YZ/MT uçtan uca testi: `python3 -I sahte_sunucu.py PORT` (OpenAI `/v1/chat/completions` yanıtı) + ayarlarda `mt_provider=openai`, `mt_oa_url=http://127.0.0.1:PORT/v1`.
- QC sıcak yoluna (qc::check) denetim eklerken `cargo test --release -p osisub-core --test perf -- --ignored --nocapture` ile 100k satırı ölç (2026-11-27: 572 ms; yinelenen sözcük ilk hâliyle 849 ms yapmıştı).
- Alt ajanlara geçici test dosyalarını DEPO DIŞINDA tutmalarını söyle (scratchpad'de ayrı cargo projesi, `path =` bağımlılığı): `tools/ship.sh` `git add -A` yapar, depodaki geçici dosya commit'e girer (2026-11-28'de oldu).
- Alt ajana "indirilen/klondaki üçüncü taraf betikleri çalıştır" demek güvenlik denetimince reddedilir; "yalnız oku, kendi test betiklerini yaz" de.
- libass'te `\pos`/`\move`/`\an`/`\fad`/`\org` satırda İLK geçişiyle geçerlidir (`overrides::first_wins`); diğer etiketler sonuncuyla. Yeni etiket bloğa ilk `\t`'den ÖNCE eklenir (sonra eklenen sabit değer animasyonu iptal eder).
- SRT'deki düz `{…}` libass `\{ \}` kaçışıyla saklanır; `tags::split` kaçışı metin sayar — `{` arayan yeni kod kaçışı hesaba katmalı.
- Lua: mlua özelliği `luajit52` (Aegisub gibi Lua 5.2 uyumu); yerel hatalar pcall'a prelude sarmalayıcısıyla düz dize gelir; betik ortamı globallerin kopyası.
- ffmpeg yoksa ses `osisub-media::native_audio` (symphonia) ile çözülür; test için `OSISUB_FFMPEG=/yok OSISUB_FFPROBE=/yok`.
- Doğrulanmamış: gerçek ses aygıtı (cpal), macOS'ta GUI'yi elle kullanma, gerçek Windows makinesi (wine dışında), release iş akışı.

## Stil
Yorum ve belgeler Türkçe; kod yapısı çevresindekiyle uyumlu; gereksiz soyutlama yok. Testi olmayan çekirdek mantık ekleme.
