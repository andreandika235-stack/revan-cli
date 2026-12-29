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

fn ps_exe() -> String {
    let sr = env::var("SystemRoot").unwrap_or_else(|_| r"C:\Windows".into());
    let full = format!(r"{}\System32\WindowsPowerShell\v1.0\powershell.exe", sr);
    if Path::new(&full).exists() { full } else { "powershell.exe".into() }
}

fn cmd_backup() {
    let script = r"C:\Users\revan\Documents\SecurityShield\AutoBackup-Local.ps1";
    if !Path::new(script).exists() {
        eprintln!("Error: {} tidak ditemukan.", script);
        std::process::exit(1);
    }
    let out = Command::new(ps_exe())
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

fn cmd_summarize(target_name: Option<&str>) {
    let dir = Path::new(r"C:\Users\revan\Downloads\Jurnal");
    if !dir.exists() {
        eprintln!("Folder Jurnal belum ada: {}", dir.display());
        std::process::exit(1);
    }
    let mut pdfs: Vec<(String, std::path::PathBuf, std::time::SystemTime)> = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for e in entries.flatten() {
            let p = e.path();
            if p.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("pdf")).unwrap_or(false) {
                let name = e.file_name().to_string_lossy().to_string();
                let mtime = e.metadata().and_then(|m| m.modified()).unwrap_or(std::time::UNIX_EPOCH);
                pdfs.push((name, p, mtime));
            }
        }
    }
    pdfs.sort_by(|a, b| b.2.cmp(&a.2));
    let chosen = if let Some(q) = target_name {
        pdfs.into_iter().find(|(n, _, _)| n.to_lowercase().contains(&q.to_lowercase()))
    } else {
        pdfs.into_iter().next()
    };
    let (fname, fpath, _) = match chosen {
        Some(c) => c,
        None => {
            eprintln!("PDF tidak ditemukan di Downloads\\Jurnal.");
            std::process::exit(1);
        }
    };

    println!("Meringkas '{}' dengan Ollama lokal (qwen2.5:1.5b)...", fname);
    let ps = format!(
        r##"
        $env:PATH = "$env:LOCALAPPDATA\Microsoft\WinGet\Links;$env:USERPROFILE\.local\bin;$env:PATH"
        $pdf = '{}'
        $vaultDir = 'C:\Users\revan\Documents\Obsidian Vault\Ringkasan Jurnal'
        New-Item -ItemType Directory -Force -Path $vaultDir | Out-Null
        $text = ''
        if (Get-Command uv -ErrorAction SilentlyContinue) {{
            $text = uv run --with pypdf python -c "import pypdf; r=pypdf.PdfReader(r'$pdf'); print('\n'.join([p.extract_text() or '' for p in r.pages[:4]])[:4500])" 2>$null
        }}
        if ([string]::IsNullOrWhiteSpace($text)) {{ $text = "Judul/File: {}" }}
        $prompt = "Ringkas jurnal berikut dalam Bahasa Indonesia (poin: Tujuan, Metode, Temuan Utama, Kesimpulan) dalam format Markdown singkat:`n`n$text"
        $body = @{{ model = 'qwen2.5:1.5b'; prompt = $prompt; stream = $false }} | ConvertTo-Json -Depth 3
        $res = Invoke-RestMethod -Uri 'http://127.0.0.1:11434/api/generate' -Method Post -Body $body -ContentType 'application/json' -TimeoutSec 120
        $outFile = Join-Path $vaultDir ("{}" -replace '\.pdf$','.md')
        "# Ringkasan: {}`n`n$($res.response)" | Set-Content -Path $outFile -Encoding UTF8
        Write-Output "OK: Tersimpan di $outFile"
        "##,
        fpath.display().to_string().replace("'", "''"),
        fname.replace("'", "''"),
        fname.replace("'", "''"),
        fname.replace("'", "''")
    );
    let out = Command::new(ps_exe())
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => println!("{}", String::from_utf8_lossy(&o.stdout).trim()),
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

