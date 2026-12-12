//! Spike F1-2 (desechable): captura de audio por proceso, mapeo AUMID -> proceso y coste de la FFT.
//!
//! Uso:
//!   f1-2-audio sessions                       lista sesiones de audio activas (pid, exe, raíz, pico)
//!   f1-2-audio resolve <AUMID>                 proceso raíz para un AUMID de GSMTC
//!   f1-2-audio capture <pid|global> <s> <fps>  captura (loopback de proceso con árbol, o global) + FFT
//!   f1-2-audio meter <pid> <s> <hz>            solo medidor de pico de las sesiones del árbol (sin captura)

use std::collections::{HashMap, HashSet, VecDeque};
use std::env;
use std::error::Error;
use std::time::{Duration, Instant};

use rustfft::{num_complex::Complex, FftPlanner};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, RefreshKind, System};
use wasapi::*;

type Res<T> = Result<T, Box<dyn Error>>;

const FFT_SIZE: usize = 1024;
const BANDS: usize = 32;
const SAMPLE_RATE: usize = 48_000;

fn main() -> Res<()> {
    initialize_mta().ok()?;
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("sessions") => sessions(),
        Some("resolve") => {
            let sys = load_system();
            match resolve_aumid(&sys, args.get(2).ok_or("falta AUMID")?) {
                Some(pid) => println!("{}", pid),
                None => println!("NO_ENCONTRADO"),
            }
            Ok(())
        }
        Some("capture") => capture(
            args.get(2).ok_or("falta pid|global")?,
            args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(10),
            args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(60),
        ),
        Some("meter") => meter(
            args.get(2).ok_or("falta pid")?.parse()?,
            args.get(3).map(|s| s.parse()).transpose()?.unwrap_or(10),
            args.get(4).map(|s| s.parse()).transpose()?.unwrap_or(30),
        ),
        _ => {
            eprintln!("uso: sessions | resolve <AUMID> | capture <pid|global> <s> <fps> | meter <pid> <s> <hz>");
            Ok(())
        }
    }
}

fn load_system() -> System {
    System::new_with_specifics(RefreshKind::nothing().with_processes(ProcessRefreshKind::everything()))
        .expect("sysinfo no disponible")
}

fn exe_name(sys: &System, pid: Pid) -> String {
    sys.process(pid).map(|p| p.name().to_string_lossy().to_lowercase()).unwrap_or_default()
}

/// Sube por los padres mientras el ejecutable sea el mismo: proceso raíz de la aplicación.
fn root_of(sys: &System, pid: Pid) -> Pid {
    let name = exe_name(sys, pid);
    let mut cur = pid;
    let mut guard = 0;
    while let Some(parent) = sys.process(cur).and_then(|p| p.parent()) {
        if exe_name(sys, parent) != name || guard > 16 {
            break;
        }
        cur = parent;
        guard += 1;
    }
    cur
}

/// Árbol de procesos (raíz + descendientes).
fn tree_of(sys: &System, root: Pid) -> HashSet<u32> {
    let mut set = HashSet::from([root.as_u32()]);
    loop {
        let before = set.len();
        for (pid, p) in sys.processes() {
            if let Some(parent) = p.parent() {
                if set.contains(&parent.as_u32()) {
                    set.insert(pid.as_u32());
                }
            }
        }
        if set.len() == before {
            return set;
        }
    }
}

/// AUMID de GSMTC -> proceso raíz. Reglas verificadas en F1-1:
///  - Paquete Store "Nombre_PublisherId!App": exe dentro de WindowsApps\Nombre_*__PublisherId
///  - "Chrome", "Chrome._crx_<id>" (PWA) -> chrome.exe; "MSEdge" -> msedge.exe; "Brave" -> brave.exe
fn resolve_aumid(sys: &System, aumid: &str) -> Option<Pid> {
    let candidates: Vec<Pid> = if let Some((family, _app)) = aumid.split_once('!') {
        let (name, publisher) = family.rsplit_once('_')?;
        let name = name.to_lowercase();
        let publisher = format!("__{}", publisher.to_lowercase());
        sys.processes()
            .iter()
            .filter(|(_, p)| {
                p.exe()
                    .map(|e| {
                        let e = e.to_string_lossy().to_lowercase();
                        e.contains("windowsapps") && e.contains(&name) && e.contains(&publisher)
                    })
                    .unwrap_or(false)
            })
            .map(|(pid, _)| *pid)
            .collect()
    } else {
        let base = aumid.split('.').next()?.to_lowercase();
        let exe = match base.as_str() {
            "chrome" => "chrome.exe",
            "msedge" => "msedge.exe",
            "brave" => "brave.exe",
            "firefox" | "308046b0af4a39cb" => "firefox.exe",
            other => return sys.processes().iter().find(|(_, p)| p.name().to_string_lossy().to_lowercase() == format!("{other}.exe")).map(|(pid, _)| root_of(sys, *pid)),
        };
        sys.processes()
            .iter()
            .filter(|(_, p)| p.name().to_string_lossy().to_lowercase() == exe)
            .map(|(pid, _)| *pid)
            .collect()
    };
    // Raíz más común entre los candidatos.
    let mut roots: HashMap<Pid, usize> = HashMap::new();
    for pid in candidates {
        *roots.entry(root_of(sys, pid)).or_default() += 1;
    }
    roots.into_iter().max_by_key(|(_, n)| *n).map(|(pid, _)| pid)
}

