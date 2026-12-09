#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
// SigmaOS-inxi - System Information Tool component
// inxi-style comprehensive system info reporter for SigmaOS,
// SigmaOS-native component's inxi package.

use std::collections::HashMap;
use std::fmt;

// ============================================================================
// SYSTEM INFO
// ============================================================================

/// CPU information
#[derive(Debug, Clone, Default)]
pub struct CpuInfo {
    pub model: String,
    pub cores: u32,
    pub threads: u32,
    pub mhz: u32,
    pub cache_l1: u32, // KB
    pub cache_l2: u32, // KB
    pub cache_l3: u32, // MB
    pub flags: Vec<String>,
    pub virtualization: bool,
    pub governor: String,
}

impl CpuInfo {
    pub fn cpu_count(&self) -> u32 {
        self.cores
    }
    pub fn thread_count(&self) -> u32 {
        self.threads
    }
    pub fn has_flag(&self, flag: &str) -> bool {
        self.flags.iter().any(|f| f == flag)
    }
    pub fn supports(&self, feature: &str) -> bool {
        self.has_flag(feature)
    }
}

/// Memory information
#[derive(Debug, Clone, Default)]
pub struct MemInfo {
    pub total_kb: u64,
    pub used_kb: u64,
    pub free_kb: u64,
    pub buffers_kb: u64,
    pub cached_kb: u64,
    pub swap_total_kb: u64,
    pub swap_used_kb: u64,
    pub swap_free_kb: u64,
}

impl MemInfo {
    pub fn total_mb(&self) -> u64 {
        self.total_kb / 1024
    }
    pub fn used_mb(&self) -> u64 {
        self.used_kb / 1024
    }
    pub fn free_mb(&self) -> u64 {
        self.free_kb / 1024
    }
    pub fn usage_percent(&self) -> f64 {
        if self.total_kb == 0 {
            return 0.0;
        }
        self.used_kb as f64 / self.total_kb as f64 * 100.0
    }
    pub fn swap_usage_percent(&self) -> f64 {
        if self.swap_total_kb == 0 {
            return 0.0;
        }
        self.swap_used_kb as f64 / self.swap_total_kb as f64 * 100.0
    }
}

/// Disk/partition info
#[derive(Debug, Clone)]
pub struct DiskInfo {
    pub device: String,
    pub model: String,
    pub size_bytes: u64,
    pub used_bytes: u64,
    pub free_bytes: u64,
    pub filesystem: String,
    pub mountpoint: String,
    pub rotational: bool, // HDD vs SSD
}

impl DiskInfo {
    pub fn usage_percent(&self) -> f64 {
        if self.size_bytes == 0 {
            return 0.0;
        }
        self.used_bytes as f64 / self.size_bytes as f64 * 100.0
    }
    pub fn is_ssd(&self) -> bool {
        !self.rotational
    }
}

/// GPU info
#[derive(Debug, Clone)]
pub struct GpuInfo {
    pub vendor: String, // "NVIDIA", "AMD", "Intel"
    pub model: String,
    pub driver: String,
    pub vram_mb: u32,
    pub pci_id: String,
}

