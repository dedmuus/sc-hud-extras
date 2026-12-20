//! Finds the telemetry passphrase the game saved in its player profile
//! (`<install>\<channel>\USER\Client\<n>\Profiles\default\attributes.xml`, row
//! `GameTelemetryPassphrase`).
//!
//! Adapted from StarDeck, `crates/sc-streamdeck/src/game_install.rs`
//! (https://github.com/cig-oss/sc-stardeck-plugin), Copyright Cloud Imperium Games, under the
//! Star Citizen Developer Terms and Licence (`crates/LICENSE-CIG`).
//! Changes: trimmed to the lookup this overlay uses, merged the game process check from
//! StarDeck's `game_process.rs`, and rewrote the tests for this crate.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};
use sc_telemetry_client::Passphrase;
use sysinfo::{ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};

/// Where the launcher installs each channel by default. Used when the game isn't running.
pub const DEFAULT_ROOTS: &[&str] = &[
    r"C:\Program Files\Roberts Space Industries\StarCitizen\LIVE",
    r"C:\Program Files\Roberts Space Industries\StarCitizen\PTU",
    r"C:\Program Files\Roberts Space Industries\StarCitizen\EPTU",
];

const GAME_EXES: &[&str] = &["StarCitizen.exe", "StarCitizenDev.exe"];
const PASSPHRASE_ATTRIBUTE: &str = "GameTelemetryPassphrase";

/// A passphrase found in a profile. `Debug` never shows the passphrase.
#[derive(Debug, Clone)]
pub struct Found {
    pub passphrase: Passphrase,
    /// The channel folder name, for example `LIVE`.
    pub channel: String,
}

/// Why no passphrase was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Miss {
    /// No running game and no default install folder.
    NoGame,
    /// The install has no profile file yet.
    NoProfile,
    /// The profile has no passphrase row (Game Telemetry may be off).
    NoPassphrase,
    /// The saved passphrase isn't valid.
    Invalid,
}

