# revan-cli

![Rust CI](https://github.com/andreandika235-stack/revan-cli/actions/workflows/ci.yml/badge.svg)

Native Rust CLI (< 600 KB) untuk pemantauan sistem lokal, backup otomatis, sinkronisasi Zotero, dan kurasi jurnal PDF — dirancang sebagai jembatan kerja antara **Antigravity**, **Hermes Agent**, dan **Local Dashboard**.

## Fitur Utama (`v0.3.0`)
- `revan-cli status` — Memantau CPU, RAM, kapasitas SSD `C:`, status Hermes Agent, & direktori backup.
- `revan-cli backup` — Menjalankan backup lokal 1-klik ke `C:\LocalBackup`.
- `revan-cli journals` — Menampilkan 10 PDF jurnal terbaru dari `Downloads\Jurnal`.
- `revan-cli summarize [nama]` — Meringkas PDF jurnal menggunakan **Ollama lokal (`qwen2.5:1.5b`)** langsung ke `Obsidian Vault\Ringkasan Jurnal\`.
- `revan-cli zotero-sync` — Mengekspor 15 referensi literatur terbaru dari SQLite **Zotero** langsung ke `Obsidian Vault\Zotero Literature\`.

## Build
```bash
cargo build --release
```
