//! Graphics presets for Minecraft: Java Edition instances: the `options.txt` values and the heap
//! that suit slower computers. The game reads `options.txt` when it starts, so a preset takes
//! effect on the next launch; the first application keeps the player's own file beside it.

use std::fs;
use std::path::Path;

/// The settings file in an instance's game folder.
pub const OPTIONS: &str = "options.txt";
/// Where the file as it was before the first preset is kept.
pub const BACKUP: &str = "options.txt.kretos-backup";

/// How much a preset lowers the game's settings, from a computer that barely runs it to one that
/// has room to spare.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Potato,
    Low,
    Balanced,
    High,
}

impl Preset {
    pub const ALL: [Preset; 4] = [Self::Potato, Self::Low, Self::Balanced, Self::High];

    /// Its name in the settings file: one preset per name.
    pub fn id(self) -> &'static str {
        match self {
            Self::Potato => "potato",
            Self::Low => "low",
            Self::Balanced => "balanced",
            Self::High => "high",
        }
    }

    /// What the button says; the UI translates it.
    pub fn label(self) -> &'static str {
        match self {
            Self::Potato => "Potato",
            Self::Low => "Low",
            Self::Balanced => "Balanced",
            Self::High => "High",
        }
    }

    /// How far the game draws, in chunks.
    pub fn render_distance(self) -> u32 {
        match self {
            Self::Potato => 3,
            Self::Low => 5,
            Self::Balanced => 8,
            Self::High => 12,
        }
    }

    /// The heap it asks for before the computer's memory is taken into account, in MiB.
    fn wanted_memory_mb(self) -> u32 {
        match self {
            Self::Potato => 2048,
            Self::Low => 3072,
            Self::Balanced => 4096,
            Self::High => 6144,
        }
    }

    /// What it writes to `options.txt`, as the game names it. Values with a choice of names
    /// (`graphicsPreset`, `renderClouds`) are quoted, as the game writes them.
    pub fn settings(self) -> &'static [(&'static str, &'static str)] {
        match self {
            Self::Potato => &[
                ("renderDistance", "3"),
                ("simulationDistance", "5"),
                ("graphicsPreset", "\"fast\""),
                ("particles", "2"),
                ("maxFps", "60"),
                ("enableVsync", "false"),
                ("ao", "false"),
                ("renderClouds", "\"false\""),
                ("cloudRange", "16"),
                ("entityShadows", "false"),
                ("mipmapLevels", "0"),
                ("entityDistanceScaling", "0.5"),
                ("biomeBlendRadius", "0"),
                ("cutoutLeaves", "false"),
                ("prioritizeChunkUpdates", "0"),
            ],
            Self::Low => &[
                ("renderDistance", "5"),
                ("simulationDistance", "5"),
                ("graphicsPreset", "\"fast\""),
                ("particles", "1"),
                ("maxFps", "90"),
                ("enableVsync", "false"),
                ("ao", "false"),
                ("renderClouds", "\"fast\""),
                ("cloudRange", "24"),
                ("entityShadows", "false"),
                ("mipmapLevels", "2"),
                ("entityDistanceScaling", "0.75"),
                ("biomeBlendRadius", "1"),
                ("cutoutLeaves", "false"),
                ("prioritizeChunkUpdates", "0"),
            ],
            Self::Balanced => &[
                ("renderDistance", "8"),
                ("simulationDistance", "6"),
                ("graphicsPreset", "\"fancy\""),
                ("particles", "0"),
                ("maxFps", "120"),
                ("enableVsync", "false"),
                ("ao", "true"),
                ("renderClouds", "\"true\""),
                ("cloudRange", "48"),
                ("entityShadows", "true"),
                ("mipmapLevels", "4"),
                ("entityDistanceScaling", "1.0"),
                ("biomeBlendRadius", "2"),
                ("cutoutLeaves", "true"),
                ("prioritizeChunkUpdates", "0"),
            ],
            Self::High => &[
                ("renderDistance", "12"),
                ("simulationDistance", "8"),
                ("graphicsPreset", "\"fancy\""),
                ("particles", "0"),
                ("maxFps", "260"),
                ("enableVsync", "false"),
                ("ao", "true"),
                ("renderClouds", "\"true\""),
                ("cloudRange", "64"),
                ("entityShadows", "true"),
                ("mipmapLevels", "4"),
                ("entityDistanceScaling", "1.0"),
                ("biomeBlendRadius", "2"),
                ("cutoutLeaves", "true"),
                ("prioritizeChunkUpdates", "1"),
            ],
        }
    }
}