/// Network interface info
#[derive(Debug, Clone)]
pub struct NetInfo {
    pub name: String,
    pub mac: String,
    pub ipv4: Option<String>,
    pub ipv6: Option<String>,
    pub state: NetState,
    pub speed_mbps: Option<u32>,
    pub is_wireless: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NetState {
    Up,
    Down,
    Unknown,
}

/// Battery info
#[derive(Debug, Clone)]
pub struct BatteryInfo {
    pub present: bool,
    pub capacity_percent: u8,
    pub status: BatteryStatus,
    pub time_remaining_min: Option<u32>,
    pub model: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatteryStatus {
    Charging,
    Discharging,
    Full,
    Unknown,
}

/// OS/Kernel info
#[derive(Debug, Clone, Default)]
pub struct OsInfo {
    pub name: String, // "SigmaOS"
    pub version: String,
    pub kernel: String,
    pub kernel_release: String,
    pub arch: String,
    pub hostname: String,
    pub uptime_seconds: u64,
    pub boot_time_ms: u64,
}

/// Display server info
#[derive(Debug, Clone)]
pub struct DisplayInfo {
    pub server: String,     // "Wayland", "X11"
    pub compositor: String, // "Hyprland", "GNOME", "KDE"
    pub resolution: String,
    pub refresh_hz: u32,
}

// ============================================================================
// SYSTEM REPORT
// ============================================================================

/// Complete system information report
#[derive(Debug, Clone, Default)]
pub struct SystemReport {
    pub cpu: CpuInfo,
    pub mem: MemInfo,
    pub disks: Vec<DiskInfo>,
    pub gpus: Vec<GpuInfo>,
    pub network: Vec<NetInfo>,
    pub battery: Option<BatteryInfo>,
    pub os: OsInfo,
    pub display: Option<DisplayInfo>,
}

impl SystemReport {
    /// Collect live system info from /proc, /sys, /etc.
    ///
    /// Every probe degrades gracefully: missing files or permission
    /// errors leave the corresponding section at defaults rather than
    /// failing the whole report (matches inxi's tolerant behavior).
    pub fn collect() -> Self {
        Self {
            cpu: collect_cpu(),
            mem: collect_mem(),
            disks: collect_disks(),
            gpus: collect_gpus(),
            network: collect_net(),
            battery: collect_battery(),
            os: collect_os(),
            display: collect_display(),
        }
    }

    /// Format as inxi-style output
    pub fn to_inxi(&self, verbose: bool) -> String {
        let mut out = String::new();

        // System line
        out.push_str(&format!(
            "System: {} {} Kernel: {} {} Arch: {}\n",
            self.os.name, self.os.version, self.os.kernel, self.os.kernel_release, self.os.arch
        ));

        // CPU line
        out.push_str(&format!(
            "CPU: {} ({} cores, {} threads) @ {} MHz\n",
            self.cpu.model, self.cpu.cores, self.cpu.threads, self.cpu.mhz
        ));

        // Memory line
        out.push_str(&format!(
            "Memory: {}MiB used / {}MiB total ({:.1}%)\n",
            self.mem.used_mb(),
            self.mem.total_mb(),
            self.mem.usage_percent()
        ));
        if self.mem.swap_total_kb > 0 {
            out.push_str(&format!(
                "Swap: {}MiB used / {}MiB total ({:.1}%)\n",
                self.mem.swap_used_kb / 1024,
                self.mem.swap_total_kb / 1024,
                self.mem.swap_usage_percent()
            ));
        }

        // GPU
        for gpu in &self.gpus {
            out.push_str(&format!(
                "GPU: {} {} ({} VRAM, driver: {})\n",
                gpu.vendor, gpu.model, gpu.vram_mb, gpu.driver
            ));
        }

        // Disks
        for disk in &self.disks {
            let type_str = if disk.is_ssd() { "SSD" } else { "HDD" };
            out.push_str(&format!(
                "Disk: {} {} {} ({:.1}% used, {})\n",
                disk.device,
                disk.model,
                type_str,
                disk.usage_percent(),
                disk.filesystem
            ));
        }

        // Network
        for net in &self.network {
            let state = match net.state {
                NetState::Up => "UP",
                NetState::Down => "DOWN",
                NetState::Unknown => "UNKNOWN",
            };
            out.push_str(&format!(
                "Net: {} {} {} {}\n",
                net.name,
                state,
                net.ipv4.as_deref().unwrap_or("-"),
                if net.is_wireless { "WiFi" } else { "Eth" }
            ));
        }

        // Battery
        if let Some(bat) = &self.battery {
            if bat.present {
                let status = match bat.status {
                    BatteryStatus::Charging => "Charging",
                    BatteryStatus::Discharging => "Discharging",
                    BatteryStatus::Full => "Full",
                    BatteryStatus::Unknown => "Unknown",
                };
                out.push_str(&format!(
                    "Battery: {}% {} ({})\n",
                    bat.capacity_percent, status, bat.model
                ));
            }
        }

        // Display
        if let Some(d) = &self.display {
            out.push_str(&format!(
                "Display: {} {} {} @ {}Hz\n",
                d.server, d.compositor, d.resolution, d.refresh_hz
            ));
        }

        // Uptime
        let hours = self.os.uptime_seconds / 3600;
        let mins = (self.os.uptime_seconds % 3600) / 60;
        out.push_str(&format!("Uptime: {}h {}m\n", hours, mins));

        if verbose {
            // CPU flags
            if !self.cpu.flags.is_empty() {
                out.push_str(&format!("CPU Flags: {}\n", self.cpu.flags.join(" ")));
            }
            // Cache
            out.push_str(&format!(
                "Cache: L1={}KB L2={}KB L3={}MB\n",
                self.cpu.cache_l1, self.cpu.cache_l2, self.cpu.cache_l3
            ));
        }

        out
    }
}

// ============================================================================
// ERRORS
// ============================================================================

#[derive(Debug)]
pub enum InxiError {
    Io(String),
    Parse(String),
}

impl fmt::Display for InxiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(m) => write!(f, "io error: {}", m),
            Self::Parse(m) => write!(f, "parse error: {}", m),
        }
    }
}
impl std::error::Error for InxiError {}

