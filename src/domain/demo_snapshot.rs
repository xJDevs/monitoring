//! Invented but believable data for `monitoring --demo`. Nothing here is read from this Mac: the
//! screenshot of the README comes from it. The processes go through the same grouping and status
//! light as the real ones.

use super::{
    app_group::ProcessSample,
    snapshot::{MacReading, MemoryUsage, Snapshot},
    status_light::MemoryPressure,
};

const MIB: u64 = 1024 * 1024;
const GIB: u64 = 1024 * MIB;
const LAUNCHD_PID: u32 = 1;

/// Name, path, memory in MiB and CPU in percent.
type DemoProcess = (&'static str, &'static str, u64, f32);

const CHROME: &str = "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome";
const CHROME_HELPERS: &str =
    "/Applications/Google Chrome.app/Contents/Frameworks/Google Chrome Framework.framework/Helpers";
const CLAUDE_APP: &str = "/Applications/Claude.app/Contents/MacOS/Claude";
const DISCLAIMER: &str = "/Applications/Claude.app/Contents/Helpers/disclaimer";
const SESSION_TEMP: &str = "/private/tmp/claude-501/s/demo/scratchpad";

/// Each app: its main process first, then the helpers it launched.
#[rustfmt::skip]
const DEMO_APPS: &[&[DemoProcess]] = &[
    &[
        ("Slack", "/Applications/Slack.app/Contents/MacOS/Slack", 310, 1.2),
        ("Slack Helper (Renderer)", "/Applications/Slack.app/Contents/Frameworks/Slack Helper (Renderer).app", 420, 2.4),
        ("Slack Helper (GPU)", "/Applications/Slack.app/Contents/Frameworks/Slack Helper (GPU).app", 140, 0.8),
        ("Slack Helper", "/Applications/Slack.app/Contents/Frameworks/Slack Helper.app", 60, 0.1),
    ],
    &[
        ("Code", "/Applications/Visual Studio Code.app/Contents/MacOS/Electron", 280, 1.5),
        ("Code Helper (Renderer)", "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Renderer).app", 520, 3.8),
        ("Code Helper (Plugin)", "/Applications/Visual Studio Code.app/Contents/Frameworks/Code Helper (Plugin).app", 310, 2.1),
    ],
    &[
        ("stable", "/Applications/Warp.app/Contents/MacOS/stable", 610, 5.5),
        ("terminal-server", "/Applications/Warp.app/Contents/MacOS/terminal-server", 90, 0.3),
    ],
    &[
        ("Notion", "/Applications/Notion.app/Contents/MacOS/Notion", 210, 0.4),
        ("Notion Helper (Renderer)", "/Applications/Notion.app/Contents/Frameworks/Notion Helper (Renderer).app", 360, 0.7),
    ],
    &[
        ("Spotify", "/Applications/Spotify.app/Contents/MacOS/Spotify", 190, 1.8),
        ("Spotify Helper", "/Applications/Spotify.app/Contents/Frameworks/Spotify Helper.app", 230, 0.6),
    ],
];

const SPOTLIGHT_SUPPORT: &str =
    "/System/Library/Frameworks/CoreServices.framework/Frameworks/Metadata.framework/Support";

#[rustfmt::skip]
const DEMO_SYSTEM: &[DemoProcess] = &[
    ("kernel_task", "", 820, 4.1),
    ("WindowServer", "/System/Library/PrivateFrameworks/SkyLight.framework/Resources/WindowServer", 690, 8.3),
    ("mds_stores", SPOTLIGHT_SUPPORT, 940, 38.0),
    ("mdworker_shared", SPOTLIGHT_SUPPORT, 180, 6.2),
    ("photoanalysisd", "/System/Library/PrivateFrameworks/PhotoAnalysis.framework/Versions/A/Support/photoanalysisd", 320, 2.7),
    ("cloudd", "/System/Library/PrivateFrameworks/CloudKitDaemon.framework/Support/cloudd", 110, 0.4),
    ("bird", "/System/Library/PrivateFrameworks/CloudDocsDaemon.framework/Versions/A/Support/bird", 90, 0.3),
    ("coreaudiod", "/usr/sbin/coreaudiod", 45, 1.0),
    ("Finder", "/System/Library/CoreServices/Finder.app/Contents/MacOS/Finder", 160, 0.2),
];

/// Invented projects and how many agent sessions each has open.
const DEMO_PROJECTS: [(&str, usize); 2] =
    [("/Users/demo/code/huerto", 3), ("/Users/demo/code/faro", 1)];

