//! What kind of PC this is, for the statistics: nothing that names a person, a file or an address.
use crate::util::{build, packaged, reg_text, reg_u32, region, win11};
use smooth_core::pro::Facts;
use windows::Win32::Globalization::*;
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::System::Power::*;
use windows::Win32::System::Registry::HKEY_LOCAL_MACHINE;
use windows::Win32::System::SystemInformation::GetPhysicallyInstalledSystemMemory;
use windows::Win32::UI::HiDpi::GetDpiForSystem;
use windows::Win32::UI::WindowsAndMessaging::*;

pub fn read() -> Facts {
    let machine = |path: &str, name: &str| reg_text(HKEY_LOCAL_MACHINE, path, name).unwrap_or_default();
    let windows = |name: &str| machine(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", name);
    let board = |name: &str| machine(r"HARDWARE\DESCRIPTION\System\BIOS", name);
    // Windows 11 still calls itself 10 there.
    let os = windows("ProductName");
    let os = if win11() { os.replace("Windows 10", "Windows 11") } else { os };
    let patch = reg_u32(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "UBR").unwrap_or(0);
    let model = board("SystemProductName");
    let (mut kb, mut mode) = (0u64, DEVMODEW { dmSize: size_of::<DEVMODEW>() as u16, ..Default::default() });
    let (gb, screen, scale) = unsafe {
        let _ = GetPhysicallyInstalledSystemMemory(&mut kb);
        let known = EnumDisplaySettingsW(None, ENUM_CURRENT_SETTINGS, &mut mode).as_bool();
        ((kb + 524_288) / 1_048_576, if known { format!("{}x{}", mode.dmPelsWidth, mode.dmPelsHeight) } else { String::new() }, GetDpiForSystem() * 100 / 96)
    };
    let arch = if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" };
    Facts(vec![
        ("channel", if packaged() { "store" } else { "website" }.into()),
        ("os", os),
        ("os_version", format!("{} ({}.{patch})", windows("DisplayVersion"), build())),
        ("arch", arch.into()),
        ("language", region(LOCALE_SISO639LANGNAME)),
        ("region", region(LOCALE_SISO3166CTRYNAME)),
        ("timezone", machine(r"SYSTEM\CurrentControlSet\Control\TimeZoneInformation", "TimeZoneKeyName")),
        ("device_type", kind(&model).into()),
        ("maker", board("SystemManufacturer")),
        ("model", model),
        ("cpu", machine(r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")),
        ("cores", std::thread::available_parallelism().map_or(String::new(), |n| n.to_string())),
        ("ram_gb", if gb > 0 { gb.to_string() } else { String::new() }),
        ("gpu", machine(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}\0000", "DriverDesc")),
        ("screen", screen),
        ("scale", scale.to_string()),
        ("monitors", unsafe { GetSystemMetrics(SM_CMONITORS) }.to_string()),
        ("touch", if unsafe { GetSystemMetrics(SM_MAXIMUMTOUCHES) } > 0 { "1" } else { "0" }.into()),
    ])
}

#[allow(non_upper_case_globals)] // The names of Windows.
fn kind(model: &str) -> &'static str {
    if model.contains("Virtual") || model.contains("VMware") {
        return "virtual";
    }
    match unsafe { PowerDeterminePlatformRoleEx(POWER_PLATFORM_ROLE_V2) } {
        PlatformRoleDesktop | PlatformRoleWorkstation => "desktop",
        PlatformRoleMobile => "laptop",
        PlatformRoleSlate => "tablet",
        PlatformRoleEnterpriseServer | PlatformRoleSOHOServer | PlatformRolePerformanceServer => "server",
        _ => "other",
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn this_pc_says_what_it_is() {
        let f = super::read();
        let of = |k: &str| f.0.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone()).unwrap();
        assert!(of("os").starts_with("Windows"), "{f:?}");
        assert_eq!(of("language").len(), 2, "{f:?}");
        assert!(of("cores").parse::<u32>().is_ok_and(|n| n > 0));
    }
}