// ============================================================================
// LIVE COLLECTORS (/proc, /sys, /etc)
// ============================================================================

fn read_file(path: &str) -> Option<String> {
    std::fs::read_to_string(path).ok()
}

fn read_trim(path: &str) -> Option<String> {
    read_file(path).map(|s| s.trim().to_string())
}

/// Parse `Key: <num> kB` lines from /proc/meminfo into a map.
fn meminfo() -> HashMap<String, u64> {
    let mut map = HashMap::new();
    if let Some(text) = read_file("/proc/meminfo") {
        for line in text.lines() {
            let mut it = line.split_whitespace();
            if let (Some(key), Some(val)) = (it.next(), it.next()) {
                if let Ok(n) = val.parse::<u64>() {
                    map.insert(key.trim_end_matches(':').to_string(), n);
                }
            }
        }
    }
    map
}

fn collect_cpu() -> CpuInfo {
    let mut cpu = CpuInfo::default();
    if let Some(text) = read_file("/proc/cpuinfo") {
        let mut threads = 0u32;
        let mut cores = std::collections::HashSet::new();
        let mut flags = Vec::new();
        let mut in_first = true;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                in_first = false;
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                let k = k.trim();
                let v = v.trim();
                match k {
                    "processor" => threads += 1,
                    "model name" | "Model" | "Processor" => {
                        if cpu.model.is_empty() {
                            cpu.model = v.to_string();
                        }
                    }
                    "cpu MHz" | "clock" => {
                        if cpu.mhz == 0 {
                            cpu.mhz = v
                                .split_whitespace()
                                .next()
                                .and_then(|s| s.split('.').next()?.parse::<u32>().ok())
                                .unwrap_or(0);
                        }
                    }
                    "physical id" => {
                        // collect below via core key
                    }
                    "core id" => {
                        // handled with physical id pairing below
                    }
                    "flags" | "Features" if in_first && flags.is_empty() => {
                        flags = v.split_whitespace().map(str::to_string).collect();
                    }
                    _ => {}
                }
            }
        }
        // physical/core pairing requires per-processor blocks; re-scan
        let mut cur_phys: Option<String> = None;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                cur_phys = None;
                continue;
            }
            if let Some((k, v)) = line.split_once(':') {
                match k.trim() {
                    "physical id" => cur_phys = Some(v.trim().to_string()),
                    "core id" => {
                        let phys = cur_phys.clone().unwrap_or_default();
                        cores.insert(format!("{phys}:{}", v.trim()));
                    }
                    _ => {}
                }
            }
        }
        cpu.threads = threads.max(1);
        cpu.cores = if cores.is_empty() {
            cpu.threads
        } else {
            cores.len() as u32
        };
        cpu.flags = flags;
        cpu.virtualization = cpu.has_flag("vmx") || cpu.has_flag("svm");
        cpu.cache_l3 = 0; // not reliably exposed; leave 0
    }
    if cpu.governor.is_empty() {
        if let Some(g) = read_trim("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor") {
            cpu.governor = g;
        }
    }
    cpu
}

