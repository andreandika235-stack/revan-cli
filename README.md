# revan-cli

Native Rust CLI (< 600 KB) untuk pemantauan sistem lokal, backup otomatis, dan kurasi jurnal PDF — dirancang sebagai jembatan kerja antara **Antigravity**, **Hermes Agent**, dan **Local Dashboard**.

## Fitur Utama
- `revan-cli status` — Memantau CPU, RAM, kapasitas SSD `C:`, status Hermes Agent, & direktori backup.
- `revan-cli backup` — Menjalankan backup lokal 1-klik ke `C:\LocalBackup`.
- `revan-cli journals` — Menampilkan 10 PDF jurnal terbaru dari `Downloads\Jurnal`.
- `revan-cli summarize [nama]` — Meringkas PDF jurnal menggunakan **Ollama lokal (`qwen2.5:1.5b`)** langsung ke `Obsidian Vault\Ringkasan Jurnal\`.

## Build
```bash
cargo build --release
```
