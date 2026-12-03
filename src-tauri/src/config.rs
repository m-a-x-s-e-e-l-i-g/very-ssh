use std::{collections::HashSet, env, fs, io};

pub fn load_hosts() -> Result<Vec<String>, String> {
    let path = env::home_dir()
        .ok_or("Could not locate your home folder.")?
        .join(".ssh")
        .join("config");

    match fs::read(path) {
        Ok(config) => Ok(parse_hosts(&String::from_utf8_lossy(&config))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(error) => Err(format!("Could not read ~/.ssh/config. {error}")),
    }
}

fn parse_hosts(config: &str) -> Vec<String> {
    let mut hosts = Vec::new();
    let mut seen = HashSet::new();

    // shortcut: list aliases from the main file, add Include discovery if requested.
    for line in config.trim_start_matches('\u{feff}').lines() {
        let line = line.trim_start();
        let Some(separator) = line.find(|c: char| c.is_ascii_whitespace() || c == '=') else {
            continue;
        };
        let (keyword, patterns) = line.split_at(separator);
        if !keyword.eq_ignore_ascii_case("host") {
            continue;
        }

        let patterns = patterns.trim_start();
        let patterns = patterns.strip_prefix('=').unwrap_or(patterns);
        for alias in shlex::split(patterns).unwrap_or_default() {
            // Windows Terminal treats semicolons as command separators.
            if !alias.is_empty()
                && !alias.starts_with('-')
                && alias
                    .chars()
                    .all(|c| c.is_alphanumeric() || matches!(c, '.' | '_' | '-' | ':' | '+'))
                && seen.insert(alias.to_lowercase())
            {
                hosts.push(alias);
            }
        }
    }
    hosts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_literal_aliases_in_config_order() {
        let config = "\u{feff}# SSH aliases\n\
            Host build build-backup * !excluded web-?\n\
            HostName ignored\n\
            hOsT = \"QA.node\" BUILD office_2 # comment words\n\
            Host=192.0.2.1 fd00::1 app+qa\n\
            Host==ignored\n\
            Host -oProxyCommand x;new-tab user@host \"two words\"\n\
            Include conf.d/*.conf\n";

        assert_eq!(
            parse_hosts(config),
            [
                "build",
                "build-backup",
                "QA.node",
                "office_2",
                "192.0.2.1",
                "fd00::1",
                "app+qa"
            ]
        );
        assert!(parse_hosts("# No aliases\nHost *").is_empty());
    }
}
