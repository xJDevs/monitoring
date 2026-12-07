//! Invented but believable data for `monitoring --demo`. Nothing here is read from this Mac: the
//! screenshot of the README comes from it.

use super::{
    app_group::{AppGroup, AppKind, DEVELOPER_GROUP_NAME, ProcessSample, SYSTEM_GROUP_NAME},
    format::format_bytes,
    snapshot::{MemoryUsage, Snapshot},
    status_light::{Culprit, StatusLevel, StatusLight},
};

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;

/// Name, path, memory in MiB and CPU in percent.
type DemoProcess = (&'static str, &'static str, u64, f32);

const CHROME_PATH: &str = "/Applications/Google Chrome.app";
const CHROME_HELPERS: &str =
    "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers";

#[rustfmt::skip]
const DEMO_APPS: &[(&str, &str, &[DemoProcess])] = &[
    ("Slack", "/Applications/Slack.app", &[
        ("Slack", "/Applications/Slack.app/Contents/MacOS/Slack", 310, 1.2),
        ("Slack Helper (Renderer)", "/Applications/Slack.app/Contents/Frameworks/Slack Helper (Renderer).app", 420, 2.4),
        ("Slack Helper (GPU)", "/Applications/Slack.app/Contents/Frameworks/Slack Helper (GPU).app", 140, 0.8),
        ("Slack Helper", "/Applications/Slack.app/Contents/Frameworks/Slack Helper.app", 60, 0.1),
    ]),
    ("Visual Studio Code", "/Applications/Visual Studio Code.app", &[
        ("Code", "/Applications/Visual Studio Code.app/Contents/MacOS/Electron", 280, 1.5),
        ("Code Helper (Renderer)", "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Renderer).app", 520, 3.8),
        ("Code Helper (Plugin)", "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Plugin).app", 310, 2.1),
        ("Code Helper (GPU)", "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (GPU).app", 120, 0.9),
    ]),
    ("Claude", "/Applications/Claude.app", &[
        ("Claude", "/Applications/Claude.app/Contents/MacOS/Claude", 240, 0.9),
        ("Claude Helper (Renderer)", "/Applications/Claude.app/Contents/Frameworks/Claude Helper (Renderer).app", 480, 4.2),
        ("Claude Helper (GPU)", "/Applications/Claude.app/Contents/Frameworks/Claude Helper (GPU).app", 130, 1.1),
    ]),
    ("Warp", "/Applications/Warp.app", &[
        ("stable", "/Applications/Warp.app/Contents/MacOS/stable", 610, 5.5),
        ("terminal-server", "/Applications/Warp.app/Contents/MacOS/terminal-server", 90, 0.3),
    ]),
    ("Notion", "/Applications/Notion.app", &[
        ("Notion", "/Applications/Notion.app/Contents/MacOS/Notion", 210, 0.4),
        ("Notion Helper (Renderer)", "/Applications/Notion.app/Contents/Frameworks/Notion Helper (Renderer).app", 360, 0.7),
    ]),
    ("Spotify", "/Applications/Spotify.app", &[
        ("Spotify", "/Applications/Spotify.app/Contents/MacOS/Spotify", 190, 1.8),
        ("Spotify Helper", "/Applications/Spotify.app/Contents/Frameworks/Spotify Helper.app", 230, 0.6),
    ]),
];

const SPOTLIGHT_SUPPORT: &str =
    "/System/Library/Frameworks/CoreServices.framework/Frameworks/Metadata.framework/Support";

#[rustfmt::skip]
const DEMO_SYSTEM: &[DemoProcess] = &[
    ("kernel_task", "/kernel_task", 820, 4.1),
    ("WindowServer", "/System/Library/PrivateFrameworks/SkyLight.framework/Resources/WindowServer", 690, 8.3),
    ("mds_stores", SPOTLIGHT_SUPPORT, 940, 38.0),
    ("mdworker_shared", SPOTLIGHT_SUPPORT, 180, 6.2),
    ("photoanalysisd", "/System/Library/PrivateFrameworks/PhotoAnalysis.framework/Versions/A/Support/photoanalysisd", 320, 2.7),
    ("cloudd", "/System/Library/PrivateFrameworks/CloudKitDaemon.framework/Support/cloudd", 110, 0.4),
    ("bird", "/System/Library/PrivateFrameworks/CloudDocsDaemon.framework/Versions/A/Support/bird", 90, 0.3),
    ("coreaudiod", "/usr/sbin/coreaudiod", 45, 1.0),
    ("Finder", "/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder", 160, 0.2),
    ("launchd", "/sbin/launchd", 30, 0.1),
];

