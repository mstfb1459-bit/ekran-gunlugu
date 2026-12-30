#![windows_subsystem = "windows"]
//! Ekran Günlüğü: hangi programda ne kadar kalındığını saat saat gösterir. Kayıt bilgisayardan çıkmaz.

mod gun;
mod izle;

use corseus_ortak::{
    chrono::{Datelike, Duration, NaiveDate},
    depo::Depo,
    dil::iki,
    egui::{self, pos2, vec2, Align, Align2, Color32, Id, Layout, Rect, ScrollArea, Sense, Stroke, TextureHandle, Ui, UiBuilder, WidgetInfo, WidgetType},
    ikif,
    kabuk::{self, Bilgi, Kabuk, Uygulama},
    surec, takvim,
    tema::{self, ikon, ince, kalin, yazi, Tur},
    ton, win,
};
use gun::*;
use izle::*;
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    path::{Path, PathBuf},
};

static BILGI: Bilgi = Bilgi {
    kimlik: "EkranGunlugu",
    ad: ("Ekran Günlüğü", "Screen Diary"),
    surum: env!("CARGO_PKG_VERSION"),
    simge: include_bytes!(concat!(env!("OUT_DIR"), "/simge64.rgba")),
    takim: [0xFFFAF0, 0xF6EEDD, 0xFFFFFF, 0xF3EBDA, 0xE3D8C2, 0x2A2620, 0x6E6557, 0x2F5FC4, 0x2449A0, 0x8FB0F5, 0xDCE6FA],
    boy: [960.0, 690.0],
    en_az: [820.0, 620.0],
    tepsili: true,
    yazilar: &[],
};
const RENKLER: [u32; 12] = [0x3B6FD4, 0xE8833A, 0x8C5CC9, 0x4E9A63, 0xD1495B, 0x2A9D9F, 0xD9A928, 0xD9739F, 0x9A6A45, 0x44518C, 0x8A9A3B, 0x8B8579];

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Veri {
    renk: BTreeMap<String, u32>,
    ad: BTreeMap<String, String>,
    gizli: BTreeMap<String, String>,
    sinir: BTreeMap<String, u32>,
    bosta: u32,
    /// Kayıtlar kaç gün kalır; 0: hep.
    sakla: u32,
    hafta: bool,
}
impl Default for Veri {
    fn default() -> Self {
        Self { renk: BTreeMap::new(), ad: BTreeMap::new(), gizli: BTreeMap::new(), sinir: BTreeMap::new(), bosta: 3, sakla: 365, hafta: false }
    }
}
/// Listedeki bir program: anahtar, görünen ad, dosyası, süresi.
#[derive(Clone)]
struct Kalem {
    ad: String,
    gorunen: String,
    yol: String,
    sure: u32,
    renk: Color32,
}
struct Program {
    d: Depo<Veri>,
    klasor: PathBuf,
    iz: Izleyici,
    gunler: HashMap<NaiveDate, Gun>,
    bugun: Gun,
    tarih: NaiveDate,
    simdi: Option<String>,
    dur: bool,
    surum: u32,
    bak: Option<NaiveDate>,
    sec: Option<String>,
    simge: HashMap<String, Option<TextureHandle>>,
    ad_yaz: Option<(String, String)>,
}

