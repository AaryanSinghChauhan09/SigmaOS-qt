//! sigmaos-qt — SigmaOS Qt runtime detection and launcher CLI
#![forbid(unsafe_code)]

use sigmaos_qt::QtRuntime;
use std::env;
use std::path::PathBuf;
use std::process::{exit, Command};

const TOOLS: &[&str] = &[
    "qmake", "qmake6", "qtpaths", "cmake", "designer", "linguist", "uic", "rcc", "moc",
];

fn find_on_path(name: &str) -> Option<PathBuf> {
    let paths = env::var_os("PATH")?;
    for dir in env::split_paths(&paths) {
        let candidate = dir.join(name);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    None
}

fn detect() -> QtRuntime {
    let mut rt = QtRuntime::default();
    for tool in TOOLS {
        let present = find_on_path(tool).is_some();
        match *tool {
            "qmake" => rt.qmake = present,
            "qmake6" => rt.qmake6 = present,
            "qtpaths" => rt.qtpaths = present,
            "cmake" => rt.cmake = present,
            _ => {
                rt.tools.insert((*tool).to_string(), present);
            }
        }
    }
    rt
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-qt <command> [args]");
    eprintln!("commands:");
    eprintln!("  info                        detected Qt toolchain");
    eprintln!("  env                         Qt environment exports");
    eprintln!("  launch <app> [args...]      run a Qt application");
    eprintln!("  qmake [args...]             run qmake6 (or qmake)");
    eprintln!("  tool <name>                 check whether a Qt tool exists");
    exit(2);
}

fn run(cmd: &str, args: &[String]) -> Result<(), String> {
    let status = Command::new(cmd)
        .args(args)
        .env("QT_QPA_PLATFORM", "wayland")
        .status()
        .map_err(|e| format!("cannot run {cmd}: {e}"))?;
    if !status.success() {
        return Err(format!("{cmd} exited with {status}"));
    }
    Ok(())
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let rt = detect();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "info" => {
                println!("qmake:   {}", if rt.qmake { "yes" } else { "no" });
                println!("qmake6:  {}", if rt.qmake6 { "yes" } else { "no" });
                println!("qtpaths: {}", if rt.qtpaths { "yes" } else { "no" });
                println!("cmake:   {}", if rt.cmake { "yes" } else { "no" });
                match rt.major_version() {
                    Some(v) => println!("qt major: {v}"),
                    None => println!("qt major: (none detected)"),
                }
                for t in rt.detected_tools() {
                    println!("tool {t}: yes");
                }
                if !rt.is_usable() {
                    println!("status: no usable Qt toolchain");
                }
            }
            "env" => {
                let out = rt.render_env();
                if out.is_empty() {
                    println!("(no exports)");
                } else {
                    println!("{out}");
                }
            }
            "launch" => {
                if args.len() < 2 {
                    return Err("usage: sigmaos-qt launch <app> [args...]".into());
                }
                run(&args[1], &args[2..])?;
            }
            "qmake" => {
                let qmake = if rt.qmake6 {
                    find_on_path("qmake6")
                } else {
                    find_on_path("qmake")
                };
                let qmake = qmake.ok_or_else(|| "no qmake/qmake6 found on PATH".to_string())?;
                let qmake_str = qmake.to_string_lossy().to_string();
                run(&qmake_str, &args[1..])?;
            }
            "tool" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-qt tool <name>".into());
                }
                let present = find_on_path(&args[1]).is_some();
                println!("{}", if present { "yes" } else { "no" });
                if !present {
                    exit(1);
                }
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-qt: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
