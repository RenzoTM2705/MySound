//! Estado de energía y uso total de CPU del equipo (solo lectura de contadores de Windows).

use windows::Win32::Foundation::FILETIME;
use windows::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
use windows::Win32::System::Threading::GetSystemTimes;

use crate::services::governor::Power;

pub fn power() -> Power {
    let mut status = SYSTEM_POWER_STATUS::default();
    if unsafe { GetSystemPowerStatus(&mut status) }.is_err() {
        return Power::Ac;
    }
    // SystemStatusFlag = 1: ahorro de batería activado. ACLineStatus = 0: sin enchufar.
    if status.SystemStatusFlag == 1 {
        Power::Saver
    } else if status.ACLineStatus == 0 {
        Power::Battery
    } else {
        Power::Ac
    }
}

/// Muestras de `GetSystemTimes` para calcular el uso total entre dos lecturas.
#[derive(Debug, Clone, Copy)]
pub struct CpuTimes {
    idle: u64,
    total: u64,
}

pub fn cpu_times() -> Option<CpuTimes> {
    let (mut idle, mut kernel, mut user) = Default::default();
    unsafe { GetSystemTimes(Some(&mut idle), Some(&mut kernel), Some(&mut user)) }.ok()?;
    let n = |t: FILETIME| (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime);
    // El tiempo de núcleo incluye el inactivo.
    Some(CpuTimes {
        idle: n(idle),
        total: n(kernel) + n(user),
    })
}

/// Uso total (0–1) entre dos muestras.
pub fn usage(before: CpuTimes, after: CpuTimes) -> Option<f32> {
    let total = after.total.checked_sub(before.total)?;
    let idle = after.idle.checked_sub(before.idle)?;
    if total == 0 {
        return None;
    }
    Some(1.0 - idle.min(total) as f32 / total as f32)
}