/// The heap a preset gets on a computer with `total_mb`: never more than half of it, as the game
/// and the system share the machine. An unknown total (zero) keeps the preset's own value; a known
/// one is rounded down to the memory slider's 64 MB steps.
pub fn heap_for(preset: Preset, total_mb: u32) -> u32 {
    let cap = if total_mb == 0 {
        u32::MAX
    } else {
        ((total_mb / 2) / 64 * 64).max(1024)
    };
    preset.wanted_memory_mb().min(cap)
}

/// What [`apply`] changed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Applied {
    pub preset: Preset,
    pub memory_mb: u32,
    /// Whether the player's file before the preset is kept beside it ([`BACKUP`]).
    pub backup: bool,
}

/// Writes `preset` into `home`'s `options.txt` and returns the heap to give the instance. Every
/// line the preset does not name stays as it was. The first call keeps a copy of the file,
/// which later calls leave alone, so the player's original settings can always be restored.
pub fn apply(home: &Path, preset: Preset, total_mb: u32) -> Result<Applied, String> {
    let path = home.join(OPTIONS);
    let original = match fs::read_to_string(&path) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{}: {e}", path.display())),
    };
    let mut backup = false;
    if let Some(text) = &original {
        let copy = home.join(BACKUP);
        if !copy.exists() {
            fs::write(&copy, text).map_err(|e| format!("{}: {e}", copy.display()))?;
        }
        backup = true;
    }
    let text = rewrite(original.as_deref().unwrap_or_default(), preset.settings());
    write_options(&path, &text)?;
    Ok(Applied {
        preset,
        memory_mb: heap_for(preset, total_mb),
        backup,
    })
}

/// `text` with each of `settings` set once, in place of the first line that named it. A duplicate
/// key is dropped: the preset's value must be the one the game reads.
fn rewrite(text: &str, settings: &[(&str, &str)]) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut written = vec![false; settings.len()];
    for line in text.lines() {
        let key = line.split_once(':').map(|(key, _)| key);
        match key.and_then(|key| settings.iter().position(|(name, _)| *name == key)) {
            Some(at) if !written[at] => {
                out.push(format!("{}:{}", settings[at].0, settings[at].1));
                written[at] = true;
            }
            Some(_) => {}
            None => out.push(line.to_string()),
        }
    }
    for (at, (key, value)) in settings.iter().enumerate() {
        if !written[at] {
            out.push(format!("{key}:{value}"));
        }
    }
    let mut out = out.join("\n");
    out.push('\n');
    out
}

