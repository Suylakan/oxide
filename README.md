# Oxide

Rust ile yazılmış, Windows için hafif bir web tarayıcısı. Sayfaları Windows'un WebView2 bileşeniyle gösterir; sekmeler, reklam engelleme, vekil sunucu yönlendirmesi ve bellek yönetimi gibi tarayıcı özellikleri bu depodaki Rust kodundadır.

## Özellikler

- **Sekmeler:** uyku modu, sekme arama, yan yana görünüm, çalışma alanları, oturum geri yükleme
- **Reklam ve izleyici engelleme:** yerleşik liste, özel filtreler, site bazında izin
- **Kaynak sınırlama:** RAM, işlemci ve ağ hızı için sınırlar; arka plan sekmelerini askıya alma
- **Vekil sunucu yönlendirmesi (arayüzde "VPN"):** kendi SOCKS5 ya da HTTP sunucunuz veya otomatik bulunan sunucular
- **Profiller ve gizli pencere**
- **Araçlar:** komut paleti, notlar, okuma listesi, indirme yöneticisi, kaynak görüntüleme, geliştirici araçları
- **Arama:** Google, DuckDuckGo, Bing, Brave ve özel arama motorları
- **Temalar:** `dark`, `light`, `midnight`, `gx-crimson`, `gx-violet`, `gx-cyber`, `gx-subzero`

## Gereksinimler

- Windows 10 ya da 11
- [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) (Windows 11'de hazır gelir)
- Derlemek için Rust 1.85 ya da üstü (2024 edition)

## Derleme ve kurulum

```powershell
cargo build --release
```

Çıktı: `target\release\oxide.exe`. İsterseniz Başlat menüsü ve masaüstü kısayollarını ekleyip Oxide'ı Windows'a tarayıcı olarak tanıtabilirsiniz:

```powershell
powershell -ExecutionPolicy Bypass -File scripts\install.ps1
```

Masaüstü kısayolu istemiyorsanız `-NoDesktop`, kaldırmak için `-Uninstall` ekleyin.

## Komut satırı

| Seçenek | İşlev |
|---|---|
| `oxide <url>` | Adresi açar |
| `--incognito` | Gizli pencere açar |
| `--new-window` | Yeni pencere açar |
| `--profile <ad>` | Belirtilen profille başlatır |
| `--register-default` | Oxide'ı Windows'a tarayıcı olarak tanıtır |
| `--unregister-default` | Bu kaydı kaldırır |

## Kısayollar

| Kısayol | İşlev |
|---|---|
| `Ctrl+T` / `Ctrl+W` | Sekme aç / kapat |
| `Ctrl+Shift+T` | Kapatılan sekmeyi geri aç |
| `Ctrl+Shift+N` | Gizli pencere |
| `Ctrl+Shift+A` | Sekmelerde ara |
| `Ctrl+Shift+S` | Yan yana görünüm |
| `Ctrl+Shift+P` | Komut paleti |
| `Ctrl+L` | Adres çubuğu |
| `Ctrl+F` | Sayfada bul |
| `Ctrl+D` / `Ctrl+H` / `Ctrl+J` | Yer imi / geçmiş / indirmeler |
| `Ctrl+Shift+Space` | Panik tuşu: sekmeleri gizler, güvenli sayfaya geçer |
| `F11` / `F12` | Tam ekran / geliştirici araçları |

Tam liste tarayıcıdaki `oxide://shortcuts` sayfasındadır.

## Veriler ve güvenlik

Ayarlar, geçmiş, yer imleri ve oturum `%LOCALAPPDATA%\oxide` klasöründe JSON dosyaları olarak tutulur.

- **Kayıtlı şifreler Windows hesabınıza bağlı olarak şifrelenir (DPAPI).** `passwords.json` başka bir bilgisayara ya da Windows hesabına kopyalanırsa şifreler çözülemez. Site ve kullanıcı adları ise bu dosyada açık durur.
  - Ana parola yoktur: sizin Windows hesabınızla çalışan her program şifreleri çözebilir. Önemli hesaplar için ayrı bir şifre yöneticisi kullanın.
  - Windows'u yeniden kurarsanız ya da bilgisayar değiştirirseniz kayıtlı şifreler açılamaz; öncesinde `oxide://passwords` sayfasından kopyalayın.
  - Eski sürümlerin zayıf biçimdeki kayıtları (`ox1:`) okunmaya devam eder ve kasadaki ilk değişiklikte yeni biçime (`ox2:`) geçer. O zamana kadar dosyaya erişebilen biri bu kayıtları çözebilir.
- **"VPN" özelliği tam bir VPN değildir.** Yalnızca tarayıcı trafiğini bir vekil sunucudan geçirir. Kendi sunucunuzu girmezseniz ProxyScrape listesindeki herkese açık sunucular kullanılır; bunları kimin işlettiği bilinmez. Hassas işlemlerde kendi sunucunuzu kullanın.

## Proje yapısı

| Dosya | İçerik |
|---|---|
| `src/main.rs` | Pencere, sekmeler ve olay döngüsü |
| `src/ui.rs` | Tarayıcı arayüzü |
| `src/pages.rs` | `oxide://` iç sayfaları |
| `src/adblock.rs` | Reklam ve izleyici engelleme |
| `src/vpn.rs` | Yerel vekil sunucu ve hız sınırlama |
| `src/storage.rs` | Ayarlar, geçmiş, yer imleri, şifreler |
| `src/system.rs` | Windows kaydı, profiller, bellek ölçümü, notlar |
| `src/url_util.rs` | Adres çözümleme ve arama motorları |

Testler: `cargo test`

## Lisans

[GPL-3.0](LICENSE)
