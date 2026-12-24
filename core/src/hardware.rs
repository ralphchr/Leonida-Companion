//! What this PC has: processor, graphics card and its real memory budget, RAM, page file, screen and drives.
use crate::{Env, Res};
use serde::Serialize;
use std::{mem::size_of, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command};
use windows::{
    core::{Interface, BOOL, HSTRING, PCWSTR, PWSTR},
    Win32::{
        Foundation::*,
        Graphics::{Dxgi::*, Gdi::*},
        Storage::FileSystem::*,
        System::{Diagnostics::ToolHelp::*, SystemInformation::*, Threading::*},
        UI::WindowsAndMessaging::*,
    },
};
use winreg::{enums::*, RegKey};

pub const MB: u64 = 1 << 20;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Vendor {
    Nvidia,
    Amd,
    Intel,
    Other,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Gpu {
    pub name: String,
    pub vendor: Vendor,
    pub vram_mb: u64,
    /// What Windows lets one program use right now. Lower than the card's own memory.
    pub budget_mb: u64,
    /// "RTX 40", "RDNA 3" and so on. Empty when unknown.
    pub family: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Drive {
    pub letter: String,
    pub total_gb: f64,
    pub free_gb: f64,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Hardware {
    pub cpu: String,
    pub cores: u32,
    pub threads: u32,
    pub hybrid: bool,
    pub gpu: Option<Gpu>,
    pub ram_mb: u64,
    pub ram_free_mb: u64,
    pub commit_limit_mb: u64,
    pub commit_free_mb: u64,
    pub pagefile_managed: bool,
    pub pagefile_text: String,
    pub width: u32,
    pub height: u32,
    pub refresh: u32,
    pub aspect: String,
    pub drives: Vec<Drive>,
}

pub fn wide(b: &[u16]) -> String {
    String::from_utf16_lossy(&b[..b.iter().position(|c| *c == 0).unwrap_or(b.len())]).trim().to_string()
}

pub fn gpu_family(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let model = words.windows(2).find(|w| w[0] == "RTX" || w[0] == "RX").map(|w| (w[0], w[1]));
    match model {
        Some(("RTX", m)) if m.len() >= 4 && ["20", "30", "40", "50"].contains(&&m[..2]) => format!("RTX {}", &m[..2]),
        Some(("RX", m)) if m.starts_with('6') => "RDNA 2".into(),
        Some(("RX", m)) if m.starts_with('7') => "RDNA 3".into(),
        Some(("RX", m)) if m.starts_with('9') => "RDNA 4".into(),
        _ => String::new(),
    }
}

/// Read once: asking again wakes a sleeping laptop card, which takes most of a second.
fn gpu() -> Option<Gpu> {
    static CARD: std::sync::Mutex<Option<Gpu>> = std::sync::Mutex::new(None);
    let mut card = CARD.lock().unwrap_or_else(|e| e.into_inner());
    if card.is_none() {
        *card = find_gpu();
    }
    card.clone()
}

/// The card with the most memory of its own, which is the one the game should run on.
fn find_gpu() -> Option<Gpu> {
    unsafe {
        let f: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut best: Option<(IDXGIAdapter1, DXGI_ADAPTER_DESC1)> = None;
        for i in 0.. {
            let Ok(a) = f.EnumAdapters1(i) else { break };
            let Ok(d) = a.GetDesc1() else { continue };
            let software = d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0;
            if !software && best.as_ref().is_none_or(|b| d.DedicatedVideoMemory > b.1.DedicatedVideoMemory) {
                best = Some((a, d));
            }
        }
        let (a, d) = best?;
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        if let Ok(a3) = a.cast::<IDXGIAdapter3>() {
            let _ = a3.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &mut info);
        }
        let name = wide(&d.Description);
        Some(Gpu {
            family: gpu_family(&name),
            vendor: match d.VendorId {
                0x10de => Vendor::Nvidia,
                0x1002 | 0x1022 => Vendor::Amd,
                0x8086 => Vendor::Intel,
                _ => Vendor::Other,
            },
            vram_mb: d.DedicatedVideoMemory as u64 / MB,
            budget_mb: info.Budget / MB,
            name,
        })
    }
}

/// `(cores, has two kinds of core)`
fn cores() -> (u32, bool) {
    unsafe {
        let mut len = 0;
        let _ = GetLogicalProcessorInformationEx(RelationProcessorCore, None, &mut len);
        let mut buf = vec![0u64; (len as usize).div_ceil(8)];
        let first = buf.as_mut_ptr().cast::<u8>();
        if GetLogicalProcessorInformationEx(RelationProcessorCore, Some(first.cast()), &mut len).is_err() {
            return (0, false);
        }
        let (mut at, mut n, mut classes) = (0, 0, vec![]);
        while at < len as usize {
            let e = &*first.add(at).cast::<SYSTEM_LOGICAL_PROCESSOR_INFORMATION_EX>();
            classes.push(e.Anonymous.Processor.EfficiencyClass);
            n += 1;
            at += e.Size as usize;
        }
        classes.sort_unstable();
        classes.dedup();
        (n, classes.len() > 1)
    }
}

pub fn aspect(w: u32, h: u32) -> String {
    if h == 0 {
        return String::new();
    }
    let r = f64::from(w) / f64::from(h);
    [(16.0 / 9.0, "16:9"), (1.6, "16:10"), (64.0 / 27.0, "21:9"), (43.0 / 18.0, "21:9"), (32.0 / 9.0, "32:9"), (1.5, "3:2"), (4.0 / 3.0, "4:3")]
        .iter()
        .find(|(a, _)| (a - r).abs() < 0.02)
        .map_or(format!("{w}:{h}"), |a| a.1.into())
}

fn screen() -> (u32, u32, u32) {
    let mut m = DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() };
    unsafe {
        let _ = EnumDisplaySettingsW(PCWSTR::null(), ENUM_CURRENT_SETTINGS, &mut m);
    }
    (m.dmPelsWidth, m.dmPelsHeight, m.dmDisplayFrequency)
}

/// Reads the `PagingFiles` setting: `(Windows manages it, plain words)`.
pub fn pagefile(entries: &[String]) -> (bool, String) {
    let used: Vec<&String> = entries.iter().filter(|e| !e.trim().is_empty()).collect();
    if used.is_empty() {
        return (false, "Turned off".into());
    }
    let managed = used.iter().any(|e| e.starts_with('?') || e.trim_end().ends_with(" 0 0"));
    if managed {
        return (true, "Managed by Windows".into());
    }
    (false, format!("Set by hand: {}", used.iter().map(|e| e.as_str()).collect::<Vec<_>>().join(", ")))
}

pub fn free_bytes(p: &Path) -> Res<(u64, u64)> {
    let mut at = p.to_path_buf();
    while !at.exists() {
        if !at.pop() {
            return Err(format!("{} is on a drive that does not exist.", p.display()));
        }
    }
    let (mut free, mut total) = (0, 0);
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(at.as_path()), Some(&mut free), Some(&mut total), None) }
        .map_err(|e| format!("Could not read free space of {}: {e}", at.display()))?;
    Ok((free, total))
}

