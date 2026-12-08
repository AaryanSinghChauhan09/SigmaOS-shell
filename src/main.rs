//! SigmaOS-shell CLI — desktop shell services: app launcher, notifications,
//! component state.
//!
//! Commands:
//!   apps [query]                 Search registered apps (indexes .desktop files)
//!   run <query>                  Resolve best app match and print its Exec
//!   notify <app> <summary> [body] [--timeout ms]
//!   notifications [--history]    List active (or all) notifications
//!   dismiss <id>
//!   components                   List shell components + enabled state
//!   enable|disable <component>   Panel|Launcher|NotificationCenter|SystemTray|ClockWidget
//!
//! Notifications persist at $XDG_STATE_HOME/sigmaos/shell-notifications.json.

use sigmaos_shell::{DesktopShell, NotificationCenter, ShellComponent};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    if let Some(xdg) = std::env::var_os("XDG_STATE_HOME") {
        return PathBuf::from(xdg).join("sigmaos/shell-notifications.json");
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/state/sigmaos/shell-notifications.json");
    }
    PathBuf::from("/tmp/sigmaos-shell-notifications.json")
}

fn desktop_dirs() -> Vec<PathBuf> {
    let mut dirs = vec![PathBuf::from("/usr/share/applications")];
    if let Some(home) = std::env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".local/share/applications"));
    }
    dirs
}

fn usage() -> ! {
    eprintln!("Usage: sigmaos-shell <command> [args]");
    eprintln!("Commands: apps run notify notifications dismiss components enable disable");
    exit(2);
}

fn comp_from(s: &str) -> Option<ShellComponent> {
    match s.to_ascii_lowercase().as_str() {
        "panel" => Some(ShellComponent::Panel),
        "launcher" => Some(ShellComponent::Launcher),
        "notificationcenter" | "notifications" | "notifcenter" => {
            Some(ShellComponent::NotificationCenter)
        }
        "systemtray" | "tray" => Some(ShellComponent::SystemTray),
        "clockwidget" | "clock" => Some(ShellComponent::ClockWidget),
        _ => None,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let spath = state_path();
    let mut shell = DesktopShell::new();
    shell.notifications = NotificationCenter::load(&spath, 5).unwrap_or_else(|e| {
        eprintln!("sigmaos-shell: {e}");
        exit(1);
    });
    let mut dirty = false;

    // preload launcher index lazily for app commands
    let needs_apps = matches!(args[0].as_str(), "apps" | "run");
    if needs_apps {
        for d in desktop_dirs() {
            shell.launcher.load_desktop_dir(&d);
        }
    }

    match args[0].as_str() {
        "apps" => {
            let q = args.get(1).map(String::as_str).unwrap_or("");
            if q.is_empty() {
                // no query → just report index size (search requires non-empty)
                println!("(apps indexed — pass a query to search)");
                return;
            }
            match shell.launcher.search(q) {
                Ok(results) => {
                    for app in results.iter().take(20) {
                        println!("{}\t{}", app.name, app.exec);
                    }
                }
                Err(e) => {
                    eprintln!("sigmaos-shell: {e}");
                    exit(1);
                }
            }
        }
        "run" => {
            let q = args.iter().skip(1).cloned().collect::<Vec<_>>().join(" ");
            if q.is_empty() {
                usage();
            }
            match shell.launcher.search(&q) {
                Ok(results) => {
                    if let Some(app) = results.first() {
                        println!("{}", app.exec);
                    } else {
                        eprintln!("sigmaos-shell: no app matching {q:?}");
                        exit(1);
                    }
                }
                Err(e) => {
                    eprintln!("sigmaos-shell: {e}");
                    exit(1);
                }
            }
        }
        "notify" => {
            let app = args.get(1).map(String::as_str).unwrap_or_else(|| usage());
            let summary = args.get(2).map(String::as_str).unwrap_or_else(|| usage());
            let body = args.get(3).map(String::as_str).unwrap_or("");
            let timeout: u32 = args
                .iter()
                .position(|a| a == "--timeout")
                .and_then(|i| args.get(i + 1))
                .and_then(|s| s.parse().ok())
                .unwrap_or(5000);
            match shell.notifications.push(app, summary, body, timeout) {
                Ok(id) => {
                    dirty = true;
                    println!("notification {id}");
                }
                Err(e) => {
                    eprintln!("sigmaos-shell: {e}");
                    exit(1);
                }
            }
        }
        "notifications" => {
            let history = args.iter().any(|a| a == "--history");
            let all: Vec<_> = if history {
                shell.notifications.history().to_vec()
            } else {
                shell.notifications.active().iter().cloned().collect()
            };
            if all.is_empty() {
                println!("(none)");
            }
            for n in all {
                println!("#{} [{}] {} — {}", n.id, n.app, n.summary, n.body);
            }
        }
        "dismiss" => {
            let id: u32 = args
                .get(1)
                .and_then(|s| s.parse().ok())
                .unwrap_or_else(|| usage());
            match shell.notifications.dismiss(id) {
                Ok(()) => {
                    dirty = true;
                    println!("dismissed {id}");
                }
                Err(e) => {
                    eprintln!("sigmaos-shell: {e}");
                    exit(1);
                }
            }
        }
        "components" => {
            for c in [
                ShellComponent::Panel,
                ShellComponent::Launcher,
                ShellComponent::NotificationCenter,
                ShellComponent::SystemTray,
                ShellComponent::ClockWidget,
            ] {
                println!(
                    "{:?}\t{}",
                    c,
                    if shell.is_enabled(c) { "on" } else { "off" }
                );
            }
        }
        "enable" | "disable" => {
            let name = args.get(1).map(String::as_str).unwrap_or_else(|| usage());
            let c = comp_from(name).unwrap_or_else(|| {
                eprintln!("sigmaos-shell: unknown component {name:?}");
                exit(2);
            });
            let r = if args[0] == "enable" {
                shell.enable(c)
            } else {
                shell.disable(c)
            };
            match r {
                Ok(()) => println!("{name} {}", args[0]),
                Err(e) => {
                    eprintln!("sigmaos-shell: {e}");
                    exit(1);
                }
            }
        }
        _ => usage(),
    }

    if dirty {
        if let Some(parent) = spath.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Err(e) = shell.notifications.save(&spath) {
            eprintln!("sigmaos-shell: failed to save notifications: {e}");
            exit(1);
        }
    }
}