/// Writes beside the file and renames over it, so a crash mid-write leaves the old settings.
fn write_options(path: &Path, text: &str) -> Result<(), String> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let part = path.with_extension("txt.kretos-part");
    fs::write(&part, text).map_err(|e| format!("{}: {e}", part.display()))?;
    if let Err(e) = fs::rename(&part, path) {
        let _ = fs::remove_file(&part);
        return Err(format!("{}: {e}", path.display()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn scratch(name: &str) -> PathBuf {
        let root = std::env::temp_dir().join(format!(
            "horizon-launcher-performance-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        root
    }

    #[test]
    fn a_preset_changes_only_the_lines_it_names() {
        let home = scratch("lines");
        fs::write(
            home.join(OPTIONS),
            "fov:90\nrenderDistance:16\nkey_key.jump:space\nguiScale:2\nrenderDistance:24\n",
        )
        .unwrap();

        apply(&home, Preset::Low, 16 * 1024).unwrap();

        let text = fs::read_to_string(home.join(OPTIONS)).unwrap();
        assert!(
            text.contains("fov:90\n"),
            "the player's field of view stays"
        );
        assert!(text.contains("key_key.jump:space\n"), "key binds stay");
        assert!(text.contains("guiScale:2\n"), "the UI scale stays");
        assert_eq!(
            text.matches("renderDistance:").count(),
            1,
            "the preset replaces the key and drops the duplicate: {text}"
        );
        assert!(text.contains("renderDistance:5\n"));
        assert!(text.contains("simulationDistance:5\n"));
        assert!(text.contains("maxFps:90\n"));
        assert!(text.contains("graphicsPreset:\"fast\"\n"));
        assert!(text.contains("renderClouds:\"fast\"\n"));
    }

    #[test]
    fn the_first_application_keeps_the_players_original_settings() {
        let home = scratch("backup");
        let original = "fov:70\nrenderDistance:16\n";
        fs::write(home.join(OPTIONS), original).unwrap();

        let first = apply(&home, Preset::Potato, 8192).unwrap();
        assert!(first.backup);
        assert_eq!(fs::read_to_string(home.join(BACKUP)).unwrap(), original);

        let second = apply(&home, Preset::High, 8192).unwrap();
        assert!(second.backup);
        assert_eq!(
            fs::read_to_string(home.join(BACKUP)).unwrap(),
            original,
            "a later preset does not replace the original copy"
        );
    }

    #[test]
    fn a_first_preset_creates_the_file_with_every_key() {
        let home = scratch("fresh");

        let applied = apply(&home, Preset::Balanced, 16 * 1024).unwrap();

        assert!(!applied.backup, "there was no file to copy");
        let text = fs::read_to_string(home.join(OPTIONS)).unwrap();
        for (key, value) in Preset::Balanced.settings() {
            assert!(
                text.contains(&format!("{key}:{value}\n")),
                "{key} is missing"
            );
        }
        assert!(applied.memory_mb <= 16 * 1024 / 2);
    }

    #[test]
    fn a_heap_never_takes_more_than_half_the_computer() {
        assert_eq!(heap_for(Preset::High, 32 * 1024), 6144);
        assert_eq!(heap_for(Preset::High, 8192), 4096);
        assert_eq!(heap_for(Preset::Balanced, 16 * 1024), 4096);
        assert_eq!(heap_for(Preset::Low, 8192), 3072);
        // A small machine gets half its memory, and a preset that asks for less keeps its value.
        assert_eq!(heap_for(Preset::High, 2048), 1024);
        assert_eq!(heap_for(Preset::Potato, 32 * 1024), 2048);
        // An unknown total does not cut the preset down to nothing.
        assert_eq!(heap_for(Preset::High, 0), 6144);
        // A reserve held by the firmware still leaves the slider's 64 MB steps.
        assert_eq!(heap_for(Preset::Balanced, 8071), 4032);
    }

    /// The game refuses a value outside its range and keeps the old one, so a preset with a typo
    /// would silently do nothing.
    #[test]
    fn every_preset_stays_inside_the_games_ranges() {
        fn setting(preset: Preset, key: &str) -> &'static str {
            preset
                .settings()
                .iter()
                .find_map(|(name, value)| (*name == key).then_some(*value))
                .unwrap_or_else(|| panic!("{} has no {key}", preset.id()))
        }
        fn number(preset: Preset, key: &str) -> i32 {
            setting(preset, key)
                .parse()
                .unwrap_or_else(|_| panic!("{} {key} is not a number", preset.id()))
        }
        for preset in Preset::ALL {
            assert!(
                (2..=128).contains(&number(preset, "renderDistance")),
                "{} render distance",
                preset.id()
            );
            assert!(
                (5..=32).contains(&number(preset, "simulationDistance")),
                "{} simulation distance",
                preset.id()
            );
            assert!(
                (2..=128).contains(&number(preset, "cloudRange")),
                "{} cloud range",
                preset.id()
            );
            let fps = number(preset, "maxFps");
            assert!(
                (10..=260).contains(&fps) && fps % 10 == 0,
                "{} frame limit",
                preset.id()
            );
            assert!((0..=2).contains(&number(preset, "particles")));
            assert!((0..=4).contains(&number(preset, "mipmapLevels")));
            assert!((0..=7).contains(&number(preset, "biomeBlendRadius")));
            assert!(
                ["\"fast\"", "\"fancy\"", "\"fabulous\"", "\"custom\""]
                    .contains(&setting(preset, "graphicsPreset")),
                "{} graphics preset",
                preset.id()
            );
            assert!(
                ["\"false\"", "\"fast\"", "\"true\""].contains(&setting(preset, "renderClouds")),
                "{} clouds",
                preset.id()
            );
        }
    }
}