impl Miss {
    /// A short sentence for the settings window.
    #[must_use]
    pub fn describe(self) -> &'static str {
        match self {
            Self::NoGame => "Star Citizen install not found.",
            Self::NoProfile => "No game profile found yet. Start the game once.",
            Self::NoPassphrase => {
                "No passphrase in the game profile. Turn on Game Telemetry in the game options."
            }
            Self::Invalid => "The passphrase saved in the game profile isn't valid.",
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Lookup {
    Found(Passphrase),
    Missing,
    Invalid,
}

/// Looks for the passphrase: in the running game's install first, else the folder set in
/// settings (`game_folder`), else the default installs. Only reads files.
/// Reads them each time, so a changed passphrase is picked up on the next connect.
pub fn lookup(game_folder: Option<&Path>) -> Result<Found, Miss> {
    let roots = roots(game_folder);
    if roots.is_empty() {
        return Err(Miss::NoGame);
    }
    lookup_in(&roots)
}

/// The channel folders to look in (for example `...\StarCitizen\LIVE`): the running game's
/// first, else the folder from settings, else the default installs.
#[must_use]
pub fn channel_roots(game_folder: Option<&Path>) -> Vec<PathBuf> {
    roots(game_folder)
}

fn roots(game_folder: Option<&Path>) -> Vec<PathBuf> {
    if let Some(root) = running_exe().as_deref().and_then(channel_root) {
        return vec![root];
    }
    if let Some(folder) = game_folder.filter(|f| f.is_dir()) {
        let roots = folder_roots(folder);
        if !roots.is_empty() {
            return roots;
        }
    }
    DEFAULT_ROOTS
        .iter()
        .map(PathBuf::from)
        .filter(|root| root.is_dir())
        .collect()
}

/// A folder the player picked: a channel folder (it has `USER`), or the `StarCitizen` folder
/// above the channels.
fn folder_roots(folder: &Path) -> Vec<PathBuf> {
    if child(folder, "USER").is_some() {
        return vec![folder.to_path_buf()];
    }
    ["LIVE", "PTU", "EPTU", "TECH-PREVIEW"]
        .iter()
        .filter_map(|name| child(folder, name))
        .filter(|root| root.is_dir())
        .collect()
}

/// The channel folder is two levels above `Bin64\StarCitizen.exe`.
fn channel_root(exe: &Path) -> Option<PathBuf> {
    exe.parent()?.parent().map(Path::to_path_buf)
}

fn running_exe() -> Option<PathBuf> {
    let mut system = System::new().ok()?;
    system.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_exe(UpdateKind::OnlyIfNotSet),
    );
    system
        .processes()
        .values()
        .filter(|process| {
            let name = process.name().to_string_lossy();
            GAME_EXES.iter().any(|exe| exe.eq_ignore_ascii_case(&name))
        })
        .max_by_key(|process| process.start_time())
        .and_then(|process| process.exe())
        .map(Path::to_path_buf)
}

fn lookup_in(roots: &[PathBuf]) -> Result<Found, Miss> {
    let mut saw_profile = false;
    let mut saw_invalid = false;
    for root in roots {
        for file in profile_files(root) {
            let Ok(xml) = fs::read_to_string(&file) else {
                continue;
            };
            saw_profile = true;
            match passphrase_in(&xml) {
                Lookup::Found(passphrase) => {
                    return Ok(Found {
                        passphrase,
                        channel: root
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_default(),
                    });
                }
                Lookup::Invalid => saw_invalid = true,
                Lookup::Missing => {}
            }
        }
    }
    Err(match (saw_profile, saw_invalid) {
        (false, _) => Miss::NoProfile,
        (true, true) => Miss::Invalid,
        (true, false) => Miss::NoPassphrase,
    })
}

/// Every `attributes.xml` under `USER\Client\*\Profiles\default`, newest first.
fn profile_files(root: &Path) -> Vec<PathBuf> {
    let Some(clients) = child(root, "USER").and_then(|user| child(&user, "Client")) else {
        return Vec::new();
    };
    let Ok(entries) = fs::read_dir(clients) else {
        return Vec::new();
    };
    let mut files: Vec<(Option<SystemTime>, PathBuf)> = entries
        .flatten()
        .filter_map(|client| {
            let profile = child(&client.path(), "Profiles")?;
            let file = child(&child(&profile, "default")?, "attributes.xml")?;
            file.is_file().then(|| (modified(&file), file))
        })
        .collect();
    files.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    files.into_iter().map(|(_, file)| file).collect()
}

fn modified(file: &Path) -> Option<SystemTime> {
    fs::metadata(file).and_then(|meta| meta.modified()).ok()
}

/// Finds a child by name, ignoring case.
fn child(dir: &Path, name: &str) -> Option<PathBuf> {
    fs::read_dir(dir)
        .ok()?
        .flatten()
        .find(|entry| entry.file_name().to_string_lossy().eq_ignore_ascii_case(name))
        .map(|entry| entry.path())
}

fn passphrase_in(xml: &str) -> Lookup {
    let mut reader = Reader::from_str(xml);
    loop {
        match reader.read_event() {
            Ok(Event::Start(tag) | Event::Empty(tag)) if tag.name().as_ref() == "Attr" => {
                if let Some(lookup) = passphrase_row(&tag) {
                    return lookup;
                }
            }
            Ok(Event::Eof) | Err(_) => return Lookup::Missing,
            Ok(_) => {}
        }
    }
}

fn passphrase_row(tag: &BytesStart<'_>) -> Option<Lookup> {
    let name = tag.try_get_attribute("name").ok()??;
    if name.value.as_ref() != PASSPHRASE_ATTRIBUTE {
        return None;
    }
    let Ok(Some(value)) = tag.try_get_attribute("value") else {
        return Some(Lookup::Missing);
    };
    let Ok(value) = value.normalized_value(XmlVersion::Implicit1_0) else {
        return Some(Lookup::Invalid);
    };
    Some(match Passphrase::parse(&value) {
        Ok(Some(passphrase)) => Lookup::Found(passphrase),
        Ok(None) => Lookup::Missing,
        Err(_) => Lookup::Invalid,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FAKE: &str = "pilot-vanguard-missile";

    struct Scratch(PathBuf);

    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "hud-core-passphrase-{name}-{}",
                std::process::id()
            ));
            let _ = fs::remove_dir_all(&dir);
            fs::create_dir_all(&dir).expect("temp dir is writable");
            Self(dir)
        }

