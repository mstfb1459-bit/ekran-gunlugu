//! Arka plandaki izleyici: iki saniyede bir öndeki programa bakar, günün kaydını tutar.

use crate::gun::*;
use corseus_ortak::{
    chrono::{Local, NaiveDate, Timelike},
    depo::guvenli_yaz,
    egui, serde_json, surec, win,
};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::PathBuf,
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc, Mutex,
    },
    time::{Duration, Instant},
};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM},
    System::SystemInformation::GetTickCount,
    UI::{
        Input::KeyboardAndMouse::{GetLastInputInfo, LASTINPUTINFO},
        Shell::SHQueryUserNotificationState,
        WindowsAndMessaging::{EnumChildWindows, GetForegroundWindow, GetWindowThreadProcessId},
    },
};

const ARA: u32 = 2;
/// Kilit ekranı, başlat menüsü gibi program sayılmayanlar.
const SAYILMAZ: [&str; 8] = ["lockapp.exe", "logonui.exe", "searchapp.exe", "searchhost.exe", "startmenuexperiencehost.exe", "shellexperiencehost.exe", "consent.exe", "ekrangunlugu.exe"];

#[derive(Default)]
pub struct Kural {
    pub gizli: BTreeSet<String>,
    /// Program ve günlük sınırı, dakika.
    pub sinir: BTreeMap<String, u32>,
    /// Bu kadar dakika dokunulmazsa sayılmaz.
    pub bosta: u32,
    pub dur: bool,
}
#[derive(Default)]
pub struct Durum {
    pub gun: Gun,
    pub tarih: NaiveDate,
    /// Şu an sayılan program.
    pub simdi: Option<String>,
    pub haber: Vec<(String, u32)>,
    pub kirli: bool,
    pub surum: u32,
}
pub struct Izleyici {
    pub d: Arc<Mutex<Durum>>,
    pub kural: Arc<Mutex<Kural>>,
    dur: Arc<AtomicBool>,
    is: Option<std::thread::JoinHandle<()>>,
}
impl Izleyici {
    pub fn basla(klasor: PathBuf, kural: Kural, ctx: egui::Context, pencere: isize) -> Self {
        let _ = std::fs::create_dir_all(&klasor);
        let t = Local::now().date_naive();
        let d = Arc::new(Mutex::new(Durum { gun: Gun::oku(&klasor, t).unwrap_or_default(), tarih: t, ..Default::default() }));
        let (kural, dur) = (Arc::new(Mutex::new(kural)), Arc::new(AtomicBool::new(false)));
        let is = {
            let (d, kural, dur) = (d.clone(), kural.clone(), dur.clone());
            std::thread::spawn(move || calis(&d, &kural, &dur, klasor, ctx, pencere))
        };
        Self { d, kural, dur, is: Some(is) }
    }
}
impl Drop for Izleyici {
    fn drop(&mut self) {
        self.dur.store(true, Relaxed);
        if let Some(i) = self.is.take() {
            i.thread().unpark();
            let _ = i.join();
        }
    }
}
/// Klavyeye ve fareye kaç saniyedir dokunulmadı.
fn bosta() -> u32 {
    unsafe {
        let mut l = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        if GetLastInputInfo(&mut l) == 0 { 0 } else { GetTickCount().wrapping_sub(l.dwTime) / 1000 }
    }
}
/// Tam ekran film, oyun ya da sunum: dokunulmasa da izleniyor sayılır.
fn tam_ekran() -> bool {
    let mut s = 0;
    unsafe { SHQueryUserNotificationState(&mut s) == 0 && (2..=4).contains(&s) }
}
fn pid(h: HWND) -> u32 {
    let mut p = 0;
    unsafe { GetWindowThreadProcessId(h, &mut p) };
    p
}
unsafe extern "system" fn cocuk(h: HWND, p: LPARAM) -> i32 {
    let v = &mut *(p as *mut (u32, u32));
    let c = pid(h);
    if c != v.0 && c != 0 {
        v.1 = c;
        return 0;
    }
    1
}
fn ondeki(kunye: &mut HashMap<PathBuf, Uyg>) -> Option<Uyg> {
    let h = unsafe { GetForegroundWindow() };
    let p = pid(h);
    if h.is_null() || p == 0 {
        return None;
    }
    let mut yol = surec::bak(p)?.0;
    let ad = |y: &PathBuf| y.file_name().map(|a| a.to_string_lossy().to_lowercase()).unwrap_or_default();
    // Mağaza uygulamaları ortak bir çerçevenin içinde yaşar; asıl program çocuk penceredir.
    if ad(&yol) == "applicationframehost.exe" {
        let mut v = (p, 0u32);
        unsafe { EnumChildWindows(h, Some(cocuk), &mut v as *mut _ as LPARAM) };
        yol = surec::bak(v.1)?.0;
    }
    let a = ad(&yol);
    if a.is_empty() || SAYILMAZ.contains(&a.as_str()) {
        return None;
    }
    Some(
        kunye
            .entry(yol.clone())
            .or_insert_with(|| {
                let gorunen = surec::kunye(&yol).0.map(|s| s.trim().to_string()).filter(|s| !s.is_empty() && s.chars().count() < 60);
                let kok = yol.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
                Uyg { ad: a, yol: yol.to_string_lossy().into_owned(), gorunen: gorunen.unwrap_or(kok) }
            })
            .clone(),
    )
}
fn kaydet(d: &Mutex<Durum>, k: &PathBuf) {
    let (y, v) = {
        let mut d = d.lock().unwrap();
        if !std::mem::take(&mut d.kirli) {
            return;
        }
        (Gun::yol(k, d.tarih), serde_json::to_vec(&d.gun).unwrap_or_default())
    };
    if guvenli_yaz(&y, &v).is_err() {
        d.lock().unwrap().kirli = true;
    }
}
fn calis(d: &Mutex<Durum>, kural: &Mutex<Kural>, dur: &AtomicBool, klasor: PathBuf, ctx: egui::Context, pencere: isize) {
    let mut kunye = HashMap::new();
    // Program açılmadan önce aşılmış sınır yeniden söylenmez.
    let mut soylenen: BTreeSet<(NaiveDate, String, u32)> = {
        let d = d.lock().unwrap();
        kural.lock().unwrap().sinir.iter().filter(|(a, s)| d.gun.sure(a) >= **s * 60).map(|(a, s)| (d.tarih, a.clone(), *s)).collect()
    };
    let mut once = Local::now();
    let mut yazildi = Instant::now();
    while !dur.load(Relaxed) {
        std::thread::park_timeout(Duration::from_secs(ARA as u64));
        let n = Local::now();
        let (t, sn) = (n.date_naive(), n.num_seconds_from_midnight());
        let gecen = (n - once).num_seconds();
        let once_gun = std::mem::replace(&mut once, n).date_naive();
        if t != once_gun || d.lock().unwrap().tarih != t {
            kaydet(d, &klasor);
            let mut d = d.lock().unwrap();
            d.gun = Gun::oku(&klasor, t).unwrap_or_default();
            d.tarih = t;
            d.surum += 1;
        }
        // Bilgisayar uyuduysa ya da saat değiştiyse aradaki süre sayılmaz.
        let olur = (0..=ARA as i64 * 4).contains(&gecen);
        let (durdu, sinir) = {
            let k = kural.lock().unwrap();
            (k.dur || k.bosta > 0 && bosta() >= k.bosta * 60 && !tam_ekran(), !k.sinir.is_empty())
        };
        let u = if durdu || !olur { None } else { ondeki(&mut kunye) }.filter(|u| !kural.lock().unwrap().gizli.contains(&u.ad));
        let mut haber = false;
        {
            let mut d = d.lock().unwrap();
            let ad = u.as_ref().map(|u| u.ad.clone());
            if d.simdi != ad {
                d.simdi = ad;
                d.surum += 1;
            }
            if let Some(u) = &u {
                d.gun.ekle(u, sn.saturating_sub(gecen as u32), sn);
                d.kirli = true;
                d.surum += 1;
                if sinir {
                    let s = kural.lock().unwrap().sinir.get(&u.ad).copied().unwrap_or(0);
                    let gecti = s > 0 && d.gun.sure(&u.ad) >= s * 60;
                    if gecti && soylenen.insert((t, u.ad.clone(), s)) {
                        d.haber.push((u.ad.clone(), s));
                        haber = true;
                    }
                }
            }
        }
        if haber || win::gorunur(pencere) {
            ctx.request_repaint();
        }
        if yazildi.elapsed() > Duration::from_secs(60) {
            yazildi = Instant::now();
            kaydet(d, &klasor);
        }
    }
    kaydet(d, &klasor);
}