fn cmd_zotero_sync() {
    let ps = r##"
        $env:PATH = "$env:LOCALAPPDATA\Microsoft\WinGet\Links;$env:USERPROFILE\.local\bin;$env:PATH"
        $zdb = "$env:USERPROFILE\Zotero\zotero.sqlite"
        if (-not (Test-Path $zdb)) { Write-Output "Database Zotero belum ditemukan di $zdb"; exit 0 }
        $tmp = "$env:TEMP\zotero_ro.sqlite"
        Copy-Item $zdb $tmp -Force
        $outDir = 'C:\Users\revan\Documents\Obsidian Vault\Zotero Literature'
        New-Item -ItemType Directory -Force -Path $outDir | Out-Null
        $py = @"
import sqlite3, os
conn = sqlite3.connect(r'$tmp')
cur = conn.cursor()
q = '''
SELECT i.itemID, COALESCE(v.value, 'Untitled')
FROM items i
JOIN itemData id ON i.itemID = id.itemID
JOIN fields f ON id.fieldID = f.fieldID AND f.fieldName = 'title'
JOIN itemDataValues v ON id.valueID = v.valueID
WHERE i.itemID NOT IN (SELECT itemID FROM deletedItems)
ORDER BY i.dateModified DESC LIMIT 15
'''
rows = cur.execute(q).fetchall()
out = os.path.join(r'$outDir', 'Zotero_Recent_Index.md')
with open(out, 'w', encoding='utf-8') as f:
    f.write('# Zotero Recent Literature\n\n')
    for iid, title in rows:
        f.write(f'- **{title}** (ID: `{iid}`)\n')
print(f'OK: {len(rows)} referensi disinkronkan ke {out}')
"@
        $pyExe = (Get-ChildItem "$env:LOCALAPPDATA\hermes\installs" -Filter "python.exe" -Recurse -ErrorAction SilentlyContinue | Select-Object -First 1).FullName
        if ($pyExe) { & $pyExe -c $py } else { uv run python -c $py }
        Remove-Item $tmp -Force -ErrorAction SilentlyContinue
    "##;
    let out = Command::new(ps_exe())
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => println!("{}", String::from_utf8_lossy(&o.stdout).trim()),
        Ok(o) => eprintln!("ERR: {}", String::from_utf8_lossy(&o.stderr).trim()),
        Err(e) => eprintln!("ERR: {}", e),
    }
}

fn cmd_clean() {
    let ps = r##"
        $removed = 0
        $targets = @("$env:TEMP\*", "$env:APPDATA\Microsoft\Windows\Recent\*")
        foreach ($t in $targets) {
            Get-Item $t -ErrorAction SilentlyContinue | ForEach-Object {
                try { Remove-Item $_.FullName -Recurse -Force -ErrorAction Stop; $removed++ } catch {}
            }
        }
        ipconfig /flushdns | Out-Null
        $stopped = @()
        foreach ($n in @('CrossDeviceService','CompatTelRunner','OneDrive','PowerToys','Widgets','WidgetService')) {
            $p = Get-Process -Name $n -ErrorAction SilentlyContinue
            if ($p) { try { $p | Stop-Process -Force -ErrorAction Stop; $stopped += $n } catch {} }
        }
        Add-Type -TypeDefinition 'using System; using System.Runtime.InteropServices; public class RevanMemTrim { [DllImport("psapi.dll")] public static extern bool EmptyWorkingSet(IntPtr hwProc); }' -ErrorAction SilentlyContinue
        $trimmed = 0
        Get-Process -ErrorAction SilentlyContinue | ForEach-Object {
            try { if ([RevanMemTrim]::EmptyWorkingSet($_.Handle)) { $trimmed++ } } catch {}
        }
        $s = if ($stopped.Count -gt 0) { $stopped -join ', ' } else { 'none' }
        Write-Output "OK: Cleaned $removed temp/recent items, DNS flushed, stopped=[$s], RAM trimmed=$trimmed procs."
    "##;
    let out = Command::new(ps_exe())
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => println!("{}", String::from_utf8_lossy(&o.stdout).trim()),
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

fn cmd_startup() {
    let ps = r##"
        Write-Output "=== HKCU Run ==="
        $hkcu = Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue
        if ($hkcu) { $hkcu.PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' } | ForEach-Object { Write-Output "  $($_.Name) = $($_.Value)" } }
        Write-Output "=== HKLM Run ==="
        $hklm = Get-ItemProperty 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Run' -ErrorAction SilentlyContinue
        if ($hklm) { $hklm.PSObject.Properties | Where-Object { $_.Name -notmatch '^PS' } | ForEach-Object { Write-Output "  $($_.Name) = $($_.Value)" } }
        Write-Output "=== Startup Folder ==="
        Get-ChildItem "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Startup" -File -ErrorAction SilentlyContinue | ForEach-Object { Write-Output "  $($_.Name)" }
    "##;
    let out = Command::new(ps_exe())
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) => println!("{}", String::from_utf8_lossy(&o.stdout).trim()),
        Err(e) => {
            eprintln!("ERR: {}", e);
            std::process::exit(1);
        }
    }
}

