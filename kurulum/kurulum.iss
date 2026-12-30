; Ekran Günlüğü kurulum programı: ISCC /DKaynak=<release klasörü> kurulum.iss
#define Ad "Ekran Günlüğü"
#define Kimlik "CB251241-C4E6-5EFF-A749-8D90C4930C4D"
#define Exe "EkranGunlugu.exe"
#ifndef Kaynak
  #define Kaynak SourcePath + "..\target\release"
#endif
#define Surum GetStringFileInfo(Kaynak + "\" + Exe, "ProductVersion")
#define Site "https://github.com/mstfb1459-bit/ekran-gunlugu"
#ifndef Cikti
  #define Cikti SourcePath + "..\indir"
#endif
#define CiktiAdi "EkranGunlugu-Setup"
#define Simge SourcePath + "logo.ico"
#define Resim SourcePath + "logo.png"
#define YanResim SourcePath + "yan.png"
#define Kilit "Local\Corseus.EkranGunlugu"
#define Veri "{localappdata}\Corseus\EkranGunlugu"

#include "sablon.iss"

[Files]
Source: "{#Kaynak}\{#Exe}"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "Corseus EkranGunlugu"; Flags: uninsdeletevalue