/// What one session runs: itself and the MCP it starts, with the `node` under it.
#[rustfmt::skip]
const DEMO_SESSION: [DemoProcess; 3] = [
    ("claude", "/opt/homebrew/bin/claude", 230, 1.1),
    ("python3", "/opt/homebrew/bin/python3", 130, 0.2),
    ("node", "/opt/homebrew/bin/node", 90, 0.4),
];

/// Builds the invented processes, each with the pid of who launched it.
struct DemoMac {
    tick: u64,
    next_pid: u32,
    processes: Vec<ProcessSample>,
}

impl DemoMac {
    fn add(
        &mut self,
        parent_pid: u32,
        process: (&str, &str, u64, f32),
        folder: Option<&str>,
    ) -> u32 {
        let (name, path, memory_mib, cpu_percent) = process;
        let pid = self.next_pid;
        self.next_pid += 1;
        let wobble_memory = 1.0 + 0.04 * wobble(self.tick, pid);
        let wobble_cpu = 1.0 + 0.45 * wobble(self.tick, pid + 11);
        self.processes.push(ProcessSample {
            pid,
            parent_pid: Some(parent_pid),
            name: name.to_string(),
            path: path.to_string(),
            working_directory: folder.map(str::to_string),
            is_automated_browser: false,
            is_measured: true,
            memory_bytes: (memory_mib as f32 * MIB as f32 * wobble_memory) as u64,
            cpu_percent: (cpu_percent * wobble_cpu).max(0.0),
        });
        pid
    }

    /// A Chrome and its helpers. One started in a folder is a robot's (Puppeteer's) Chrome.
    fn add_chrome(&mut self, renderer_count: u64, folder: Option<&str>) {
        let chrome = self.add(LAUNCHD_PID, ("Google Chrome", CHROME, 420, 6.0), folder);
        if let Some(main) = self.processes.last_mut() {
            main.is_automated_browser = folder.is_some();
        }
        let gpu = format!("{CHROME_HELPERS}/Google Chrome Helper (GPU).app");
        let renderer = format!("{CHROME_HELPERS}/Google Chrome Helper (Renderer).app");
        self.add(chrome, ("Google Chrome Helper (GPU)", &gpu, 380, 9.0), None);
        for index in 0..renderer_count {
            let memory_mib = 30 + (index * 37) % 75;
            let helper = (
                "Google Chrome Helper (Renderer)",
                renderer.as_str(),
                memory_mib,
                0.9,
            );
            self.add(chrome, helper, None);
        }
    }
}

/// The demo at refresh number `tick`: the same Mac, values that move a little every time.
pub fn demo_snapshot(tick: u64) -> Snapshot {
    let mut mac = DemoMac {
        tick,
        next_pid: 100,
        processes: Vec::new(),
    };
    for process in DEMO_SYSTEM {
        mac.add(LAUNCHD_PID, *process, None);
    }
    mac.add_chrome(37, None);
    for app in DEMO_APPS {
        if let Some((main, helpers)) = app.split_first() {
            let main_pid = mac.add(LAUNCHD_PID, *main, None);
            for helper in helpers {
                mac.add(main_pid, *helper, None);
            }
        }
    }
    let claude_app = mac.add(LAUNCHD_PID, ("Claude", CLAUDE_APP, 240, 0.9), None);
    for (folder, session_count) in DEMO_PROJECTS {
        for _ in 0..session_count {
            let disclaimer = mac.add(claude_app, ("disclaimer", DISCLAIMER, 1, 0.0), None);
            let session = mac.add(disclaimer, DEMO_SESSION[0], Some(folder));
            let mcp = mac.add(session, DEMO_SESSION[1], Some(folder));
            mac.add(mcp, DEMO_SESSION[2], None);
        }
    }
    mac.add_chrome(4, Some(SESSION_TEMP));
    mac.add_chrome(4, Some(SESSION_TEMP));
    mac.add(
        LAUNCHD_PID,
        ("ffmpeg", "/opt/homebrew/bin/ffmpeg", 640, 0.0),
        None,
    );
    let memory_wobble = (wobble(tick, 3) * 0.3 * GIB as f32) as i64;
    Snapshot::from_reading(MacReading {
        processes: mac.processes,
        memory: MemoryUsage {
            used_bytes: (26 * GIB + 400 * MIB).saturating_add_signed(memory_wobble),
            total_bytes: 32 * GIB,
            swap_used_bytes: 3 * GIB + 100 * MIB,
            swap_total_bytes: 4 * GIB,
        },
        cpu_percent: 46.0 + wobble(tick, 7) * 9.0,
        pressure: MemoryPressure::Warning,
        is_cpu_sustained_high: false,
    })
}

/// A smooth value in −1..1 that changes with each refresh and is different for each `seed`.
fn wobble(tick: u64, seed: u32) -> f32 {
    (tick as f32 * 0.9 + seed as f32 * 1.7).sin()
}
