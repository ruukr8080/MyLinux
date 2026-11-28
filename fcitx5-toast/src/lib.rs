use std::env;
use std::ffi::{CString, c_char, c_void};
use std::fs;
use std::io::{BufRead, BufReader};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub type ToastCallback = extern "C" fn(*mut c_void, *const c_char);

static RUNNING: AtomicBool = AtomicBool::new(false);
static WORKER: Mutex<Option<JoinHandle<()>>> = Mutex::new(None);

fn socket_path() -> PathBuf {
    if let Ok(rt) = env::var("XDG_RUNTIME_DIR") {
        PathBuf::from(rt).join("fcitx5-toast.sock")
    } else {
        PathBuf::from("/tmp/fcitx5-toast.sock")
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn fcitx5_rust_toast_start(ctx: *mut c_void, cb: ToastCallback) {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    let ctx_addr = ctx as usize;
    let handle = thread::spawn(move || {
        let sock = socket_path();
        let _ = fs::remove_file(&sock);
        let Ok(listener) = UnixListener::bind(&sock) else {
            RUNNING.store(false, Ordering::SeqCst);
            return;
        };
        let _ = listener.set_nonblocking(true);

        while RUNNING.load(Ordering::SeqCst) {
            match listener.accept() {
                Ok((stream, _)) => {
                    let mut reader = BufReader::new(stream);
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_ok() {
                        let msg = line.trim();
                        let text = if msg.is_empty() { "Copied!" } else { msg };
                        if let Ok(cstr) = CString::new(text) {
                            cb(ctx_addr as *mut c_void, cstr.as_ptr());
                        }
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(25));
                }
                Err(_) => break,
            }
        }
    });
    if let Ok(mut guard) = WORKER.lock() {
        *guard = Some(handle);
    }
}

#[unsafe(no_mangle)]
pub extern "C" fn fcitx5_rust_toast_stop() {
    if !RUNNING.swap(false, Ordering::SeqCst) {
        return;
    }
    let sock = socket_path();
    let _ = UnixStream::connect(&sock);
    if let Ok(mut guard) = WORKER.lock()
        && let Some(h) = guard.take()
    {
        let _ = h.join();
    }
}