fn main() {
    kabuk::calistir(&BILGI, |k| {
        let d: Depo<Veri> = Depo::ac(k.veri.join("secim.json"));
        let klasor = k.veri.join("gunler");
        eskit(&klasor, d.sakla);
        let kural = Kural { gizli: d.gizli.keys().cloned().collect(), sinir: d.sinir.clone(), bosta: d.bosta, dur: false };
        let iz = Izleyici::basla(klasor.clone(), kural, k.ctx.clone(), k.sahip);
        Program { d, klasor, iz, gunler: HashMap::new(), bugun: Gun::default(), tarih: takvim::bugun(), simdi: None, dur: false, surum: u32::MAX, bak: None, sec: None, simge: HashMap::new(), ad_yaz: None }
    });
}
fn kayitlar(k: &Path) -> Vec<(NaiveDate, PathBuf)> {
    std::fs::read_dir(k).into_iter().flatten().flatten().filter_map(|e| Some((NaiveDate::parse_from_str(e.file_name().to_str()?.strip_suffix(".json")?, "%Y-%m-%d").ok()?, e.path()))).collect()
}
fn eskit(k: &Path, gun: u32) {
    if gun > 0 {
        let s = takvim::bugun() - Duration::days(gun as i64);
        for (_, y) in kayitlar(k).into_iter().filter(|x| x.0 < s) {
            let _ = std::fs::remove_file(y);
        }
    }
}
fn ay_gun(d: NaiveDate) -> String {
    let a = takvim::ay_kisa(d.month());
    ikif!("{} {a}", "{a} {}", d.day())
}
fn gun_adi(d: NaiveDate) -> &'static str {
    [("Pazartesi", "Monday"), ("Salı", "Tuesday"), ("Çarşamba", "Wednesday"), ("Perşembe", "Thursday"), ("Cuma", "Friday"), ("Cumartesi", "Saturday"), ("Pazar", "Sunday")].map(|(a, b)| iki(a, b))[d.weekday().num_days_from_monday() as usize]
}
fn gun_kisa(d: NaiveDate) -> &'static str {
    [("Pzt", "Mon"), ("Sal", "Tue"), ("Çar", "Wed"), ("Per", "Thu"), ("Cum", "Fri"), ("Cmt", "Sat"), ("Paz", "Sun")].map(|(a, b)| iki(a, b))[d.weekday().num_days_from_monday() as usize]
}
fn kisalt(p: &egui::Painter, m: &str, f: egui::FontId, c: Color32, en: f32) -> std::sync::Arc<egui::Galley> {
    let mut j = egui::text::LayoutJob::simple_singleline(m.into(), f, c);
    j.wrap = egui::text::TextWrapping::truncate_at_width(en);
    p.layout_job(j)
}

impl Program {
    fn oku(&mut self, d: NaiveDate) {
        if d != self.tarih && !self.gunler.contains_key(&d) {
            let g = Gun::oku(&self.klasor, d).unwrap_or_default();
            self.gunler.insert(d, g);
        }
    }
    fn gun(&self, d: NaiveDate) -> &Gun {
        static BOS: Gun = Gun { uyg: vec![], par: vec![] };
        if d == self.tarih { &self.bugun } else { self.gunler.get(&d).unwrap_or(&BOS) }
    }
    fn renk(&self, ad: &str) -> Color32 {
        ton::renk(self.d.renk.get(ad).copied().unwrap_or(RENKLER[11]))
    }
    fn ad(&self, u: &Uyg) -> String {
        self.d.ad.get(&u.ad).cloned().unwrap_or_else(|| u.gorunen.clone())
    }
    /// Verilen günlerin programları, çoktan aza.
    fn topla(&mut self, l: &[NaiveDate]) -> Vec<Kalem> {
        let mut m: BTreeMap<String, Kalem> = BTreeMap::new();
        for d in l {
            let g = self.gun(*d);
            let mut s = vec![0u32; g.uyg.len()];
            g.par.iter().for_each(|p| s[p.2 as usize] += p.1 - p.0);
            for (u, s) in g.uyg.iter().zip(s).filter(|x| x.1 > 0 && !self.d.gizli.contains_key(&x.0.ad)) {
                m.entry(u.ad.clone()).or_insert_with(|| Kalem { ad: u.ad.clone(), gorunen: self.ad(u), yol: u.yol.clone(), sure: 0, renk: Color32::GRAY }).sure += s;
            }
        }
        let mut l: Vec<Kalem> = m.into_values().collect();
        l.sort_by(|a, b| b.sure.cmp(&a.sure).then(a.ad.cmp(&b.ad)));
        for x in &mut l {
            if !self.d.renk.contains_key(&x.ad) {
                // Önce kullanılmamış renkler, sonra en az kullanılan.
                let r = *RENKLER.iter().min_by_key(|r| self.d.renk.values().filter(|v| v == r).count()).unwrap();
                self.d.yaz().renk.insert(x.ad.clone(), r);
            }
            x.renk = self.renk(&x.ad);
        }
        l
    }
    fn toplam(&self, d: NaiveDate) -> u32 {
        let g = self.gun(d);
        g.par.iter().filter(|p| !self.d.gizli.contains_key(&g.uyg[p.2 as usize].ad)).map(|p| p.1 - p.0).sum()
    }
    fn kural(&self) {
        let mut k = self.iz.kural.lock().unwrap();
        k.gizli = self.d.gizli.keys().cloned().collect::<BTreeSet<_>>();
        k.sinir = self.d.sinir.clone();
        k.bosta = self.d.bosta;
        k.dur = self.dur;
    }
    fn soluk(&self, ad: &str, c: Color32) -> Color32 {
        if self.sec.as_ref().is_some_and(|s| s != ad) { ton::karistir(ton::kart2(), c, 0.16) } else { c }
    }