#[rustfmt::skip]
const DEMO_DEVELOPER: &[DemoProcess] = &[
    ("rust-analyzer", "/opt/homebrew/bin/rust-analyzer", 980, 3.4),
    ("node", "/opt/homebrew/bin/node", 420, 1.9),
    ("claude", "/opt/homebrew/bin/claude", 380, 2.2),
    ("cargo", "/opt/homebrew/bin/cargo", 260, 11.0),
    ("python3", "/opt/homebrew/bin/python3", 140, 0.5),
];

/// The demo at refresh number `tick`: the same apps, values that move a little every time.
pub fn demo_snapshot(tick: u64) -> Snapshot {
    let mut next_pid = 400;
    let mut apps = vec![chrome(tick, &mut next_pid)];
    for (name, bundle_path, processes) in DEMO_APPS {
        let kind = AppKind::Bundle {
            bundle_path: (*bundle_path).to_string(),
        };
        apps.push(group(name, kind, processes, tick, &mut next_pid));
    }
    apps.push(group(
        SYSTEM_GROUP_NAME,
        AppKind::System,
        DEMO_SYSTEM,
        tick,
        &mut next_pid,
    ));
    apps.push(group(
        DEVELOPER_GROUP_NAME,
        AppKind::Developer,
        DEMO_DEVELOPER,
        tick,
        &mut next_pid,
    ));
    let chrome_memory = apps[0].memory_bytes();
    let memory_wobble = (wobble(tick, 3) * 0.3 * GIB as f32) as i64;
    Snapshot {
        status: StatusLight {
            level: StatusLevel::Tight,
            culprit: Some(Culprit {
                app_name: "Google Chrome".to_string(),
                usage: format_bytes(chrome_memory),
            }),
        },
        memory: MemoryUsage {
            used_bytes: (26 * GIB + 400 * MIB).saturating_add_signed(memory_wobble),
            total_bytes: 32 * GIB,
            swap_used_bytes: 3 * GIB + 100 * MIB,
            swap_total_bytes: 4 * GIB,
        },
        cpu_percent: 46.0 + wobble(tick, 7) * 9.0,
        apps,
    }
}

/// Chrome: one main process, the GPU, 8 helpers and 30 renderers. About 3,2 GB in 40 processes.
fn chrome(tick: u64, next_pid: &mut u32) -> AppGroup {
    let mut processes = vec![
        sample(
            "Google Chrome",
            &format!("{CHROME_PATH}/Contents/MacOS/Google Chrome"),
            420,
            6.0,
            tick,
            next_pid,
        ),
        sample(
            "Google Chrome Helper (GPU)",
            &format!("{CHROME_HELPERS}/Google Chrome Helper (GPU).app"),
            380,
            9.0,
            tick,
            next_pid,
        ),
    ];
    for _ in 0..8 {
        processes.push(sample(
            "Google Chrome Helper",
            &format!("{CHROME_HELPERS}/Google Chrome Helper.app"),
            60,
            0.4,
            tick,
            next_pid,
        ));
    }
    for index in 0..30 {
        let memory_mib = 30 + (index * 37) % 75;
        let path = format!("{CHROME_HELPERS}/Google Chrome Helper (Renderer).app");
        processes.push(sample(
            "Google Chrome Helper (Renderer)",
            &path,
            memory_mib,
            0.9,
            tick,
            next_pid,
        ));
    }
    AppGroup {
        name: "Google Chrome".to_string(),
        kind: AppKind::Bundle {
            bundle_path: CHROME_PATH.to_string(),
        },
        processes,
    }
}

fn group(
    name: &str,
    kind: AppKind,
    processes: &[DemoProcess],
    tick: u64,
    next_pid: &mut u32,
) -> AppGroup {
    let processes = processes
        .iter()
        .map(|(process_name, path, memory_mib, cpu_percent)| {
            sample(
                process_name,
                path,
                *memory_mib,
                *cpu_percent,
                tick,
                next_pid,
            )
        })
        .collect();
    AppGroup {
        name: name.to_string(),
        kind,
        processes,
    }
}

fn sample(
    name: &str,
    path: &str,
    memory_mib: u64,
    cpu_percent: f32,
    tick: u64,
    next_pid: &mut u32,
) -> ProcessSample {
    let pid = *next_pid;
    *next_pid += 1;
    let memory_bytes = (memory_mib as f32 * MIB as f32 * (1.0 + 0.04 * wobble(tick, pid))) as u64;
    ProcessSample {
        pid,
        name: name.to_string(),
        path: path.to_string(),
        memory_bytes,
        cpu_percent: (cpu_percent * (1.0 + 0.45 * wobble(tick, pid + 11))).max(0.0),
    }
}

/// A smooth value in −1..1 that changes with each refresh and is different for each `seed`.
fn wobble(tick: u64, seed: u32) -> f32 {
    (tick as f32 * 0.9 + seed as f32 * 1.7).sin()
}