pub fn drives() -> Vec<Drive> {
    let mask = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|i| mask & (1 << i) != 0)
        .map(|i| format!("{}:", (b'A' + i) as char))
        // 3 is DRIVE_FIXED: no USB sticks, network shares or discs.
        .filter(|l| unsafe { GetDriveTypeW(&HSTRING::from(format!("{l}\\"))) } == 3)
        .filter_map(|letter| {
            let (free, total) = free_bytes(Path::new(&format!("{letter}\\"))).ok()?;
            let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
            Some(Drive { letter, total_gb: gb(total), free_gb: gb(free) })
        })
        .collect()
}

pub fn read() -> Hardware {
    let hklm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let cpu = hklm
        .open_subkey(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0")
        .and_then(|k| k.get_value::<String, _>("ProcessorNameString"))
        .unwrap_or_default();
    let paging: Vec<String> = hklm
        .open_subkey(r"SYSTEM\CurrentControlSet\Control\Session Manager\Memory Management")
        .and_then(|k| k.get_value("PagingFiles"))
        .unwrap_or_default();
    let mut m = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    let _ = unsafe { GlobalMemoryStatusEx(&mut m) };
    let (cores, hybrid) = cores();
    let (width, height, refresh) = screen();
    let (pagefile_managed, pagefile_text) = pagefile(&paging);
    Hardware {
        cpu: cpu.trim().into(),
        cores,
        threads: unsafe { GetActiveProcessorCount(ALL_PROCESSOR_GROUPS) },
        hybrid,
        gpu: gpu(),
        ram_mb: m.ullTotalPhys / MB,
        ram_free_mb: m.ullAvailPhys / MB,
        commit_limit_mb: m.ullTotalPageFile / MB,
        commit_free_mb: m.ullAvailPageFile / MB,
        pagefile_managed,
        pagefile_text,
        aspect: aspect(width, height),
        width,
        height,
        refresh,
        drives: drives(),
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Proc {
    pub pid: u32,
    pub name: String,
    #[serde(skip)]
    pub path: Option<PathBuf>,
    #[serde(skip)]
    pub started: f64,
}

/// Running programs whose file name passes `want` (given in lower case).
pub fn processes(want: &dyn Fn(&str) -> bool) -> Vec<Proc> {
    let mut out = vec![];
    unsafe {
        let Ok(snap) = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) else { return out };
        let mut e = PROCESSENTRY32W { dwSize: size_of::<PROCESSENTRY32W>() as u32, ..Default::default() };
        let mut more = Process32FirstW(snap, &mut e).is_ok();
        while more {
            let name = wide(&e.szExeFile);
            if want(&name.to_lowercase()) {
                let mut p = Proc { pid: e.th32ProcessID, name, path: None, started: 0.0 };
                if let Ok(h) = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, p.pid) {
                    let mut buf = [0u16; 1024];
                    let mut n = buf.len() as u32;
                    if QueryFullProcessImageNameW(h, PROCESS_NAME_WIN32, PWSTR(buf.as_mut_ptr()), &mut n).is_ok() {
                        p.path = Some(wide(&buf[..n as usize]).into());
                    }
                    let mut t = [FILETIME::default(); 4];
                    let [a, b, c, d] = &mut t;
                    if GetProcessTimes(h, a, b, c, d).is_ok() {
                        let ticks = (u64::from(t[0].dwHighDateTime) << 32) | u64::from(t[0].dwLowDateTime);
                        p.started = ticks as f64 / 1e7 - 11_644_473_600.0;
                    }
                    let _ = CloseHandle(h);
                }
                out.push(p);
            }
            more = Process32NextW(snap, &mut e).is_ok();
        }
        let _ = CloseHandle(snap);
    }
    out
}

/// Asks the windows of these programs to close, the same as clicking X. Never forces anything.
pub fn close_politely(pids: &[u32]) {
    unsafe extern "system" fn each(w: HWND, l: LPARAM) -> BOOL {
        let pids = &*(l.0 as *const &[u32]);
        let mut pid = 0;
        GetWindowThreadProcessId(w, Some(&mut pid));
        if pids.contains(&pid) && IsWindowVisible(w).as_bool() {
            let _ = PostMessageW(Some(w), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
        true.into()
    }
    let _ = unsafe { EnumWindows(Some(each), LPARAM(&raw const pids as isize)) };
}

/// A command that never flashes a console window.
pub fn hidden(program: &str) -> Command {
    let mut c = Command::new(program);
    c.creation_flags(0x0800_0000);
    c
}

/// Hands the page file back to Windows. Shows the Windows permission prompt.
pub fn manage_pagefile(env: &Env) -> Res<()> {
    if env.is_sandbox() {
        return Err("Not available in the sandbox.".into());
    }
    let before = read().pagefile_text;
    crate::backup::create(env, "Page file", &[crate::backup::Save::Note(format!("Page file before: {before}"))])?;
    let inner = "Get-CimInstance Win32_ComputerSystem | Set-CimInstance -Property @{AutomaticManagedPagefile=$true}";
    let outer = format!("$p = Start-Process powershell -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList '-NoProfile','-Command','{inner}'; exit $p.ExitCode");
    let done = hidden("powershell").args(["-NoProfile", "-Command", &outer]).status().map_err(|e| e.to_string())?;
    if done.success() && read().pagefile_managed {
        return Ok(());
    }
    Err("Windows did not change the page file. The permission prompt may have been declined.".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_shapes() {
        assert_eq!(gpu_family("NVIDIA GeForce RTX 4050 Laptop GPU"), "RTX 40");
        assert_eq!(gpu_family("AMD Radeon RX 7900 XTX"), "RDNA 3");
        assert_eq!(gpu_family("NVIDIA RTX A2000"), "");
        assert_eq!(aspect(1920, 1080), "16:9");
        assert_eq!(aspect(1680, 1050), "16:10");
        assert_eq!(aspect(3440, 1440), "21:9");
    }

    #[test]
    fn pagefile_words() {
        let p = |s: &str| pagefile(&[s.to_string()]);
        assert!(p(r"?:\pagefile.sys").0);
        assert!(p(r"C:\pagefile.sys 0 0").0);
        assert!(!p(r"C:\pagefile.sys 4096 8192").0);
        assert_eq!(pagefile(&[]).1, "Turned off");
    }

    #[test]
    fn reads_this_pc() {
        let h = read();
        assert!(h.threads > 0 && h.cores > 0 && h.ram_mb > 0 && !h.drives.is_empty());
        let me = std::env::current_exe().unwrap();
        let name = me.file_name().unwrap().to_string_lossy().to_lowercase();
        let p = processes(&|n| n == name);
        assert!(p.iter().any(|p| p.pid == std::process::id() && p.started > 1.7e9 && p.path.is_some()));
    }
}