fn cmd_organize() {
    let ps = r##"
        $dl = Join-Path $env:USERPROFILE 'Downloads'
        if (-not (Test-Path $dl)) { Write-Output "Folder Downloads tidak ditemukan."; exit 1 }
        $moved = 0
        $skipped = 0
        $files = Get-ChildItem -Path $dl -File -ErrorAction SilentlyContinue
        foreach ($f in $files) {
            if ($f.Name -eq 'desktop.ini') { continue }
            $ext = $f.Extension.ToLowerInvariant()
            $lower = $f.Name.ToLowerInvariant()
            $cat = if ($lower -match 'jurnal|sistemasi') { 'Jurnal' }
                   elseif ($ext -in @('.jpg','.jpeg','.png','.webp','.gif','.bmp','.svg')) { 'Image' }
                   elseif ($ext -in @('.pdf','.doc','.docx','.md','.txt','.rtf','.odt')) { 'Dokumen' }
                   elseif ($ext -in @('.xls','.xlsx','.csv','.ods')) { 'Data & Spreadsheet' }
                   elseif ($ext -in @('.zip','.rar','.7z','.tar','.gz')) { 'Arsip' }
                   elseif ($ext -in @('.mp4','.mkv','.webm','.mov','.avi')) { 'Video' }
                   elseif ($ext -in @('.exe','.msi','.msix')) { 'Aplikasi' }
                   else { 'Lainnya' }
            $destDir = Join-Path $dl $cat
            if (-not (Test-Path $destDir)) { New-Item -ItemType Directory -Path $destDir -Force | Out-Null }
            $target = Join-Path $destDir $f.Name
            if (Test-Path $target) {
                $base = [System.IO.Path]::GetFileNameWithoutExtension($f.Name)
                $i = 1
                do { $target = Join-Path $destDir ("{0}_{1}{2}" -f $base, $i, $f.Extension); $i++ } while (Test-Path $target)
            }
            try { Move-Item -LiteralPath $f.FullName -Destination $target -Force -ErrorAction Stop; $moved++ }
            catch { $skipped++ }
        }
        Write-Output "OK: $moved file dirapikan, $skipped dilewati (sedang dibuka aplikasi lain)."
    "##;
    let out = Command::new(ps_exe())
        .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", ps])
        .creation_flags(CREATE_NO_WINDOW)
        .output();
    match out {
        Ok(o) if o.status.success() => println!("{}", String::from_utf8_lossy(&o.stdout).trim()),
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

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("status") => cmd_status(),
        Some("backup") => cmd_backup(),
        Some("clean") => cmd_clean(),
        Some("startup") => cmd_startup(),
        Some("organize") => cmd_organize(),
        Some("journals") => cmd_journals(),
        Some("summarize") => cmd_summarize(args.get(2).map(|s| s.as_str())),
        Some("zotero-sync") => cmd_zotero_sync(),
        _ => {
            println!("revan-cli v0.5.0 — Rust Bridge untuk Antigravity, Hermes & Dashboard");
            println!("Penggunaan:");
            println!("  revan-cli status             -> Cek CPU, RAM, SSD C:, status Hermes & Backup");
            println!("  revan-cli backup             -> Jalankan backup lokal ke C:\\LocalBackup");
            println!("  revan-cli clean              -> Pangkas RAM + bersihkan temp/recent & DNS cache");
            println!("  revan-cli startup            -> Audit cepat item Startup HKCU/HKLM & folder Startup");
            println!("  revan-cli organize           -> Rapikan otomatis file berantakan di Downloads");
            println!("  revan-cli journals           -> Daftar 10 PDF jurnal terbaru di Downloads\\Jurnal");
            println!("  revan-cli summarize [nama]   -> Ringkas PDF jurnal ke Obsidian Vault (Ollama lokal)");
            println!("  revan-cli zotero-sync        -> Ekspor 15 referensi terbaru Zotero ke Obsidian Vault");
        }
    }
}
