//! Bir günün kaydı: hangi program, saat kaçtan kaça.

use corseus_ortak::{chrono::NaiveDate, ikif, serde_json};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct Uyg {
    /// Program dosyasının küçük harfli adı; aynı program sürüm değiştirse de aynı kalır.
    pub ad: String,
    pub yol: String,
    pub gorunen: String,
}
#[derive(Serialize, Deserialize, Default, Clone, Debug, PartialEq)]
#[serde(default)]
pub struct Gun {
    pub uyg: Vec<Uyg>,
    /// Başlangıç ve bitiş saniyesi, program sırası.
    pub par: Vec<(u32, u32, u16)>,
}
impl Gun {
    pub fn yol(k: &Path, d: NaiveDate) -> PathBuf {
        k.join(format!("{}.json", d.format("%Y-%m-%d")))
    }
    pub fn oku(k: &Path, d: NaiveDate) -> Option<Gun> {
        let mut g: Gun = serde_json::from_slice(&std::fs::read(Self::yol(k, d)).ok()?).ok()?;
        let n = g.uyg.len();
        g.par.retain(|p| (p.2 as usize) < n && p.0 <= p.1 && p.1 <= 86400);
        Some(g)
    }
    /// `bas`..`son` arasını `u` programına yazar; önceki parçanın devamıysa onu uzatır.
    pub fn ekle(&mut self, u: &Uyg, bas: u32, son: u32) {
        let i = match self.uyg.iter().position(|x| x.ad == u.ad) {
            Some(i) => {
                if self.uyg[i].yol != u.yol {
                    self.uyg[i] = u.clone();
                }
                i
            }
            None => {
                self.uyg.push(u.clone());
                self.uyg.len() - 1
            }
        } as u16;
        match self.par.last_mut() {
            Some(p) if p.2 == i && p.1 + 1 >= bas => p.1 = son,
            _ => self.par.push((bas, son, i)),
        }
    }
    pub fn sure(&self, ad: &str) -> u32 {
        let Some(i) = self.uyg.iter().position(|x| x.ad == ad) else { return 0 };
        self.par.iter().filter(|p| p.2 as usize == i).map(|p| p.1 - p.0).sum()
    }
}
/// Ara vermeden geçen en uzun süre: 5 dakikadan kısa boşluklar ara sayılmaz.
pub fn en_uzun(par: impl Iterator<Item = (u32, u32)>) -> (u32, u32) {
    let (mut en, mut b) = ((0, 0), None::<(u32, u32)>);
    for (x, y) in par {
        b = Some(match b {
            Some((s, e)) if x <= e + 300 => (s, y.max(e)),
            _ => (x, y),
        });
        if let Some(b) = b.filter(|b| b.1 - b.0 > en.1 - en.0) {
            en = b;
        }
    }
    en
}
pub fn sure(sn: u32) -> String {
    let (s, d) = (sn / 3600, sn % 3600 / 60);
    if sn < 60 {
        ikif!("{sn} sn", "{sn} sec")
    } else if s == 0 {
        ikif!("{d} dk", "{d} min")
    } else if d == 0 {
        ikif!("{s} sa", "{s} h")
    } else {
        ikif!("{s} sa {d} dk", "{s} h {d} min")
    }
}
pub fn saat(sn: u32) -> String {
    format!("{:02}:{:02}", sn / 3600 % 24, sn % 3600 / 60)
}

#[cfg(test)]
mod test {
    use super::*;
    fn u(a: &str) -> Uyg {
        Uyg { ad: a.into(), yol: a.into(), gorunen: a.into() }
    }
    #[test]
    fn ekleme() {
        let mut g = Gun::default();
        g.ekle(&u("a"), 10, 12);
        g.ekle(&u("a"), 12, 14);
        g.ekle(&u("b"), 14, 16);
        g.ekle(&u("a"), 16, 18);
        g.ekle(&u("a"), 30, 32);
        assert_eq!(g.par, [(10, 14, 0), (14, 16, 1), (16, 18, 0), (30, 32, 0)]);
        assert_eq!((g.sure("a"), g.sure("b"), g.sure("c")), (8, 2, 0));
    }
    #[test]
    fn ara() {
        assert_eq!(en_uzun([(0, 100), (200, 900), (1300, 1400)].into_iter()), (0, 900));
        assert_eq!(en_uzun([].into_iter()), (0, 0));
    }
}