use crate::{LocalPtyCommandMode, LocalPtyProcessHandle, LocalPtySpawnConfig, spawn_local_pty};
use codux_terminal_core::{HeadlessTerminalScreen, TerminalPtyResponder, VtBackendKind};
use std::{
    fs,
    io::{Read, Write},
    path::PathBuf,
    process::Command,
    sync::{Arc, mpsc},
    thread,
    time::{Duration, Instant},
};

const TEST: &str = "windows_job::resize_tests::powershell_conpty_resize";
const CHILD: &str = "CODUX_T27_CHILD";
const FIXTURE: &str = r#"
$ErrorActionPreference = 'Stop'
$dir = $env:CODUX_T27_DIR
$deadline = [DateTime]::UtcNow.AddSeconds(60)
for ($i = 0; $i -lt 40; $i++) { [Console]::WriteLine(('history-{0:D2}' -f $i)) }
[Console]::WriteLine('LONG-abcdefghijklmnopqrstuvwxyz-ABCDEFGHIJKLMNOPQRSTUVWXYZ-0123456789-END')
[Console]::WriteLine('initial-ready')
for ($step = 1; $step -le 5; $step++) {
    while (-not (Test-Path -LiteralPath (Join-Path $dir "step-$step"))) {
        if ((Test-Path -LiteralPath (Join-Path $dir 'stop')) -or [DateTime]::UtcNow -gt $deadline) { exit 1 }
        Start-Sleep -Milliseconds 20
    }
    $size = '{0}x{1}' -f [Console]::WindowWidth, [Console]::WindowHeight
    [Console]::WriteLine("phase-$step-$size")
}
while (-not (Test-Path -LiteralPath (Join-Path $dir 'stop'))) {
    if ([DateTime]::UtcNow -gt $deadline) { exit 1 }
    Start-Sleep -Milliseconds 20
}
exit 0
"#;

fn vendored_module_path() -> PathBuf {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut std::ffi::c_void;
        fn GetModuleFileNameW(module: *mut std::ffi::c_void, path: *mut u16, size: u32) -> u32;
    }
    let name: Vec<_> = "conpty.dll\0".encode_utf16().collect();
    let handle = unsafe { GetModuleHandleW(name.as_ptr()) };
    assert!(!handle.is_null(), "vendored ConPTY was not loaded");
    let mut path = [0u16; 32768];
    let len = unsafe { GetModuleFileNameW(handle, path.as_mut_ptr(), path.len() as u32) };
    assert!(len > 0 && (len as usize) < path.len());
    PathBuf::from(String::from_utf16(&path[..len as usize]).unwrap())
}

struct Shell {
    control: LocalPtyProcessHandle,
    dir: PathBuf,
}

impl Shell {
    fn stop(&self) {
        fs::write(self.dir.join("stop"), []).unwrap();
        let deadline = Instant::now() + Duration::from_secs(8);
        while self.control.inner.job.active_processes().unwrap() != 0 {
            assert!(Instant::now() < deadline, "Job did not drain naturally");
            thread::sleep(Duration::from_millis(25));
        }
        let status = self.control.inner.child.lock().try_wait().unwrap().unwrap();
        assert_eq!(status.exit_code(), 0);
        println!("natural cleanup: Job active=0, shell exit=0, no kill");
    }
}

