//! The USB side, on its own thread: stores changes in the macropad and hears its keys.
//! The pad cannot tell what is stored in it, so the last known state is kept in a file.
use crate::codes::{self, Action};
use hidapi::{HidApi, HidDevice};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const VENDOR: u16 = 0x1189;
const PRODUCT: u16 = 0x8890;
const SETUP: i32 = 1; // the interface that takes settings
/// Changes are stored after this much calm.
const SETTLE: Duration = Duration::from_millis(600);

pub type Keys = [Action; 7];
/// The keys in the pad's own order, and whether it stands with the knob on top.
pub type Setup = (Keys, bool);

pub enum Event {
    Connected,
    Gone(Problem),
    Pressed(usize),
    Saved,
    NotSaved,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Problem {
    Missing,
    NoAccess,
}

fn file() -> Option<PathBuf> {
    let var = |n: &str| std::env::var_os(n).filter(|v| !v.is_empty()).map(PathBuf::from);
    let folder = var("XDG_CONFIG_HOME").or_else(|| var("APPDATA")).or_else(|| Some(var("HOME")?.join(".config")))?;
    Some(folder.join("ch552-macropad/keys.txt"))
}

pub fn known() -> Setup {
    file().and_then(|f| std::fs::read_to_string(f).ok()).and_then(|t| codes::read_all(&t)).unwrap_or_else(|| (codes::original(), false))
}

fn remember((keys, upright): &Setup) -> std::io::Result<()> {
    let f = file().ok_or(std::io::ErrorKind::NotFound)?;
    std::fs::create_dir_all(f.parent().unwrap())?;
    std::fs::write(f.with_extension("new"), codes::write_all(keys, *upright))?;
    std::fs::rename(f.with_extension("new"), f)
}

pub fn start(wake: impl Fn() + Send + 'static) -> (Sender<Setup>, Receiver<Event>, JoinHandle<()>) {
    let (order_tx, order_rx) = channel();
    let (event_tx, event_rx) = channel();
    let thread = std::thread::spawn(move || run(order_rx, event_tx, wake));
    (order_tx, event_rx, thread)
}

fn run(orders: Receiver<Setup>, events: Sender<Event>, wake: impl Fn()) {
    let Ok(mut api) = HidApi::new() else { return };
    let mut stored = known();
    let mut wanted: Option<(Setup, Instant)> = None;
    let mut last = None;
    let say = |e| {
        let alive = events.send(e).is_ok();
        wake();
        alive
    };
    loop {
        match connect(&mut api) {
            Ok(ports) => {
                last = None;
                if !say(Event::Connected) || serve(&ports, &orders, &say, &mut stored, &mut wanted) {
                    return;
                }
            }
            Err(p) => {
                if last != Some(p) {
                    last = Some(p);
                    if !say(Event::Gone(p)) {
                        return;
                    }
                }
                match orders.recv_timeout(Duration::from_millis(500)) {
                    Ok(k) => wanted = Some((k, Instant::now() + SETTLE)),
                    Err(RecvTimeoutError::Timeout) => {}
                    Err(RecvTimeoutError::Disconnected) => return,
                }
            }
        }
    }
}

type Ports = Vec<(i32, HidDevice)>;

fn connect(api: &mut HidApi) -> Result<Ports, Problem> {
    api.refresh_devices().map_err(|_| Problem::Missing)?;
    let mut found: Vec<_> = api.device_list().filter(|d| d.vendor_id() == VENDOR && d.product_id() == PRODUCT).map(|d| (d.interface_number(), d.path().to_owned())).collect();
    found.sort();
    found.dedup();
    if !found.iter().any(|f| f.0 == SETUP) {
        return Err(Problem::Missing);
    }
    let ports: Ports = found.into_iter().filter_map(|(i, path)| Some((i, api.open_path(&path).ok()?))).collect();
    // elsewhere than on Linux the keys may stay closed; storing works without hearing them
    if ports.iter().any(|p| p.0 == SETUP) { Ok(ports) } else { Err(Problem::NoAccess) }
}

/// Just eight bytes and the zero for "no report number": the 64 it asks for make it fall silent until it is replugged.
fn send(dev: &HidDevice, m: &[u8; 8], pause: u64) -> Result<(), hidapi::HidError> {
    let mut out = [0u8; 9];
    out[1..].copy_from_slice(m);
    dev.write(&out)?;
    std::thread::sleep(Duration::from_millis(pause)); // it says nothing, so give it time
    Ok(())
}

fn store(dev: &HidDevice, button: usize, a: &Action) -> Result<(), hidapi::HidError> {
    let [content, kind] = a.messages(button);
    send(dev, &content, 20)?;
    send(dev, &kind, 600) // sooner, and it takes the next one for a part of this
}

/// Until the pad goes away (false) or the window is closed (true).
fn serve(ports: &Ports, orders: &Receiver<Setup>, say: &impl Fn(Event) -> bool, stored: &mut Setup, wanted: &mut Option<(Setup, Instant)>) -> bool {
    let setup = &ports.iter().find(|p| p.0 == SETUP).unwrap().1;
    loop {
        let mut closing = false;
        match orders.recv_timeout(Duration::from_millis(15)) {
            Ok(k) => *wanted = Some((orders.try_iter().last().unwrap_or(k), Instant::now() + SETTLE)),
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => closing = true,
        }
        if let Some(((keys, upright), _)) = wanted.as_ref().filter(|w| closing || Instant::now() >= w.1).cloned() {
            // the first message after plugging in can get lost; there is no button 0
            if stored.0 != keys && send(setup, &[0; 8], 600).is_err() {
                return closing;
            }
            for i in 0..codes::BUTTONS {
                if keys[i] != stored.0[i] {
                    if store(setup, i, &keys[i]).is_err() {
                        return closing; // what is missing follows once it is back
                    }
                    stored.0[i] = keys[i].clone();
                }
            }
            stored.1 = upright;
            *wanted = None;
            say(if remember(stored).is_ok() { Event::Saved } else { Event::NotSaved });
        }
        if closing {
            return true;
        }
        for (interface, dev) in ports {
            let mut buf = [0u8; 64];
            loop {
                match dev.read_timeout(&mut buf, 0) {
                    Ok(0) => break,
                    Ok(n) => {
                        if let Some(i) = stored.0.iter().position(|a| a.sends(*interface, &buf[..n])) {
                            say(Event::Pressed(i));
                        }
                    }
                    Err(_) => return false,
                }
            }
        }
    }
}

/// Linux only: whoever is logged in may use this macropad. Only the pad is announced again, no other keyboard or mouse.
pub fn grant() -> bool {
    const SCRIPT: &str = r#"printf '%s\n' 'KERNEL=="hidraw*", KERNELS=="0003:1189:8890.*", TAG+="uaccess"' > /etc/udev/rules.d/70-ch552-macropad.rules && udevadm control --reload && for d in /sys/class/hidraw/*; do if grep -qs :00001189:00008890 $d/device/uevent; then udevadm trigger --action=add $d; fi; done && udevadm settle"#;
    cfg!(target_os = "linux") && std::process::Command::new("pkexec").args(["sh", "-c", SCRIPT]).status().is_ok_and(|s| s.success())
}