    /// Her satır bir saat: içindeki parçalar o dakikalarda öndeki program.
    fn saatler(&mut self, ui: &mut Ui, r: Rect, d: NaiveDate) {
        let g = self.gun(d);
        let gizli: Vec<bool> = g.uyg.iter().map(|u| self.d.gizli.contains_key(&u.ad)).collect();
        let par: Vec<_> = g.par.iter().filter(|p| !gizli[p.2 as usize]).copied().collect();
        let (a, b) = match (par.first(), par.last()) {
            (Some(a), Some(b)) => (a.0 / 3600, (b.1.max(1) - 1) / 3600),
            _ => (9, 18),
        };
        let bas = a.min(24 - 10);
        let son = b.max(bas + 9);
        let n = (son - bas + 1) as f32;
        let boy = (r.height() / n).min(46.0);
        let (x0, en) = (r.left() + 34.0, r.width() - 34.0);
        let renk: Vec<Color32> = g.uyg.iter().map(|u| self.soluk(&u.ad, self.renk(&u.ad))).collect();
        let p = ui.painter();
        let satir = |s: u32| Rect::from_min_size(pos2(x0, r.top() + (s - bas) as f32 * boy), vec2(en, boy - 6.0));
        for s in bas..=son {
            let q = satir(s);
            p.rect_filled(q, 5.0, ton::kart2());
            p.text(pos2(r.left() + 22.0, q.center().y), Align2::RIGHT_CENTER, format!("{s:02}"), yazi(13.5), ton::sonuk());
        }
        for &(x, y, i) in &par {
            for s in x / 3600..=(y.max(1) - 1) / 3600 {
                let q = satir(s);
                let f = |t: u32| x0 + (t.clamp(s * 3600, s * 3600 + 3600) - s * 3600) as f32 / 3600.0 * en;
                let (l, m) = (f(x), f(y));
                let k = Rect::from_min_max(pos2(l, q.top()), pos2(m.max(l + 1.0), q.bottom()));
                p.rect_filled(k, if k.width() > 12.0 { 4.0 } else { 0.0 }, renk[i as usize]);
            }
        }
        if d == self.tarih {
            let t = corseus_ortak::chrono::Timelike::num_seconds_from_midnight(&corseus_ortak::chrono::Local::now());
            if (bas..=son).contains(&(t / 3600)) {
                let q = satir(t / 3600);
                p.vline(x0 + (t % 3600) as f32 / 3600.0 * en, (q.top() - 2.0)..=(q.bottom() + 2.0), Stroke::new(2.0_f32, ton::yazi()));
            }
        }
        let tum = Rect::from_min_size(pos2(x0, r.top()), vec2(en, n * boy));
        let c = ui.interact(tum, Id::new("saatler"), Sense::click());
        if par.is_empty() {
            let m = if d == self.tarih { iki("Kayıt yeni başladı. Çalışmana bak, burası kendiliğinden dolar.", "Recording has just started. Carry on, this fills up by itself.") } else { iki("Bu gün kayıt yok", "Nothing recorded this day") };
            let q = p.layout(m.into(), yazi(15.0), ton::yazi(), 320.0);
            let k = Rect::from_center_size(tum.center(), q.size() + vec2(32.0, 24.0));
            p.rect_filled(k, 8.0, ton::kart());
            p.galley(k.min + vec2(16.0, 12.0), q, ton::yazi());
        }
        let mut sec = None;
        if let Some(q) = c.hover_pos() {
            let s = bas + ((q.y - r.top()) / boy).clamp(0.0, n - 1.0) as u32;
            let t = s * 3600 + ((q.x - x0) / en * 3600.0).clamp(0.0, 3599.0) as u32;
            // İnce parçalara da fareyle değilebilsin.
            let pay = (3600.0 / en * 2.0) as u32;
            if let Some(&(x, y, i)) = par.iter().min_by_key(|p| if p.0 <= t && t <= p.1 { 0 } else { p.0.abs_diff(t).min(p.1.abs_diff(t)) }).filter(|p| p.0 <= t + pay && t <= p.1 + pay) {
                let u = &g.uyg[i as usize];
                if c.clicked() {
                    sec = Some(Some(u.ad.clone()));
                }
                let m = format!("{}\n{} – {}, {}", self.ad(u), saat(x), saat(y), sure(y - x));
                c.on_hover_text_at_pointer(m);
            } else if c.clicked() {
                sec = Some(None);
            }
        }
        if let Some(s) = sec {
            self.sec = if self.sec == s { None } else { s };
        }
    }
    /// Her satır bir gün; tıklanınca o güne gider.
    fn hafta(&mut self, ui: &mut Ui, r: Rect, l: &[NaiveDate], kal: &[Kalem]) {
        let boy = (r.height() / 7.0).min(66.0);
        let en_cok = l.iter().map(|d| self.toplam(*d)).max().unwrap_or(0).max(3600) as f32;
        let (x0, en) = (r.left() + 64.0, r.width() - 64.0);
        for (i, &d) in l.iter().enumerate() {
            let q = Rect::from_min_size(pos2(x0, r.top() + i as f32 * boy), vec2(en, boy - 10.0));
            let c = ui.interact(q.with_min_x(r.left()), Id::new(("gun", d)), Sense::click());
            let ad = format!("{} {}", gun_adi(d), takvim::uzun(d));
            c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, &ad));
            let ileri = d > self.tarih;
            let p = ui.painter();
            p.rect_filled(q, 6.0, if c.hovered() && !ileri { ton::yan() } else { ton::kart2() });
            p.text(pos2(r.left(), q.center().y - 9.0), Align2::LEFT_CENTER, gun_kisa(d), kalin(15.0), if ileri { ton::sonuk() } else { ton::yazi() });
            p.text(pos2(r.left(), q.center().y + 9.0), Align2::LEFT_CENTER, ay_gun(d), ince(12.5), ton::sonuk());
            let t = self.toplam(d);
            if t == 0 {
                continue;
            }
            let g = self.gun(d);
            // Toplam yazısı için sağda yer kalır.
            let alan = en - 104.0;
            let mut x = x0;
            for k in kal {
                let w = g.sure(&k.ad) as f32 / en_cok * alan;
                if w > 0.0 {
                    let s = Rect::from_min_size(pos2(x, q.top()), vec2(w, q.height()));
                    p.rect_filled(s, if w > 10.0 { 4.0 } else { 0.0 }, self.soluk(&k.ad, k.renk));
                    x += w;
                }
            }
            p.text(pos2(x + 10.0, q.center().y), Align2::LEFT_CENTER, sure(t), kalin(14.5), ton::yazi());
            if c.clicked() {
                self.git(d);
                self.d.yaz().hafta = false;
            }
        }
    }
    fn git(&mut self, d: NaiveDate) {
        self.bak = (d < self.tarih).then_some(d);
    }
    fn simge(&mut self, ctx: &egui::Context, k: &Kalem) -> Option<TextureHandle> {
        self.simge.entry(k.ad.clone()).or_insert_with(|| Some(Path::new(&k.yol)).filter(|y| y.is_file()).and_then(|y| surec::simge(y, 32)).map(|s| ctx.load_texture(&k.ad, s, Default::default()))).clone()
    }
    fn liste(&mut self, ui: &mut Ui, kal: &[Kalem], tek_gun: bool) {
        let en_cok = kal.first().map_or(1, |k| k.sure).max(1) as f32;
        let mut degis = false;
        for k in kal {
            let (r, c) = ui.allocate_exact_size(vec2(ui.available_width(), 52.0), Sense::click());
            if !ui.is_rect_visible(r) {
                continue;
            }
            let secili = self.sec.as_ref() == Some(&k.ad);
            c.widget_info(|| WidgetInfo::selected(WidgetType::Button, true, secili, &k.gorunen));
            let t = self.simge(ui.ctx(), k);
            let p = ui.painter();
            if secili || c.hovered() {
                p.rect_filled(r, 8.0, if secili { ton::kart2() } else { ton::kart2().gamma_multiply(0.6) });
            }
            let q = Rect::from_center_size(pos2(r.left() + 24.0, r.center().y), vec2(30.0, 30.0));
            match t {
                Some(t) => {
                    p.image(t.id(), q.shrink(2.0), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
                }
                None => {
                    p.rect_filled(q, 7.0, k.renk);
                    p.text(q.center(), Align2::CENTER_CENTER, k.gorunen.chars().next().unwrap_or('?').to_uppercase().to_string(), kalin(16.0), ton::ustunde(k.renk));
                }
            }
            let x = r.left() + 48.0;
            let sag = r.right() - 40.0;
            let sinir = self.d.sinir.get(&k.ad).copied().filter(|_| tek_gun);
            let asti = sinir.is_some_and(|s| k.sure >= s * 60);
            let m = p.layout_no_wrap(match sinir { Some(s) => format!("{} / {}", sure(k.sure), sure(s * 60)), None => sure(k.sure) }, yazi(14.0), if asti { ton::okunur(ton::renk(0xC8323A), ton::zemin(), 4.5) } else { ton::sonuk() });
            let mx = sag - m.size().x;
            let a = kisalt(p, &k.gorunen, kalin(14.5), ton::yazi(), mx - x - 10.0);
            p.galley(pos2(x, r.top() + 7.0), a, ton::yazi());
            p.galley(pos2(mx, r.top() + 8.0), m, ton::sonuk());
            let cubuk = Rect::from_min_max(pos2(x, r.bottom() - 18.0), pos2(sag, r.bottom() - 10.0));
            p.rect_filled(cubuk, 4.0, ton::kart2());
            p.rect_filled(cubuk.with_max_x(x + (cubuk.width() * k.sure as f32 / en_cok).max(4.0)), 4.0, k.renk);
            let id = Id::new(("pano", &k.ad));
            let kose = Rect::from_center_size(pos2(r.right() - 17.0, r.center().y), vec2(30.0, 30.0));
            let b = tema::ikon_dugme(&mut ui.new_child(UiBuilder::new().max_rect(kose)), "\u{E712}", &ikif!("{} ayarı", "Options for {}", k.gorunen), Tur::Sade, 30.0, false);
            if b.clicked() || c.secondary_clicked() {
                self.ad_yaz = Some((k.ad.clone(), k.gorunen.clone()));
                ui.memory_mut(|m| m.toggle_popup(id));
            } else if c.clicked() {
                self.sec = (!secili).then(|| k.ad.clone());
            }
            // Pano pencerenin sağına taşmasın: düğmenin sağ kenarına yaslanır.
            let yer = ui.interact(Rect::from_min_max(pos2(r.right() - 318.0, kose.top()), kose.max), id.with("yer"), Sense::hover());
            egui::popup_below_widget(ui, id, &yer, egui::PopupCloseBehavior::CloseOnClickOutside, |ui| {
                ui.set_width(292.0);
                degis |= self.pano(ui, k);
            });
        }
        if degis {
            self.kural();
        }
    }
    fn pano(&mut self, ui: &mut Ui, k: &Kalem) -> bool {
        let mut degis = false;
        let baslik = |ui: &mut Ui, m: &str| {
            ui.label(egui::RichText::new(m).font(yazi(13.5)).color(ton::sonuk()));
        };
        egui::Frame::none().inner_margin(8.0).show(ui, |ui| {
            baslik(ui, iki("Adı", "Name"));
            if let Some((_, m)) = self.ad_yaz.as_mut().filter(|x| x.0 == k.ad) {
                if tema::kutu(ui, Id::new("ad"), m, "", 276.0, 40).changed() {
                    let y = m.trim().to_string();
                    let v = self.d.yaz();
                    if y.is_empty() { v.ad.remove(&k.ad) } else { v.ad.insert(k.ad.clone(), y) };
                }
            }
            ui.add_space(6.0);
            baslik(ui, iki("Rengi", "Color"));
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                for (i, r) in RENKLER.iter().enumerate() {
                    let (q, c) = ui.allocate_exact_size(vec2(40.0, 26.0), Sense::click());
                    c.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, ikif!("Renk {}", "Color {}", i + 1)));
                    ui.painter().rect_filled(q, 6.0, ton::renk(*r));
                    if self.d.renk.get(&k.ad) == Some(r) {
                        ui.painter().rect_stroke(q.expand(2.0), 7.0, Stroke::new(2.0_f32, ton::yazi()));
                    }
                    if c.clicked() {
                        self.d.yaz().renk.insert(k.ad.clone(), *r);
                    }
                }
            });
            ui.add_space(6.0);
            baslik(ui, iki("Günde bu kadarı geçince haber ver", "Tell me when a day goes over"));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 5.0;
                let s = self.d.sinir.get(&k.ad).copied().unwrap_or(0);
                for (n, m) in [(0, iki("Yok", "Off")), (30, iki("30 dk", "30 min")), (60, iki("1 sa", "1 h")), (120, iki("2 sa", "2 h")), (240, iki("4 sa", "4 h"))] {
                    if kabuk::cip(ui, m, s == n, 30.0).clicked() {
                        let v = self.d.yaz();
                        if n == 0 { v.sinir.remove(&k.ad) } else { v.sinir.insert(k.ad.clone(), n) };
                        degis = true;
                    }
                }
            });
            ui.add_space(6.0);
            if tema::menu_satiri(ui, "\u{E711}", iki("Bu programı sayma", "Don't count this program"), false).clicked() {
                self.d.yaz().gizli.insert(k.ad.clone(), k.gorunen.clone());
                if self.sec.as_ref() == Some(&k.ad) {
                    self.sec = None;
                }
                degis = true;
                ui.memory_mut(|m| m.close_popup());
            }
        });
        degis
    }
}