        fn profile(&self, parts: &[&str], xml: &str) {
            let dir = parts.iter().fold(self.0.clone(), |dir, part| dir.join(part));
            fs::create_dir_all(&dir).expect("writable");
            fs::write(dir.join("attributes.xml"), xml).expect("writable");
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    fn attributes(rows: &str) -> String {
        format!("<Attributes Version=\"35\">\n {rows}\n</Attributes>\n")
    }

    #[test]
    fn the_attribute_is_read_and_unescaped() {
        let xml = attributes(
            "<Attr name=\"Other\" value=\"x\"/>\n <Attr name=\"GameTelemetryPassphrase\" value=\"pilot&amp;vanguard\"/>",
        );
        let want = Passphrase::parse("pilot&vanguard").unwrap().unwrap();
        assert_eq!(passphrase_in(&xml), Lookup::Found(want));
    }

    #[test]
    fn missing_empty_invalid_and_malformed() {
        assert_eq!(
            passphrase_in(&attributes("<Attr name=\"Other\" value=\"x\"/>")),
            Lookup::Missing
        );
        assert_eq!(
            passphrase_in(&attributes(
                "<Attr name=\"GameTelemetryPassphrase\" value=\"  \"/>"
            )),
            Lookup::Missing
        );
        assert_eq!(
            passphrase_in(&attributes(
                "<Attr name=\"GameTelemetryPassphrase\" value=\"pilot-é\"/>"
            )),
            Lookup::Invalid
        );
        assert_eq!(passphrase_in("<Attributes><Attr name=\"Game"), Lookup::Missing);
    }

    #[test]
    fn a_profile_is_found_under_any_case() {
        let scratch = Scratch::new("found");
        let root = scratch.0.join("LIVE");
        scratch.profile(
            &["LIVE", "user", "Client", "0", "profiles", "Default"],
            &attributes(&format!(
                "<Attr name=\"GameTelemetryPassphrase\" value=\"{FAKE}\"/>"
            )),
        );
        let found = lookup_in(&[root]).expect("found");
        assert_eq!(found.channel, "LIVE");
        assert!(found.passphrase == Passphrase::parse(FAKE).unwrap().unwrap());
        assert!(!format!("{found:?}").contains(FAKE), "Debug leaks it");
    }

    #[test]
    fn no_profile_and_no_passphrase_are_told_apart() {
        let scratch = Scratch::new("miss");
        assert_eq!(
            lookup_in(std::slice::from_ref(&scratch.0)).map(|f| f.channel),
            Err(Miss::NoProfile)
        );
        scratch.profile(
            &["USER", "Client", "0", "Profiles", "default"],
            &attributes("<Attr name=\"Other\" value=\"x\"/>"),
        );
        assert_eq!(
            lookup_in(std::slice::from_ref(&scratch.0)).map(|f| f.channel),
            Err(Miss::NoPassphrase)
        );
    }

    #[test]
    fn a_picked_folder_may_be_the_install_or_a_channel() {
        let scratch = Scratch::new("folder");
        let row = attributes("<Attr name=\"Other\" value=\"x\"/>");
        scratch.profile(&["LIVE", "USER", "Client", "0", "Profiles", "default"], &row);
        scratch.profile(&["PTU", "USER", "Client", "0", "Profiles", "default"], &row);
        let mut roots = folder_roots(&scratch.0);
        roots.sort();
        assert_eq!(roots, vec![scratch.0.join("LIVE"), scratch.0.join("PTU")]);
        assert_eq!(folder_roots(&scratch.0.join("LIVE")), vec![scratch.0.join("LIVE")]);
    }

    #[test]
    fn the_root_is_two_levels_above_the_exe() {
        let exe = Path::new("SC").join("LIVE").join("Bin64").join("StarCitizen.exe");
        assert_eq!(channel_root(&exe), Some(Path::new("SC").join("LIVE")));
    }
}
