use std::env;
use std::fs;
use std::os::windows::process::CommandExt;
use std::path::Path;
use std::process::Command;
use sysinfo::{Disks, System};

const CREATE_NO_WINDOW: u32 = 0x08000000;

fn cmd_status() {
    let mut sys = System::new_all();
    sys.refresh_cpu_usage();
    std::thread::sleep(std::time::Duration::from_millis(100));
    sys.refresh_cpu_usage();
    sys.refresh_memory();

    let cpu = (sys.global_cpu_usage() * 10.0).round() / 10.0;
    let mem_used = (sys.used_memory() as f64 / 1_073_741_824.0 * 100.0).round() / 100.0;
    let mem_tot = (sys.total_memory() as f64 / 1_073_741_824.0 * 100.0).round() / 100.0;

    let disks = Disks::new_with_refreshed_list();
    let (mut dfree, mut dtot) = (0.0, 0.0);
    for d in disks.list() {
        if d.mount_point().to_string_lossy().starts_with("C:") {
            dtot = (d.total_space() as f64 / 1_073_741_824.0 * 100.0).round() / 100.0;
            dfree = (d.available_space() as f64 / 1_073_741_824.0 * 100.0).round() / 100.0;
            break;
        }
    }

    let hermes_running = sys
        .processes()
        .values()
        .any(|p| p.name().to_string_lossy().to_lowercase().contains("hermes"));

    let backup_ok = Path::new(r"C:\LocalBackup").exists();

    println!("=== REVAN SYSTEM STATUS ===");
    println!("CPU       : {:.1}%", cpu);
    println!("RAM       : {:.2} / {:.2} GB", mem_used, mem_tot);
    println!("SSD C:    : {:.2} GB free / {:.2} GB", dfree, dtot);
    println!("Hermes    : {}", if hermes_running { "ACTIVE" } else { "IDLE" });
    println!("BackupDir : {}", if backup_ok { "READY (C:\\LocalBackup)" } else { "MISSING" });
}

fn cmd_backup() {
    let script = r"C:\Users\revan\Documents\SecurityShield\AutoBackup-Local.ps1";
    if !Path::new(script).exists() {
        eprintln!("Error: {} tidak ditemukan.", script);
        std::process::exit(1);
    }
    let out = Command::new("powershell.exe")
        .args(["-NoProfile", "-ExecutionPolicy", "Bypass", "-File", script])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => println!("OK: Backup lokal ke C:\\LocalBackup selesai."),
        Ok(o) => {
            eprintln!("ERR: {}", String::from_utf8_lossy(&o.stderr).trim());
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("ERR: {}", e);
            std::process::exit(1);
        }
    }
}

fn cmd_journals() {
    let dir = Path::new(r"C:\Users\revan\Downloads\Jurnal");
    if !dir.exists() {
        println!("Folder Jurnal belum ada: {}", dir.display());
        return;
    }
    let mut pdfs: Vec<(String, std::time::SystemTime)> = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("pdf")).unwrap_or(false) {
                let name = e.file_name().to_string_lossy().to_string();
                let mtime = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                pdfs.push((name, mtime));
            }
        }
    }
    pdfs.sort_by(|a, b| b.1.cmp(&a.1));
    println!("Total PDF di Downloads\\Jurnal: {}", pdfs.len());
    for (i, (name, _)) in pdfs.into_iter().take(10).enumerate() {
        println!("{}. {}", i + 1, name);
    }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("status") => cmd_status(),
        Some("backup") => cmd_backup(),
        Some("journals") => cmd_journals(),
        _ => {
            println!("revan-cli v0.1.0 — Rust Bridge untuk Antigravity, Hermes & Dashboard");
            println!("Penggunaan:");
            println!("  revan-cli status    -> Cek CPU, RAM, SSD C:, status Hermes & Backup");
            println!("  revan-cli backup    -> Jalankan backup lokal ke C:\\LocalBackup");
            println!("  revan-cli journals  -> Daftar 10 PDF jurnal terbaru di Downloads\\Jurnal");
        }
    }
}