fn collect_mem() -> MemInfo {
    let m = meminfo();
    let get = |k: &str| m.get(k).copied().unwrap_or(0);
    let total = get("MemTotal");
    let available = get("MemAvailable").max(get("MemFree"));
    MemInfo {
        total_kb: total,
        used_kb: total.saturating_sub(available),
        free_kb: get("MemFree"),
        buffers_kb: get("Buffers"),
        cached_kb: get("Cached") + get("SReclaimable"),
        swap_total_kb: get("SwapTotal"),
        swap_used_kb: get("SwapTotal").saturating_sub(get("SwapFree")),
        swap_free_kb: get("SwapFree"),
    }
}

/// Parse /proc/mounts into (device, mountpoint, fstype) triples.
fn proc_mounts() -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    if let Some(text) = read_file("/proc/mounts") {
        for line in text.lines() {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() < 3 {
                continue;
            }
            let unescape = |s: &str| {
                s.replace("\\040", " ")
                    .replace("\\011", "\t")
                    .replace("\\012", "\n")
                    .replace("\\134", "\\")
            };
            out.push((unescape(f[0]), unescape(f[1]), unescape(f[2])));
        }
    }
    out
}

/// Filesystem usage via `df -B1` (util-linux, present on Debian).
/// Returns (total, used, avail) in bytes.
fn statvfs(path: &str) -> Option<(u64, u64, u64)> {
    let out = std::process::Command::new("df")
        .args(["-B1", "--output=size,used,avail", path])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8(out.stdout).ok()?;
    let line = text.lines().nth(1)?;
    let nums: Vec<u64> = line
        .split_whitespace()
        .filter_map(|t| t.parse().ok())
        .collect();
    if nums.len() < 3 {
        return None;
    }
    Some((nums[0], nums[1], nums[2]))
}

const PSEUDO_FS: &[&str] = &[
    "proc",
    "sysfs",
    "devtmpfs",
    "tmpfs",
    "devpts",
    "cgroup",
    "cgroup2",
    "overlay",
    "squashfs",
    "mqueue",
    "hugetlbfs",
    "securityfs",
    "debugfs",
    "tracefs",
    "configfs",
    "fusectl",
    "pstore",
    "bpf",
    "autofs",
    "binfmt_misc",
    "ramfs",
    "nsfs",
    "efivarfs",
    "selinuxfs",
    "smackfs",
    "fuse.gvfsd-fuse",
    "fuse.portal",
    "rpc_pipefs",
    "nfsd",
    "usbfs",
    "none",
];

/// Candidate sysfs block names for a /dev path, most-specific first.
/// `/dev/nvme0n1p1` yields `[nvme0n1p1, nvme0n1]`; `/dev/sda1` ->
/// `[sda1, sda]`; `/dev/mapper/x` -> `[x]`.
fn block_candidates(dev_path: &str) -> Vec<String> {
    let Some(name) = dev_path.strip_prefix("/dev/") else {
        return Vec::new();
    };
    if name.starts_with("mapper/") || name.starts_with("dm-") {
        return vec![name.rsplit('/').next().unwrap_or(name).to_string()];
    }
    let mut v = vec![name.to_string()];
    if let Some(pos) = name.rfind('p') {
        let suffix = &name[pos + 1..];
        if !suffix.is_empty() && suffix.chars().all(|c| c.is_ascii_digit()) {
            v.push(name[..pos].to_string());
        }
    }
    let trimmed: String = name
        .trim_end_matches(|c: char| c.is_ascii_digit())
        .to_string();
    if !trimmed.is_empty() && trimmed != name {
        v.push(trimmed);
    }
    v
}

