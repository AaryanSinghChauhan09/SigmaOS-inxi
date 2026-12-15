#![forbid(unsafe_code)]
//! sigmaos-inxi — system information reporter (inxi-style).
//!
//! Usage: sigmaos-inxi [-v|--verbose] [section ...]
//!
//! Sections: all (default), cpu, mem, disk, gpu, net, battery, os, uptime.
//! `-v` adds CPU flags, cache sizes, and per-disk detail.

use inxi::SystemReport;
use std::process::ExitCode;

const USAGE: &str =
    "usage: sigmaos-inxi [-v|--verbose] [cpu|mem|disk|gpu|net|battery|os|uptime ...]\n\
         \n\
         no sections prints the full report";

fn usage() -> ! {
    eprintln!("{USAGE}");
    std::process::exit(2);
}

fn help() -> ! {
    println!("{USAGE}");
    std::process::exit(0);
}

fn main() -> ExitCode {
    let mut verbose = false;
    let mut sections = Vec::new();
    for a in std::env::args().skip(1) {
        match a.as_str() {
            "-v" | "--verbose" | "-F" => verbose = true,
            "-h" | "--help" => help(),
            s if s.starts_with('-') => {
                eprintln!("sigmaos-inxi: unknown flag {s}");
                usage();
            }
            s => sections.push(s.to_string()),
        }
    }
    if sections.is_empty() {
        sections.push("all".into());
    }
    let report = SystemReport::collect();
    let mut out = String::new();
    let want = |name: &str| sections.iter().any(|s| s == "all" || s == name);

    if want("os") {
        out.push_str(&format!(
            "System: {} {} Kernel: {} {} Arch: {} Host: {}\n",
            report.os.name,
            report.os.version,
            report.os.kernel,
            report.os.kernel_release,
            report.os.arch,
            report.os.hostname
        ));
    }
    if want("cpu") {
        out.push_str(&format!(
            "CPU: {} — {} cores / {} threads @ {} MHz{}\n",
            report.cpu.model,
            report.cpu.cores,
            report.cpu.threads,
            report.cpu.mhz,
            if report.cpu.virtualization {
                " (vt-x/svm)"
            } else {
                ""
            }
        ));
        if verbose {
            out.push_str(&format!(
                "CPU governor: {} | flags: {}\n",
                report.cpu.governor,
                report.cpu.flags.join(" ")
            ));
        }
    }
    if want("mem") {
        out.push_str(&format!(
            "Memory: {} MiB used / {} MiB total ({:.1}%)\n",
            report.mem.used_mb(),
            report.mem.total_mb(),
            report.mem.usage_percent()
        ));
        if report.mem.swap_total_kb > 0 {
            out.push_str(&format!(
                "Swap: {} MiB used / {} MiB total ({:.1}%)\n",
                report.mem.swap_used_kb / 1024,
                report.mem.swap_total_kb / 1024,
                report.mem.swap_usage_percent()
            ));
        }
    }
    if want("disk") {
        for d in &report.disks {
            out.push_str(&format!(
                "Disk: {} {} {} {:.1}% used ({})\n",
                d.device,
                if d.model.is_empty() {
                    "-".into()
                } else {
                    d.model.clone()
                },
                if d.is_ssd() { "SSD" } else { "HDD" },
                d.usage_percent(),
                d.filesystem
            ));
            if verbose {
                out.push_str(&format!(
                    "  mount={} size={}MiB used={}MiB free={}MiB\n",
                    d.mountpoint,
                    d.size_bytes / (1024 * 1024),
                    d.used_bytes / (1024 * 1024),
                    d.free_bytes / (1024 * 1024)
                ));
            }
        }
    }
    if want("gpu") {
        for g in &report.gpus {
            out.push_str(&format!(
                "GPU: {} {} ({} MiB VRAM, driver {}, {})\n",
                g.vendor, g.model, g.vram_mb, g.driver, g.pci_id
            ));
        }
    }
    if want("net") {
        for n in &report.network {
            let state = match n.state {
                inxi::NetState::Up => "UP",
                inxi::NetState::Down => "DOWN",
                inxi::NetState::Unknown => "?",
            };
            out.push_str(&format!(
                "Net: {} {} {} {} {}\n",
                n.name,
                state,
                n.ipv4.as_deref().unwrap_or("-"),
                n.mac,
                if n.is_wireless { "wifi" } else { "eth" }
            ));
        }
    }
    if want("battery") {
        if let Some(b) = &report.battery {
            if b.present {
                let status = match b.status {
                    inxi::BatteryStatus::Charging => "Charging",
                    inxi::BatteryStatus::Discharging => "Discharging",
                    inxi::BatteryStatus::Full => "Full",
                    inxi::BatteryStatus::Unknown => "Unknown",
                };
                out.push_str(&format!(
                    "Battery: {}% {} ({})\n",
                    b.capacity_percent, status, b.model
                ));
            }
        }
    }
    if want("display") {
        if let Some(d) = &report.display {
            out.push_str(&format!(
                "Display: {} {} {}\n",
                d.server, d.compositor, d.resolution
            ));
        }
    }
    if want("uptime") {
        let h = report.os.uptime_seconds / 3600;
        let m = (report.os.uptime_seconds % 3600) / 60;
        out.push_str(&format!("Uptime: {h}h {m}m\n"));
    }
    print!("{out}");
    ExitCode::SUCCESS
}
