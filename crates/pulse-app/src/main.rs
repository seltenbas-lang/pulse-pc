// no black console window behind Pulse on Windows (release builds)
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

fn main() {
    let code = match pulse_app::run(pulse_app::Platform::desktop()) {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("pulse: {e}");
            1
        }
    };
    // Settings and the queue are saved by now. End the process here: the audio output, the network
    // runtime and downloads still running in the background would otherwise keep pulse.exe alive
    // after its window is closed.
    if code == 0 {
        pulse_app::end_process();
    }
    std::process::exit(code);
}