fn collect_disks() -> Vec<DiskInfo> {
    let mut out = Vec::new();
    for (dev, mnt, fstype) in proc_mounts() {
        if PSEUDO_FS.contains(&fstype.as_str()) {
            continue;
        }
        let (size, used, free) = statvfs(&mnt).unwrap_or((0, 0, 0));
        let mut model = String::new();
        let mut rotational = true;
        for blk in block_candidates(&dev) {
            let rot_path = format!("/sys/class/block/{blk}/queue/rotational");
            if std::path::Path::new(&rot_path).exists() {
                if let Some(r) = read_trim(&rot_path) {
                    rotational = r == "1";
                }
                for cand in [
                    format!("/sys/class/block/{blk}/device/model"),
                    format!("/sys/block/{blk}/device/model"),
                ] {
                    if let Some(m) = read_trim(&cand) {
                        model = m;
                        break;
                    }
                }
                break;
            }
        }
        out.push(DiskInfo {
            device: dev.clone(),
            model,
            size_bytes: size,
            used_bytes: used,
            free_bytes: free,
            filesystem: fstype,
            mountpoint: mnt,
            rotational,
        });
    }
    out
}

fn collect_gpus() -> Vec<GpuInfo> {
    let mut out = Vec::new();
    let drm = "/sys/class/drm";
    let Ok(rd) = std::fs::read_dir(drm) else {
        return out;
    };
    let mut cards: Vec<_> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n.starts_with("card") && !n.contains('-'))
        .collect();
    cards.sort();
    for card in cards {
        let dev = format!("{drm}/{card}/device");
        let uevent = read_file(&format!("{dev}/uevent")).unwrap_or_default();
        let modalias = uevent
            .lines()
            .find(|l| l.starts_with("MODALIAS="))
            .and_then(|l| l.strip_prefix("MODALIAS="))
            .unwrap_or("")
            .to_string();
        // modalias: pci:v000010DEd00002684... -> vendor/device ids
        let vid = modalias
            .split("v")
            .nth(1)
            .and_then(|s| s.get(..4))
            .unwrap_or("");
        let did = modalias
            .split("d")
            .nth(1)
            .and_then(|s| s.get(..4))
            .unwrap_or("");
        let pci_id = format!("{vid}:{did}");
        let (vendor, driver) = match vid {
            "10DE" => ("NVIDIA", "nvidia"),
            "1002" | "1022" => ("AMD", "amdgpu"),
            "8086" => ("Intel", "i915"),
            _ => ("Unknown", "unknown"),
        };
        let vram_mb = read_trim(&format!("{dev}/mem_info_vram_total"))
            .and_then(|s| s.parse::<u64>().ok())
            .map(|b| (b / (1024 * 1024)) as u32)
            .unwrap_or(0);
        let model = read_trim(&format!("{dev}/product_name"))
            .or_else(|| read_trim(&format!("{dev}/device")))
            .unwrap_or_else(|| card.clone());
        if vendor == "Unknown" && vram_mb == 0 {
            continue; // virtual card (vkms, ast with no modalias)
        }
        out.push(GpuInfo {
            vendor: vendor.to_string(),
            model,
            driver: driver.to_string(),
            vram_mb,
            pci_id,
        });
    }
    out
}

