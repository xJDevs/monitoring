//! Spec A with invented rows: the color comes from pressure, the culprit from what caused it.

use super::{
    app_group::AppGroup,
    grouping::group_processes,
    status_light::{MemoryPressure, StatusLevel, status_light},
    test_processes::{CHROME_BINARY, in_folder, process, using},
};

/// Chrome weighs the most; the build uses the most processor; macOS is heavier than both.
fn rows() -> Vec<AppGroup> {
    group_processes(vec![
        using(process(0, 0, "kernel_task", ""), 9_000, 99.0),
        using(process(500, 1, "Google Chrome", CHROME_BINARY), 6_350, 20.0),
        using(
            in_folder(
                process(100, 1, "claude", "/opt/homebrew/bin/claude"),
                "/Users/ana/code/huerto",
            ),
            900,
            3.0,
        ),
        using(
            process(101, 100, "cargo", "/opt/homebrew/bin/cargo"),
            300,
            88.0,
        ),
        using(
            process(700, 50, "ffmpeg", "/opt/homebrew/bin/ffmpeg"),
            200,
            1.0,
        ),
    ])
}

#[test]
fn used_memory_does_not_decide_the_color_pressure_does() {
    let light = status_light(MemoryPressure::Normal, false, &rows());
    assert_eq!(light.level, StatusLevel::Fine);
    assert_eq!(light.culprit, None);
    assert_eq!(light.advice(), "No tienes que hacer nada.");
}

#[test]
fn red_from_memory_blames_the_heaviest_and_never_the_system() {
    let light = status_light(MemoryPressure::Critical, false, &rows());
    assert_eq!(light.level, StatusLevel::Squeezed);
    let culprit = light.culprit.clone().expect("a culprit when red");
    assert_eq!(
        (culprit.app_name.as_str(), culprit.usage.as_str()),
        ("Google Chrome", "6,2 GB")
    );
    assert_eq!(
        light.advice(),
        "Si la notas lenta, cierra las ventanas de Google Chrome que no estés usando."
    );
}

#[test]
fn a_busy_processor_alone_is_yellow_and_blames_by_processor() {
    let light = status_light(MemoryPressure::Normal, true, &rows());
    assert_eq!(light.level, StatusLevel::Tight);
    let culprit = light.culprit.clone().expect("a culprit when yellow");
    assert_eq!(culprit.app_name, "Claude Code · huerto");
    assert_eq!(culprit.usage, "91 % de procesador");
    assert_eq!(
        light.advice(),
        "Si la notas lenta, cierra las sesiones de huerto que no estés usando."
    );
}

#[test]
fn yellow_from_memory_stays_yellow() {
    let light = status_light(MemoryPressure::Warning, false, &rows());
    assert_eq!(light.level, StatusLevel::Tight);
}

#[test]
fn macos_pressure_levels_are_read_as_documented() {
    assert_eq!(
        MemoryPressure::from_sysctl_level(1),
        Some(MemoryPressure::Normal)
    );
    assert_eq!(
        MemoryPressure::from_sysctl_level(2),
        Some(MemoryPressure::Warning)
    );
    assert_eq!(
        MemoryPressure::from_sysctl_level(4),
        Some(MemoryPressure::Critical)
    );
    assert_eq!(MemoryPressure::from_sysctl_level(3), None);
}
