use std::process::Command;

#[cfg(target_os = "windows")]
pub fn connect(host: &str) -> Result<(), String> {
    Command::new("wt.exe")
        .args(["new-tab", "ssh.exe", "--", host])
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("Could not open Windows Terminal. {error}"))
}

#[cfg(target_os = "macos")]
pub fn connect(host: &str) -> Result<(), String> {
    macos_terminal(host).map_err(|error| format!("Could not open Terminal. {error}"))
}

#[cfg(target_os = "macos")]
fn macos_terminal(host: &str) -> std::io::Result<()> {
    use std::{fs, io, io::Write, os::unix::fs::PermissionsExt};

    let mut script = tempfile::Builder::new()
        .prefix("veryssh-")
        .suffix(".command")
        .tempfile()?;
    script.write_all(terminal_script(host)?.as_bytes())?;
    script
        .as_file()
        .set_permissions(fs::Permissions::from_mode(0o700))?;
    let path = script
        .into_temp_path()
        .keep()
        .map_err(|error| error.error)?;

    // Terminal runs .command files directly, without requesting Apple Events access.
    let result = Command::new("/usr/bin/open")
        .args(["-b", "com.apple.Terminal"])
        .arg(&path)
        .output()
        .and_then(|output| {
            if output.status.success() {
                Ok(())
            } else {
                Err(io::Error::other(
                    String::from_utf8_lossy(&output.stderr).trim(),
                ))
            }
        });

    if result.is_err() {
        let _ = fs::remove_file(path);
    }
    result
}

#[cfg(any(target_os = "macos", all(test, target_os = "linux")))]
fn terminal_script(host: &str) -> std::io::Result<String> {
    let host = shlex::try_quote(host).map_err(std::io::Error::other)?;
    Ok(format!(
        "#!/bin/sh\n/bin/rm -f -- \"$0\"\nexec /usr/bin/ssh -- {host}\n"
    ))
}

#[cfg(target_os = "linux")]
pub fn connect(host: &str) -> Result<(), String> {
    use std::io::ErrorKind;

    // xdg-terminal-exec can be installed before a default terminal is configured.
    let preferred = Command::new("xdg-terminal-exec")
        .arg("--print-id")
        .output()
        .is_ok_and(|output| output.status.success());
    let terminals = [
        ("xdg-terminal-exec", "--"),
        ("ptyxis", "--"),
        ("gnome-terminal", "--"),
        ("kgx", "--"),
        ("konsole", "-e"),
        ("xfce4-terminal", "-x"),
        ("foot", "--"),
        ("alacritty", "-e"),
        ("kitty", "--"),
        ("xterm", "-e"),
        ("x-terminal-emulator", "-e"),
    ];

    for (terminal, flag) in terminals {
        if terminal == "xdg-terminal-exec" && !preferred {
            continue;
        }
        match Command::new(terminal)
            .args([flag, "ssh", "--", host])
            .spawn()
        {
            Ok(mut child) => {
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
                return Ok(());
            }
            Err(error) if error.kind() == ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("Could not open {terminal}. {error}")),
        }
    }
    Err("No supported terminal found. Select a default with xdg-terminal-exec or install a terminal such as GNOME Terminal, Konsole, or xterm.".into())
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[test]
    fn macos_script_passes_the_alias_as_one_argument() {
        let host = "office's lab";
        let script = terminal_script(host).unwrap();
        assert_eq!(
            shlex::split(script.lines().last().unwrap()).unwrap(),
            ["exec", "/usr/bin/ssh", "--", host]
        );
    }
}