fn collect_net() -> Vec<NetInfo> {
    let mut out = Vec::new();
    let Ok(rd) = std::fs::read_dir("/sys/class/net") else {
        return out;
    };
    let mut ifaces: Vec<_> = rd
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| n != "lo")
        .collect();
    ifaces.sort();
    for name in ifaces {
        let base = format!("/sys/class/net/{name}");
        let oper = read_trim(&format!("{base}/operstate")).unwrap_or_default();
        let mac = read_trim(&format!("{base}/address")).unwrap_or_default();
        let speed = read_trim(&format!("{base}/speed")).and_then(|s| s.parse::<u32>().ok());
        let is_wireless = std::path::Path::new(&format!("{base}/wireless")).exists()
            || std::path::Path::new(&format!("{base}/phy80211")).exists();
        // IPv4 via iproute2 when available
        let ipv4 = std::process::Command::new("ip")
            .args(["-o", "-4", "addr", "show", "dev", &name])
            .output()
            .ok()
            .filter(|o| o.status.success())
            .and_then(|o| String::from_utf8(o.stdout).ok())
            .and_then(|s| {
                s.split_whitespace()
                    .skip_while(|t| *t != "inet")
                    .nth(1)
                    .map(|a| a.split('/').next().unwrap_or(a).to_string())
            });
        out.push(NetInfo {
            name,
            mac,
            ipv4,
            ipv6: None,
            state: match oper.as_str() {
                "up" => NetState::Up,
                "down" | "lowerlayerdown" => NetState::Down,
                _ => NetState::Unknown,
            },
            speed_mbps: speed,
            is_wireless,
        });
    }
    out
}

fn collect_battery() -> Option<BatteryInfo> {
    let rd = std::fs::read_dir("/sys/class/power_supply").ok()?;
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let base = e.path();
        let is_battery = read_trim(base.join("type").to_str()?).as_deref() == Some("Battery");
        if !is_battery {
            continue;
        }
        let capacity = read_trim(base.join("capacity").to_str()?)
            .and_then(|s| s.parse::<u8>().ok())
            .unwrap_or(0);
        let status = match read_trim(base.join("status").to_str()?).as_deref() {
            Some("Charging") => BatteryStatus::Charging,
            Some("Discharging") => BatteryStatus::Discharging,
            Some("Full") => BatteryStatus::Full,
            _ => BatteryStatus::Unknown,
        };
        let model = read_trim(base.join("model_name").to_str()?)
            .or_else(|| Some(name.clone()))
            .unwrap_or_default();
        return Some(BatteryInfo {
            present: true,
            capacity_percent: capacity,
            status,
            time_remaining_min: None,
            model,
        });
    }
    None
}

fn collect_os() -> OsInfo {
    let uptime_seconds = read_file("/proc/uptime")
        .and_then(|s| s.split_whitespace().next()?.parse::<f64>().ok())
        .map(|f| f as u64)
        .unwrap_or(0);
    let mut os = OsInfo {
        name: "SigmaOS".into(),
        version: String::new(),
        kernel: read_trim("/proc/sys/kernel/ostype").unwrap_or_default(),
        kernel_release: read_trim("/proc/sys/kernel/osrelease").unwrap_or_default(),
        arch: std::env::consts::ARCH.to_string(),
        hostname: read_trim("/proc/sys/kernel/hostname")
            .or_else(|| read_trim("/etc/hostname"))
            .unwrap_or_default(),
        uptime_seconds,
        // btime from /proc/stat is the real boot epoch (seconds);
        // fall back to now-minus-uptime when unavailable.
        boot_time_ms: read_file("/proc/stat")
            .and_then(|s| {
                s.lines()
                    .find_map(|l| l.strip_prefix("btime "))?
                    .trim()
                    .parse::<u64>()
                    .ok()
            })
            .map(|secs| secs.saturating_mul(1000))
            .or_else(|| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .ok()
                    .map(|d| (d.as_secs().saturating_sub(uptime_seconds)).saturating_mul(1000))
            })
            .unwrap_or(0),
    };
    if let Some(text) = read_file("/etc/os-release") {
        for line in text.lines() {
            if let Some(v) = line.strip_prefix("NAME=") {
                os.name = v.trim_matches('"').to_string();
            } else if let Some(v) = line.strip_prefix("VERSION_ID=") {
                os.version = v.trim_matches('"').to_string();
            }
        }
    }
    os
}