fn sessions() -> Res<()> {
    let sys = load_system();
    let device = DeviceEnumerator::new()?.get_default_device(Direction::Render)?;
    println!("Dispositivo: {}", device.get_friendlyname()?);
    let enumerator = device.get_iaudiosessionmanager()?.get_audiosessionenumerator()?;
    for control in &enumerator {
        let control = control?;
        let state = control.get_state()?;
        let pid = control.get_process_id()?;
        let peak = control.get_audiometerinformation()?.get_peak_value()?;
        let p = Pid::from_u32(pid);
        let root = root_of(&sys, p);
        println!(
            "pid={:<6} raiz={:<6} estado={:?} pico={:.3} exe={} id={}",
            pid,
            root.as_u32(),
            state,
            peak,
            exe_name(&sys, p),
            control.get_session_identifier().unwrap_or_default()
        );
    }
    Ok(())
}

fn own_cpu_ms(sys: &mut System) -> u64 {
    let me = Pid::from_u32(std::process::id());
    sys.refresh_processes(ProcessesToUpdate::Some(&[me]), true);
    sys.process(me).map(|p| p.accumulated_cpu_time()).unwrap_or(0)
}

fn capture(target: &str, secs: u64, fps: u32) -> Res<()> {
    let format = WaveFormat::new(32, 32, SampleType::Float, SAMPLE_RATE, 2, None);
    let block = format.get_blockalign() as usize;
    let (mut client, mode_label) = if target == "global" {
        let device = DeviceEnumerator::new()?.get_default_device(Direction::Render)?;
        (device.get_iaudioclient()?, "global (endpoint loopback)".to_string())
    } else {
        let pid: u32 = target.parse()?;
        (AudioClient::new_application_loopback_client(pid, true)?, format!("proceso {} + árbol", pid))
    };
    client.initialize_client(
        &format,
        Direction::Capture,
        StreamMode::EventsShared { autoconvert: true, buffer_duration_hns: 200_000 },
        None,
    )?;
    let event = client.set_get_eventhandle()?;
    let capture = client.get_audiocaptureclient()?;

    let mut planner = FftPlanner::<f32>::new();
    let fft = planner.plan_fft_forward(FFT_SIZE);
    let hann: Vec<f32> = (0..FFT_SIZE)
        .map(|i| 0.5 - 0.5 * (2.0 * std::f32::consts::PI * i as f32 / (FFT_SIZE as f32 - 1.0)).cos())
        .collect();
    // Bandas logarítmicas de 40 Hz a 16 kHz.
    let edges: Vec<usize> = (0..=BANDS)
        .map(|b| {
            let f = 40.0 * (16_000.0f32 / 40.0).powf(b as f32 / BANDS as f32);
            ((f / SAMPLE_RATE as f32) * FFT_SIZE as f32).round().max(1.0) as usize
        })
        .collect();

    let mut sys = load_system();
    let cpu_start = own_cpu_ms(&mut sys);
    let started = Instant::now();
    let frame_interval = Duration::from_secs_f64(1.0 / fps.max(1) as f64);
    let mut next_frame = started;
    let mut next_report = started + Duration::from_secs(1);

    let mut raw: VecDeque<u8> = VecDeque::new();
    let mut ring: VecDeque<f32> = VecDeque::from(vec![0.0; FFT_SIZE]);
    let mut buf = vec![Complex::new(0.0f32, 0.0); FFT_SIZE];
    let mut bands = [0.0f32; BANDS];
    let (mut sum_sq, mut n_samples, mut frames_rx) = (0f64, 0u64, 0u64);
    let (mut fft_count, mut fft_time) = (0u64, Duration::ZERO);
    let mut timeouts = 0u32;

    println!("Captura: {} · {} s · {} fps · FFT {} · {} bandas", mode_label, secs, fps, FFT_SIZE, BANDS);
    client.start_stream()?;
    while started.elapsed() < Duration::from_secs(secs) {
        if event.wait_for_event(100).is_err() {
            timeouts += 1;
        }
        loop {
            match capture.get_next_packet_size()? {
                Some(n) if n > 0 => {
                    capture.read_from_device_to_deque(&mut raw)?;
                }
                _ => break,
            }
        }
        while raw.len() >= block {
            let mut frame = [0u8; 8];
            for b in frame.iter_mut() {
                *b = raw.pop_front().unwrap();
            }
            let l = f32::from_le_bytes([frame[0], frame[1], frame[2], frame[3]]);
            let r = f32::from_le_bytes([frame[4], frame[5], frame[6], frame[7]]);
            let m = 0.5 * (l + r);
            sum_sq += (m * m) as f64;
            n_samples += 1;
            frames_rx += 1;
            ring.pop_front();
            ring.push_back(m);
        }
        let now = Instant::now();
        if now >= next_frame {
            next_frame += frame_interval;
            let t0 = Instant::now();
            for (i, s) in ring.iter().enumerate() {
                buf[i] = Complex::new(s * hann[i], 0.0);
            }
            fft.process(&mut buf);
            for b in 0..BANDS {
                let (lo, hi) = (edges[b], edges[b + 1].max(edges[b] + 1));
                let mag: f32 = buf[lo..hi].iter().map(|c| c.norm()).sum::<f32>() / (hi - lo) as f32;
                // Suavizado ataque/caída como haría el visualizador.
                let v = (mag / (FFT_SIZE as f32 / 4.0)).min(1.0);
                bands[b] = if v > bands[b] { 0.6 * v + 0.4 * bands[b] } else { 0.85 * bands[b] + 0.15 * v };
            }
            fft_time += t0.elapsed();
            fft_count += 1;
        }
        if now >= next_report {
            next_report += Duration::from_secs(1);
            let rms = if n_samples > 0 { (sum_sq / n_samples as f64).sqrt() } else { 0.0 };
            let db = if rms > 0.0 { 20.0 * rms.log10() } else { -120.0 };
            let top = bands.iter().enumerate().max_by(|a, b| a.1.total_cmp(b.1)).map(|(i, _)| i).unwrap_or(0);
            let bar: String = bands.iter().step_by(2).map(|v| [' ', '.', ':', '-', '=', '+', '*', '#'][(v * 7.99) as usize]).collect();
            println!("t={:>3}s rms={:>7.1} dBFS muestras={:>6} banda_max={:>2} |{}|", started.elapsed().as_secs(), db, n_samples, top, bar);
            sum_sq = 0.0;
            n_samples = 0;
        }
    }
    client.stop_stream()?;
    let wall_ms = started.elapsed().as_millis() as f64;
    let cpu_ms = (own_cpu_ms(&mut sys) - cpu_start) as f64;
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
    println!(
        "RESUMEN modo={} frames={} timeouts={} fft={} media_fft={:.1}us cpu={:.0}ms pared={:.0}ms cpu_1nucleo={:.2}% cpu_total={:.3}% ({} hilos)",
        mode_label,
        frames_rx,
        timeouts,
        fft_count,
        if fft_count > 0 { fft_time.as_secs_f64() * 1e6 / fft_count as f64 } else { 0.0 },
        cpu_ms,
        wall_ms,
        cpu_ms / wall_ms * 100.0,
        cpu_ms / wall_ms * 100.0 / cores,
        cores
    );
    Ok(())
}