impl Drop for Shell {
    fn drop(&mut self) {
        // Release only this fixture even when an assertion panics.
        let _ = fs::write(self.dir.join("stop"), []);
        let deadline = Instant::now() + Duration::from_secs(8);
        while self.control.inner.job.active_processes().unwrap_or(1) != 0 {
            if Instant::now() >= deadline {
                eprintln!("fixture did not exit; Job close is emergency cleanup, not PASS");
                break;
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}

fn drain(screen: &mut HeadlessTerminalScreen, rx: &mpsc::Receiver<Vec<u8>>) {
    let deadline = Instant::now() + Duration::from_secs(5);
    while let Ok(bytes) = rx.recv_timeout(Duration::from_millis(350)) {
        screen.process(&bytes);
        assert!(Instant::now() < deadline, "ConPTY output did not settle");
    }
}

fn wait_marker(screen: &mut HeadlessTerminalScreen, rx: &mpsc::Receiver<Vec<u8>>, marker: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !screen.snapshot().data.contains(marker) {
        assert!(
            Instant::now() < deadline,
            "missing {marker}: {:?}",
            screen.snapshot().data
        );
        if let Ok(bytes) = rx.recv_timeout(Duration::from_millis(50)) {
            screen.process(&bytes);
        }
    }
    drain(screen, rx);
    let snapshot = screen.snapshot();
    assert!(snapshot.data.contains(marker));
    if marker.starts_with("phase-") {
        let row = (0..snapshot.rows).find(|&row| {
            let text: String = snapshot
                .cells
                .iter()
                .filter(|cell| cell.row == row as i32)
                .map(|cell| cell.text.as_str())
                .collect();
            text.starts_with(marker)
        });
        let row = row.expect("phase marker not contiguous at column zero");
        assert_eq!((snapshot.cursor.row, snapshot.cursor.col), (row + 1, 0));
    }
}

fn history_tokens(screen: &HeadlessTerminalScreen) -> Vec<String> {
    screen
        .primary_history()
        .unwrap()
        .1
        .into_iter()
        .filter_map(|(row, _)| {
            let start = row.find("history-")?;
            Some(row[start..start + 10].to_owned())
        })
        .collect()
}

fn assert_retained_content(screen: &HeadlessTerminalScreen) {
    let snapshot = screen.snapshot();
    let mut rows = screen.primary_history().unwrap().1;
    rows.extend((0..snapshot.rows).map(|row| {
        let text: String = snapshot
            .cells
            .iter()
            .filter(|cell| cell.row == row as i32)
            .map(|cell| cell.text.as_str())
            .collect();
        (text, snapshot.wrapped_rows[row])
    }));
    let tokens: Vec<_> = rows
        .iter()
        .filter_map(|(row, _)| {
            let start = row.find("history-")?;
            Some(row[start..start + 10].to_owned())
        })
        .collect();
    let expected: Vec<_> = (0..40).map(|i| format!("history-{i:02}")).collect();
    assert_eq!(
        tokens, expected,
        "history and active grid must retain each token once, in order"
    );
    let mut logical = String::new();
    for (row, wrapped) in &rows {
        logical.push_str(row.trim_end());
        if !wrapped {
            logical.push('\n');
        }
    }
    assert!(
        logical
            .contains("LONG-abcdefghijklmnopqrstuvwxyz-ABCDEFGHIJKLMNOPQRSTUVWXYZ-0123456789-END"),
        "long line not preserved across resize: {rows:?}"
    );
}

fn exercise(kind: VtBackendKind, dir: PathBuf) {
    fs::create_dir(&dir).unwrap();
    fs::write(dir.join("fixture.ps1"), FIXTURE).unwrap();
    let mut process = spawn_local_pty(LocalPtySpawnConfig {
        shell: std::env::var("ComSpec").unwrap(),
        cwd: Some(dir.to_string_lossy().into_owned()),
        initial_command: Some("powershell.exe -NoLogo -NoProfile -NonInteractive -ExecutionPolicy Bypass -File fixture.ps1".into()),
        cols: 80,
        rows: 8,
        env: [("CODUX_T27_DIR".into(), dir.to_string_lossy().into_owned())].into(),
        clear_env: false,
        command_mode: LocalPtyCommandMode::Default,
    }).unwrap();
    let shell = Shell {
        control: process.control,
        dir,
    };
    assert!(shell.control.inner.job.active_processes().unwrap() > 0);
    let loaded = vendored_module_path();
    let deployed = std::env::current_exe()
        .unwrap()
        .with_file_name("conpty.dll");
    assert_eq!(
        fs::canonicalize(&loaded).unwrap(),
        fs::canonicalize(deployed).unwrap()
    );
    let writer = parking_lot::Mutex::new(process.writer);
    let responder: TerminalPtyResponder = Arc::new(move |reply| {
        let mut writer = writer.lock();
        writer.write_all(reply).unwrap();
        writer.flush().unwrap();
    });
    let mut screen = HeadlessTerminalScreen::new_with_backend(kind, 80, 8, 500, Some(responder));
    assert_eq!(
        screen.backend_kind(),
        kind,
        "{:?}",
        screen.backend_fallback_reason()
    );
    let (tx, rx) = mpsc::channel();
    let mut capture = fs::File::create(shell.dir.join("stream.ans")).unwrap();
    let reader = thread::spawn(move || {
        let mut buffer = [0; 4096];
        while let Ok(count) = process.reader.read(&mut buffer) {
            if count == 0 {
                break;
            }
            capture.write_all(&buffer[..count]).unwrap();
            if tx.send(buffer[..count].to_vec()).is_err() {
                break;
            }
        }
    });
    wait_marker(&mut screen, &rx, "initial-ready");
    assert_retained_content(&screen);
    let history = history_tokens(&screen);
    assert!(history.len() >= 30, "history: {history:?}");
    for (i, token) in history.iter().enumerate() {
        assert_eq!(token, &format!("history-{i:02}"));
    }
    println!(
        "{kind:?}: initial history {} rows, loaded {}",
        history.len(),
        loaded.display()
    );
    for (step, sizes) in [
        vec![(80, 16)],
        vec![(40, 8)],
        vec![(100, 20)],
        (0..32)
            .map(|i| (40 + i % 19, 8 + i % 7))
            .chain([(80, 12)])
            .collect(),
        vec![(80, 8)],
    ]
    .into_iter()
    .enumerate()
    {
        let old = history_tokens(&screen);
        let old_history = screen.primary_history().unwrap();
        let old_history_count = screen.snapshot().total_lines - screen.snapshot().rows;
        for (cols, rows) in sizes.iter().copied() {
            shell.control.resize(cols, rows).unwrap();
            screen.resize(cols as usize, rows as usize);
            while let Ok(bytes) = rx.try_recv() {
                screen.process(&bytes);
            }
        }
        drain(&mut screen, &rx);
        let (cols, rows) = *sizes.last().unwrap();
        let after = history_tokens(&screen);
        if kind == VtBackendKind::Ghostty {
            assert!(
                after.starts_with(&old),
                "retained history changed on resize: before={old:?} after={after:?}"
            );
            if step == 0 {
                assert_eq!(after, old, "growing active area pulled history");
                assert_eq!(screen.primary_history().unwrap(), old_history);
                let grown = screen.snapshot();
                assert_eq!(grown.total_lines - grown.rows, old_history_count);
            }
        }
        fs::write(shell.dir.join(format!("step-{}", step + 1)), []).unwrap();
        let marker = format!("phase-{}-{cols}x{rows}", step + 1);
        wait_marker(&mut screen, &rx, &marker);
        assert_retained_content(&screen);
        let snapshot = screen.snapshot();
        assert_eq!(
            (snapshot.cols, snapshot.rows),
            (cols as usize, rows as usize)
        );
        assert!(
            snapshot
                .cells
                .iter()
                .all(|c| c.row >= 0 && c.row < rows as i32 && c.col + c.width <= cols as usize)
        );
        assert!(snapshot.cursor.row < rows as usize && snapshot.cursor.col < cols as usize);
        drain(&mut screen, &rx);
        assert_eq!(screen.snapshot(), snapshot, "snapshot did not converge");
        let retained = history_tokens(&screen);
        if kind == VtBackendKind::Ghostty {
            assert!(
                retained.starts_with(&history),
                "lost history after {marker}: {retained:?}"
            );
        }
        println!(
            "{kind:?}: {marker}, {} resize calls, history {}, cursor {:?}, stable snapshot",
            sizes.len(),
            retained.len(),
            snapshot.cursor
        );
    }
    let final_snapshot = screen.snapshot();
    let final_rows: Vec<String> = (0..final_snapshot.rows)
        .map(|row| {
            let text: String = final_snapshot
                .cells
                .iter()
                .filter(|cell| cell.row == row as i32)
                .map(|cell| cell.text.as_str())
                .collect();
            text.trim_end().to_owned()
        })
        .collect();
    assert_eq!(
        final_rows,
        [
            "LONG-abcdefghijklmnopqrstuvwxyz-ABCDEFGHIJKLMNOPQRSTUVWXYZ-0123456789-END",
            "initial-ready",
            "phase-1-80x16",
            "phase-2-40x8",
            "phase-3-100x20",
            "phase-4-80x12",
            "phase-5-80x8",
            "",
        ]
    );
    assert!(final_snapshot.wrapped_rows.iter().all(|wrapped| !wrapped));
    assert_eq!(history_tokens(&screen).len(), 40);
    println!("{kind:?}: final eight rows and all forty history tokens match");
    shell.stop();
    drop(shell);
    drop(screen);
    drop(rx);
    reader.join().unwrap();
}

#[test]
fn powershell_conpty_resize() {
    if let Some(dir) = std::env::var_os(CHILD) {
        let dir = PathBuf::from(dir);
        exercise(VtBackendKind::Alacritty, dir.join("alacritty"));
        #[cfg(feature = "ghostty-vt")]
        exercise(VtBackendKind::Ghostty, dir.join("ghostty"));
        return;
    }
    // The production facade loads the native DLL beside its executable.
    // Keep the deployment isolated from all other Cargo test executables.
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let root = manifest.parent().unwrap().parent().unwrap();
    let dir = root
        .join("target/t27-conpty-20261206")
        .join(uuid::Uuid::new_v4().to_string());
    fs::create_dir_all(&dir).unwrap();
    let exe = dir.join("resize-tests.exe");
    fs::copy(std::env::current_exe().unwrap(), &exe).unwrap();
    for file in ["conpty.dll", "OpenConsole.exe"] {
        fs::copy(
            root.join("apps/desktop/resources/conpty/x64").join(file),
            dir.join(file),
        )
        .unwrap();
    }
    #[cfg(feature = "ghostty-vt")]
    fs::copy(
        std::env::var_os("CODUX_T21_TEST_DLL").expect("pinned native DLL path"),
        dir.join("ghostty-vt.dll"),
    )
    .unwrap();
    let output = Command::new(exe)
        .args(["--exact", TEST, "--nocapture"])
        .env(CHILD, &dir)
        .current_dir(&dir)
        .output()
        .unwrap();
    println!("{}", String::from_utf8_lossy(&output.stdout));
    eprintln!("{}", String::from_utf8_lossy(&output.stderr));
    assert!(
        output.status.success(),
        "isolated test failed: {}",
        output.status
    );
}