fn collect_display() -> Option<DisplayInfo> {
    // Real resolution/compositor require session IPC; report session type only.
    let session = std::env::var("XDG_SESSION_TYPE").ok()?;
    if session.is_empty() {
        return None;
    }
    let server = match session.as_str() {
        "wayland" => "Wayland",
        "x11" => "X11",
        _ => return None,
    };
    let compositor = std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into());
    Some(DisplayInfo {
        server: server.to_string(),
        compositor,
        resolution: "-".into(),
        refresh_hz: 0,
    })
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_mem_info() {
        let mem = MemInfo {
            total_kb: 16_000_000,
            used_kb: 8_000_000,
            free_kb: 8_000_000,
            buffers_kb: 0,
            cached_kb: 0,
            swap_total_kb: 4_000_000,
            swap_used_kb: 1_000_000,
            swap_free_kb: 3_000_000,
        };
        assert_eq!(mem.total_mb(), 15625);
        assert!((mem.usage_percent() - 50.0).abs() < 0.1);
        assert!((mem.swap_usage_percent() - 25.0).abs() < 0.1);
    }

    #[test]
    fn test_cpu_info() {
        let cpu = CpuInfo {
            model: "AMD Ryzen 9 7950X".into(),
            cores: 16,
            threads: 32,
            mhz: 4200,
            flags: vec!["avx2".into(), "sse4_2".into()],
            ..Default::default()
        };
        assert_eq!(cpu.cpu_count(), 16);
        assert_eq!(cpu.thread_count(), 32);
        assert!(cpu.has_flag("avx2"));
        assert!(!cpu.has_flag("avx512"));
    }

    #[test]
    fn test_disk_info() {
        let disk = DiskInfo {
            device: "/dev/nvme0n1".into(),
            model: "Samsung 980 Pro".into(),
            size_bytes: 2_000_000_000_000,
            used_bytes: 1_000_000_000_000,
            free_bytes: 1_000_000_000_000,
            filesystem: "btrfs".into(),
            mountpoint: "/".into(),
            rotational: false,
        };
        assert!(disk.is_ssd());
        assert!((disk.usage_percent() - 50.0).abs() < 0.1);
    }

    #[test]
    fn test_system_report() {
        let mut report = SystemReport::default();
        report.os.name = "SigmaOS".into();
        report.cpu.model = "Test CPU".into();
        report.cpu.cores = 8;
        report.mem.total_kb = 8_000_000;
        report.mem.used_kb = 4_000_000;
        report.mem.free_kb = 4_000_000;
        report.gpus.push(GpuInfo {
            vendor: "NVIDIA".into(),
            model: "RTX 4090".into(),
            driver: "nvidia".into(),
            vram_mb: 24576,
            pci_id: "10de:2684".into(),
        });
        report.network.push(NetInfo {
            name: "eth0".into(),
            mac: "aa:bb:cc:dd:ee:ff".into(),
            ipv4: Some("192.168.1.100".into()),
            ipv6: None,
            state: NetState::Up,
            speed_mbps: Some(1000),
            is_wireless: false,
        });
        report.battery = Some(BatteryInfo {
            present: true,
            capacity_percent: 85,
            status: BatteryStatus::Discharging,
            time_remaining_min: Some(180),
            model: "BAT0".into(),
        });

        let out = report.to_inxi(false);
        assert!(out.contains("SigmaOS"));
        assert!(out.contains("Test CPU"));
        assert!(out.contains("NVIDIA"));
        assert!(out.contains("eth0"));
        assert!(out.contains("85%"));
    }

    #[test]
    fn test_verbose_output() {
        let mut report = SystemReport::default();
        report.cpu.flags = vec!["avx2".into(), "aes".into()];
        report.cpu.cache_l1 = 512;
        let out = report.to_inxi(true);
        assert!(out.contains("CPU Flags"));
        assert!(out.contains("avx2"));
        assert!(out.contains("Cache"));
    }

    #[test]
    fn test_no_battery() {
        let report = SystemReport::default();
        let out = report.to_inxi(false);
        assert!(!out.contains("Battery"));
    }
}