/// Alternativa sin captura: medidor de pico de las sesiones de audio del árbol del proceso.
fn meter(pid: u32, secs: u64, hz: u32) -> Res<()> {
    let mut sys = load_system();
    let tree = tree_of(&sys, Pid::from_u32(pid));
    let device = DeviceEnumerator::new()?.get_default_device(Direction::Render)?;
    let enumerator = device.get_iaudiosessionmanager()?.get_audiosessionenumerator()?;
    let mut meters = Vec::new();
    for control in &enumerator {
        let control = control?;
        if tree.contains(&control.get_process_id()?) {
            meters.push(control.get_audiometerinformation()?);
        }
    }
    println!("Medidor: {} sesiones en el árbol de {} · {} s · {} Hz", meters.len(), pid, secs, hz);
    let cpu_start = own_cpu_ms(&mut sys);
    let started = Instant::now();
    let interval = Duration::from_secs_f64(1.0 / hz.max(1) as f64);
    let mut next_report = started + Duration::from_secs(1);
    let mut max_peak = 0f32;
    while started.elapsed() < Duration::from_secs(secs) {
        let peak = meters.iter().filter_map(|m| m.get_peak_value().ok()).fold(0f32, f32::max);
        max_peak = max_peak.max(peak);
        if Instant::now() >= next_report {
            next_report += Duration::from_secs(1);
            println!("t={:>3}s pico_max={:.3}", started.elapsed().as_secs(), max_peak);
            max_peak = 0.0;
        }
        std::thread::sleep(interval);
    }
    let wall_ms = started.elapsed().as_millis() as f64;
    let cpu_ms = (own_cpu_ms(&mut sys) - cpu_start) as f64;
    let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1) as f64;
    println!(
        "RESUMEN modo=medidor sesiones={} cpu={:.0}ms pared={:.0}ms cpu_1nucleo={:.2}% cpu_total={:.3}%",
        meters.len(),
        cpu_ms,
        wall_ms,
        cpu_ms / wall_ms * 100.0,
        cpu_ms / wall_ms * 100.0 / cores
    );
    Ok(())
}