impl Uygulama for Program {
    fn her_kare(&mut self, k: &mut Kabuk) {
        self.d.tik(&k.ctx);
        let haber = {
            let mut d = self.iz.d.lock().unwrap();
            if d.surum != self.surum {
                self.surum = d.surum;
                if d.tarih != self.tarih {
                    self.gunler.remove(&self.tarih);
                    self.tarih = d.tarih;
                }
                self.simdi.clone_from(&d.simdi);
                self.bugun.clone_from(&d.gun);
            }
            std::mem::take(&mut d.haber)
        };
        for (a, s) in haber {
            let ad = self.bugun.uyg.iter().find(|u| u.ad == a).map(|u| self.ad(u)).unwrap_or(a);
            let u = sure(s * 60);
            match &k.tepsi {
                Some(t) if !win::gorunur(k.sahip) || !k.ctx.input(|i| i.focused) => t.bildir(&ikif!("{ad}: bugün {u} oldu", "{ad}: {u} today"), iki("Kendine koyduğun süre doldu.", "You reached the limit you set.")),
                _ => k.soyle(ikif!("{ad}: bugün {u} oldu.", "{ad}: {u} today.")),
            }
        }
        let bugunu = k.cevap(1);
        let hepsi = k.cevap(2);
        if bugunu || hepsi {
            let mut d = self.iz.d.lock().unwrap();
            d.gun = Gun::default();
            d.kirli = false;
            d.surum += 1;
            for (_, y) in kayitlar(&self.klasor).into_iter().filter(|x| hepsi || x.0 == self.tarih) {
                let _ = std::fs::remove_file(y);
            }
            drop(d);
            self.gunler.clear();
            self.sec = None;
            k.soyle(iki("Silindi.", "Deleted."));
        }
    }
    fn ciz(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        let r = ui.max_rect();
        ui.painter().rect_filled(r, 0.0, ton::zemin());
        let (x0, x1) = (r.left() + 28.0, r.right() - 26.0);
        let d = self.bak.unwrap_or(self.tarih);
        let hafta = self.d.hafta;
        let pzt = d - Duration::days(d.weekday().num_days_from_monday() as i64);
        let gunler: Vec<NaiveDate> = if hafta { (0..7).map(|i| pzt + Duration::days(i)).collect() } else { vec![d] };
        let onceki: Vec<NaiveDate> = gunler.iter().map(|x| *x - Duration::days(if hafta { 7 } else { 1 })).collect();
        gunler.iter().chain(&onceki).for_each(|d| self.oku(*d));
        let kal = self.topla(&gunler);
        let top: u32 = kal.iter().map(|k| k.sure).sum();
        let bu = if hafta { gunler.contains(&self.tarih) } else { d == self.tarih };

        let baslik = if hafta { if bu { iki("Bu hafta", "This week") } else { iki("Hafta", "Week") } } else { gun_adi(d) };
        ui.painter().text(pos2(x0, r.top() + 22.0), Align2::LEFT_TOP, format!("{baslik} · {}", sure(top)), kalin(27.0), ton::yazi());
        let s = Rect::from_min_size(pos2(x0 - 8.0, r.top() + 62.0), vec2(x1 - x0 + 8.0, 32.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(s).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            let adim = Duration::days(if hafta { 7 } else { 1 });
            if tema::ikon_dugme(ui, ikon::SOL, if hafta { iki("Önceki hafta", "Previous week") } else { iki("Önceki gün", "Previous day") }, Tur::Sade, 30.0, false).clicked() {
                self.git(d - adim);
            }
            let m = if hafta { ikif!("{} – {} {}", "{} – {}, {}", ay_gun(gunler[0]), ay_gun(gunler[6]), gunler[6].year()) } else { takvim::uzun(d) };
            ui.label(egui::RichText::new(m).font(yazi(15.5)).color(ton::yazi()));
            ui.add_enabled_ui(!bu, |ui| {
                if tema::ikon_dugme(ui, ikon::SAG, if hafta { iki("Sonraki hafta", "Next week") } else { iki("Sonraki gün", "Next day") }, Tur::Sade, 30.0, false).clicked() {
                    self.git(d + adim);
                }
            });
            if !bu && tema::dugme(ui, "", iki("Bugün", "Today"), Tur::Sade, 30.0, 0.0).clicked() {
                self.bak = None;
            }
            ui.add_space(12.0);
            let ek = if self.dur && bu {
                iki("Kayıt durdu", "Recording is paused").to_string()
            } else if hafta {
                let e: u32 = onceki.iter().map(|d| self.toplam(*d)).sum();
                let n = gunler.iter().filter(|d| self.toplam(**d) > 0).count().max(1) as u32;
                let o = sure(top / n);
                if e > 0 && !bu { ikif!("Günde ortalama {o}, önceki hafta toplam {}", "{o} a day on average, {} the week before", sure(e)) } else { ikif!("Günde ortalama {o}", "{o} a day on average") }
            } else {
                let g = self.gun(d);
                let (a, b) = en_uzun(g.par.iter().map(|p| (p.0, p.1)));
                if b - a >= 600 { ikif!("En uzun ara vermeden: {} ({} – {})", "Longest stretch without a break: {} ({} – {})", sure(b - a), saat(a), saat(b)) } else { String::new() }
            };
            ui.label(egui::RichText::new(ek).font(yazi(14.0)).color(ton::sonuk()));
        });
        let s = Rect::from_min_max(pos2(x0 + 380.0, r.top() + 18.0), pos2(x1 + 6.0, r.top() + 56.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(s).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            k.ayar_dugmesi(ui, 36.0);
            let (i, m) = if self.dur { (ikon::OYNAT, iki("Kayda devam et", "Resume recording")) } else { (ikon::DURAKLAT, iki("Kaydı duraklat", "Pause recording")) };
            if tema::ikon_dugme(ui, i, m, Tur::Sade, 36.0, self.dur).clicked() {
                self.dur = !self.dur;
                self.kural();
            }
            ui.add_space(6.0);
            for (h, m) in [(true, iki("Hafta", "Week")), (false, iki("Gün", "Day"))] {
                if kabuk::cip(ui, m, hafta == h, 32.0).clicked() {
                    self.d.yaz().hafta = h;
                }
            }
        });

        let orta = x1 - 312.0;
        let sol = Rect::from_min_max(pos2(x0, r.top() + 116.0), pos2(orta - 26.0, r.bottom() - 20.0));
        if hafta {
            self.hafta(ui, sol, &gunler, &kal);
        } else {
            self.saatler(ui, sol, d);
        }
        let sag = Rect::from_min_max(pos2(orta, r.top() + 110.0), pos2(x1 + 8.0, r.bottom() - 14.0));
        ui.allocate_new_ui(UiBuilder::new().max_rect(sag), |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ScrollArea::vertical().id_salt("programlar").auto_shrink(false).show(ui, |ui| self.liste(ui, &kal, !hafta));
        });
    }
    fn ayarlar(&mut self, ui: &mut Ui, k: &mut Kabuk) {
        kabuk::baslik(ui, iki("Kayıt", "Recording"));
        let satir = |ui: &mut Ui, m: &str, l: &[(u32, &str)], v: u32| {
            ui.label(egui::RichText::new(m).font(yazi(15.0)).color(ton::yazi()));
            let mut y = v;
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                for (n, m) in l {
                    if kabuk::cip(ui, m, v == *n, 32.0).clicked() {
                        y = *n;
                    }
                }
            });
            ui.add_space(6.0);
            y
        };
        let b = satir(ui, iki("Dokunmazsan ne zaman dursun", "Stop counting when idle for"), &[(3, iki("3 dk", "3 min")), (10, iki("10 dk", "10 min")), (30, iki("30 dk", "30 min")), (0, iki("Durmasın", "Never"))], self.d.bosta);
        let s = satir(ui, iki("Kayıtlar ne kadar kalsın", "Keep records for"), &[(90, iki("3 ay", "3 months")), (365, iki("1 yıl", "1 year")), (0, iki("Hep", "Forever"))], self.d.sakla);
        if (b, s) != (self.d.bosta, self.d.sakla) {
            let v = self.d.yaz();
            (v.bosta, v.sakla) = (b, s);
            self.kural();
        }
        ui.label(egui::RichText::new(iki("Tam ekran film ve oyun, dokunmasan da sayılır. Yalnız programın adı ve saati yazılır; pencere başlığı, site ve yazdıkların yazılmaz. Kayıt bilgisayarından çıkmaz.", "Full-screen movies and games count even if you touch nothing. Only the program's name and the time are kept, never window titles, sites or what you type. Nothing leaves your computer.")).font(ince(13.0)).color(ton::sonuk()));
        ui.add_space(8.0);
        if !self.d.gizli.is_empty() {
            ui.label(egui::RichText::new(iki("Sayılmayan programlar", "Programs not counted")).font(yazi(15.0)).color(ton::yazi()));
            let mut geri = None;
            ui.horizontal_wrapped(|ui| {
                for (a, m) in &self.d.gizli {
                    if tema::dugme(ui, ikon::EKLE, m, Tur::Yan, 32.0, 0.0).on_hover_text(iki("Yeniden say", "Count again")).clicked() {
                        geri = Some(a.clone());
                    }
                }
            });
            if let Some(a) = geri {
                self.d.yaz().gizli.remove(&a);
                self.kural();
            }
            ui.add_space(8.0);
        }
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if tema::dugme(ui, ikon::SIL, iki("Bugünü sil", "Delete today"), Tur::Yan, 36.0, 0.0).clicked() {
                k.sor(1, iki("Bugünün kaydı silinsin mi?", "Delete today's record?"), iki("Geri alınamaz.", "This can't be undone."), iki("Sil", "Delete"));
            }
            if tema::dugme(ui, ikon::SIL, iki("Hepsini sil", "Delete everything"), Tur::Yan, 36.0, 0.0).clicked() {
                k.sor(2, iki("Bütün günler silinsin mi?", "Delete every day?"), iki("Bütün kayıtlar gider, geri alınamaz.", "All records will be gone. This can't be undone."), iki("Sil", "Delete"));
            }
        });
    }
}