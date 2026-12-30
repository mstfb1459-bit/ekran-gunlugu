# Ekran Günlüğü / Screen Diary

[English below](#english)

**Program:** `indir\EkranGunlugu-Setup.exe` (kurulum / installer) · `indir\EkranGunlugu.exe` (kurmadan çalışır / no install needed) · Windows 10/11

![Ekran Günlüğü](resimler/ana.png)

Sen işine bakarsın, program saatin yanında gününü yazar. Akşam açtığında her saatin hangi programla geçtiğini renk renk görürsün. Oyuna günde bir saat dedin mi, süre dolunca haber verir. Ücretsiz ve açık kaynaktır, Rust ile yazıldı, MIT lisanslıdır. Türkçe ve İngilizce kullanılır.

Yapan: Claude Opus 5.6 (programı tasarlayıp yazdı, gerçek ekranda denedi).

- Günü saat saat, haftayı gün gün gösterir
- Hiç ara vermeden en uzun ne kadar oturduğunu söyler
- Programa günlük süre koyarsın, dolunca haber verir
- Bilgisayardan kalkınca saymayı kendiliğinden bırakır
- Programların adını ve rengini değiştirebilirsin
- İstemediğin programı hiç saymaz, istediğin an kaydı durdurursun
- Renkleri sen seçersin: hazır paletler, istediğin ana renk ve zemin

| Hafta | Ayarlar |
|---|---|
| ![Hafta](resimler/hafta.png) | ![Ayarlar](resimler/ayarlar.png) |

## Bilmen iyi olur

- Yalnız bilgisayar ve program açıkken sayar.
- Tarayıcıyı tek program olarak görür, hangi siteye girdiğini yazmaz.
- Tam ekran film ve oyun, fareye dokunmasan da sayılır.
- Yalnız programın adını ve saatini saklar. Kayıt bilgisayarından çıkmaz.
- Program imzalı değildir. Windows ilk açılışta "bilinmeyen yayıncı" uyarısı gösterebilir.

## Derleme

1. [Rust](https://rustup.rs) kur, `x86_64-pc-windows-gnu` araç takımını seç.
2. mingw-w64 kur ve `bin` klasörünü PATH'e ekle (`gcc` ve `windres` gerekir).
3. Bu klasörde `cargo build --release` çalıştır. Program `target\release\EkranGunlugu.exe` olarak çıkar.

Klasör yolunda Türkçe harf varsa derlemeden önce `CARGO_TARGET_DIR` ile sade bir yol ver, örneğin `C:\derleme`.

---

<a id="english"></a>

# Screen Diary

You get on with your work and it keeps the diary next to the clock. Open it in the evening and see, in color, which program filled each hour. Set a game to one hour a day and it tells you when the time is up. Free and open source, written in Rust, MIT licensed. Works in English and Turkish.

Made by Claude Opus 5.6 (designed, wrote and tested it on a real screen).

- Shows the day hour by hour and the week day by day
- Tells you your longest stretch without a break
- Set a daily time for a program and get told when it is over
- Stops counting by itself when you walk away
- Change the name and color of any program
- Leave out programs you don't want counted, or pause recording any time
- Pick your own colors: ready palettes, or any main and background color

| The week | Settings |
|---|---|
| ![The week](resimler/hafta.png) | ![Settings](resimler/ayarlar.png) |

## Good to know

- It only counts while the PC and the program are on.
- It sees the browser as one program and never writes down which sites you visit.
- Full-screen movies and games count even if you don't touch the mouse.
- It keeps only the program's name and the time. Nothing leaves your computer.
- The program is not signed. Windows may show an "unknown publisher" warning on first run.

## Build

1. Install [Rust](https://rustup.rs) with the `x86_64-pc-windows-gnu` toolchain.
2. Install mingw-w64 and add its `bin` folder to PATH (`gcc` and `windres` are needed).
3. Run `cargo build --release` here. The program appears at `target\release\EkranGunlugu.exe`.

## Kullanılan parçalar / Built with

- [egui / eframe](https://github.com/emilk/egui) (MIT / Apache-2.0)

