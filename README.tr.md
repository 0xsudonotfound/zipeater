<div align="center">

<img src="assets/zipeater.jpeg" alt="zipeater" width="620" />

# zipeater

**Linux'ta sıkıştırılmış arşivleri çıkarırken işlenen parçaları anında diskten siler.**

[![Platform](https://img.shields.io/badge/platform-Linux-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/0xSudoNotFound/zipeater)
[![Rust](https://img.shields.io/badge/built%20with-Rust-000000?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue?style=for-the-badge)](LICENSE)
[![Version](https://img.shields.io/badge/version-v0.1.0-brightgreen?style=for-the-badge)](https://github.com/0xSudoNotFound/zipeater/releases)

[![🇺🇸 English](https://img.shields.io/badge/README-English-0052B4?style=flat-square)](README.md)

</div>

---

## Neden zipeater?

Normalde `60 GB` yer kaplayacak `30 GB`'lık bir arşivi çıkarmak için toplam `90 GB` boş alan gerekir.  
`zipeater`, Linux'un `fallocate(FALLOC_FL_PUNCH_HOLE | FALLOC_FL_KEEP_SIZE)` sistem çağrısını kullanarak **arşivden çıkarılan kısımları anında diskten siler** ve işlem bitince boşalan arşivi kaldırır.

## Desteklenen Formatlar

| Format | Uzantılar | Şifreli Arşiv Desteği |
| :--- | :--- | :--- |
| **ZIP** | `.zip` | Evet (ZipCrypto & AES-256) |
| **TAR + XZ** | `.tar.xz`, `.txz` | — |
| **TAR + GZIP** | `.tar.gz`, `.tgz` | — |
| **TAR + ZSTD** | `.tar.zst`, `.tzst` | — |
| **TAR** | `.tar` | — |

## Hızlı Kurulum (Tüm Linux Dağıtımları)

```bash
curl -sSf https://raw.githubusercontent.com/0xSudoNotFound/zipeater/main/install.sh | bash
```

Veya Cargo ile:

```bash
cargo install --git https://github.com/0xSudoNotFound/zipeater
```

## Kullanım

```bash
# Doğrudan arşivin bulunduğu klasöre çıkarır (64MB'ta bir arşivi yer)
zipeater arsiv.zip
zipeater arsiv.tar.xz

# Hedef klasör, parça boyutu ve RAM limiti belirleme
zipeater arsiv.zip -o /hedef/klasor --chunk-size 128M --max-ram 16M

# ZIP arşivini değiştirmeden inceleme
zipeater info arsiv.zip

# Diske dokunmadan simülasyon yapma
zipeater arsiv.zip --dry-run

# GitHub üzerinden kendini güncelleme
zipeater --upgrade
```

## Parametreler

| Parametre | Varsayılan | Açıklama |
| :--- | :--- | :--- |
| `-o, --output <DİZİN>` | Arşivin klasörü | Çıkarılacak hedef klasör |
| `-c, --chunk-size <BOYUT>` | `64M` | Diskten silme eşiği |
| `--max-ram <BOYUT>` | `8M` | RAM kopyalama tamponu üst sınırı |
| `-p, --password <ŞİFRE>` | İnteraktif | Şifreli arşiv parolası (verilmezse sorar) |
| `--overwrite` | `false` | Var olan dosyaların üzerine yazar |
| `--dry-run` | `false` | Simülasyon yapar, dosya çıkarmaz/silmez |
| `--keep-empty` | `false` | İçi boşalmış arşivi silmez |
| `--no-punch` | `false` | `fallocate` ile silmeyi devre dışı bırakır |
| `--upgrade` | `false` | `zipeater`'ı GitHub'dan günceller |

## Lisans

MIT — [Atakan Karakuş (0xSudoNotFound)](https://github.com/0xSudoNotFound)
