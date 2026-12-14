//! The one-click performance set for Minecraft: Java Edition: the mods that give the most FPS
//! on Fabric and Quilt, resolved for the instance's own Minecraft version and loader, downloaded
//! from Modrinth with every file's checksum checked, and listed in the instance's
//! `mod-browser.json` like any other install. A mod that has no release for the instance, or one
//! that is already there, does not stop the others.

use crate::browser::installed::{Entry, Installed};
use crate::browser::java_instance::{self, Target};
use crate::browser::{self, Source, SourceId};
use sha2::Digest;
use std::fs;
use std::path::Path;

/// One mod of the set: its Modrinth slug and the name players know it by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Mod {
    pub slug: &'static str,
    pub title: &'static str,
    /// The start of its jar's file name, for finding one put in `mods/` by another launcher.
    pub file_prefix: &'static str,
}

/// The set, client-side rendering and general performance first, then memory and load time.
pub const MODS: [Mod; 8] = [
    Mod {
        slug: "sodium",
        title: "Sodium",
        file_prefix: "sodium-fabric-",
    },
    Mod {
        slug: "lithium",
        title: "Lithium",
        file_prefix: "lithium-fabric-",
    },
    Mod {
        slug: "ferrite-core",
        title: "FerriteCore",
        file_prefix: "ferritecore-",
    },
    Mod {
        slug: "krypton",
        title: "Krypton",
        file_prefix: "krypton-",
    },
    Mod {
        slug: "immediatelyfast",
        title: "ImmediatelyFast",
        file_prefix: "immediatelyfast-fabric-",
    },
    Mod {
        slug: "entityculling",
        title: "EntityCulling",
        file_prefix: "entityculling-fabric-",
    },
    Mod {
        slug: "moreculling",
        title: "MoreCulling",
        file_prefix: "moreculling-fabric-",
    },
    Mod {
        slug: "modernfix",
        title: "ModernFix",
        file_prefix: "modernfix-",
    },
];

/// What one mod of the set came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Installed {
        title: String,
        version: String,
    },
    Updated {
        title: String,
        version: String,
    },
    Already {
        title: String,
        version: String,
    },
    /// The source has no release for this instance's Minecraft version and loader.
    NoVersion {
        title: String,
        minecraft: String,
    },
    /// OptiFine is in `mods/`: it and Sodium crash when loaded together.
    Optifine {
        title: String,
        files: String,
    },
    /// The player put this mod in `mods/` themselves: the launcher does not overwrite it.
    Existing {
        title: String,
        file: String,
    },
    Failed {
        title: String,
        error: String,
    },
}

impl Outcome {
    pub fn title(&self) -> &str {
        match self {
            Self::Installed { title, .. }
            | Self::Updated { title, .. }
            | Self::Already { title, .. }
            | Self::NoVersion { title, .. }
            | Self::Optifine { title, .. }
            | Self::Existing { title, .. }
            | Self::Failed { title, .. } => title,
        }
    }

    /// Whether the mod is in `mods/` after the run (new, updated or already there).
    pub fn ready(&self) -> bool {
        matches!(
            self,
            Self::Installed { .. } | Self::Updated { .. } | Self::Already { .. }
        )
    }
}

/// What the run did, one line per mod of [`MODS`], in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Summary {
    pub outcomes: Vec<Outcome>,
}

impl Summary {
    pub fn total(&self) -> usize {
        self.outcomes.len()
    }

    pub fn ready(&self) -> usize {
        self.outcomes.iter().filter(|o| o.ready()).count()
    }
}

/// What [`check`] found for one mod of the set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CheckOutcome {
    /// The release for this instance is in `mods/`, and its checksum matches.
    Current {
        title: String,
        version: String,
    },
    /// A newer release is out.
    Update {
        title: String,
        from: String,
        to: String,
    },
    /// The set was never installed here.
    Missing {
        title: String,
        version: String,
    },
    /// The manifest lists it, but its file is gone or its checksum doesn't match.
    Repair {
        title: String,
        version: String,
    },
    NoVersion {
        title: String,
        minecraft: String,
    },
    Optifine {
        title: String,
        files: String,
    },
    Existing {
        title: String,
        file: String,
    },
    Failed {
        title: String,
        error: String,
    },
}

impl CheckOutcome {
    pub fn title(&self) -> &str {
        match self {
            Self::Current { title, .. }
            | Self::Update { title, .. }
            | Self::Missing { title, .. }
            | Self::Repair { title, .. }
            | Self::NoVersion { title, .. }
            | Self::Optifine { title, .. }
            | Self::Existing { title, .. }
            | Self::Failed { title, .. } => title,
        }
    }

    /// Whether the mod is installed at the release for this instance.
    pub fn ready(&self) -> bool {
        matches!(self, Self::Current { .. })
    }

    /// Whether installing the set would change this mod's files.
    pub fn needs_work(&self) -> bool {
        matches!(
            self,
            Self::Update { .. } | Self::Missing { .. } | Self::Repair { .. }
        )
    }
}

/// What a check of the set came to: one outcome per mod of [`MODS`], in its order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Check {
    pub outcomes: Vec<CheckOutcome>,
}

impl Check {
    pub fn total(&self) -> usize {
        self.outcomes.len()
    }

    pub fn ready(&self) -> usize {
        self.outcomes.iter().filter(|o| o.ready()).count()
    }

    /// How many mods an install would update, add or repair.
    pub fn changes(&self) -> usize {
        self.outcomes.iter().filter(|o| o.needs_work()).count()
    }

    pub fn missing(&self) -> usize {
        self.outcomes
            .iter()
            .filter(|o| matches!(o, CheckOutcome::Missing { .. }))
            .count()
    }
}

/// What the background sends while the set downloads.
#[derive(Clone, Debug, PartialEq)]
pub struct Progress {
    /// The mod being worked on.
    pub title: String,
    /// Its place in the set, 1-based.
    pub index: usize,
    pub total: usize,
    /// How much of the whole set is done, from 0 to 1.
    pub fraction: f32,
}

/// Whether this instance can take the set: the mods are made for Fabric, and Quilt loads them.
pub fn supports(target: &Target) -> bool {
    matches!(target.loader.as_deref(), Some("fabric" | "quilt"))
}

/// The OptiFine jars in the instance's `mods/`, if any. A disabled one is not loaded, so the name
/// must end in `.jar`.
pub fn optifine(home: &Path) -> Vec<String> {
    let mut found: Vec<String> = fs::read_dir(home.join("mods"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().is_file())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|name| {
            let lower = name.to_ascii_lowercase();
            lower.ends_with(".jar") && lower.contains("optifine")
        })
        .collect();
    found.sort();
    found
}

/// Installs the set into `home`, an instance playing `target`. `progress` gets the mod being
/// worked on and how much of the set is done.
pub fn install(
    target: &Target,
    home: &Path,
    progress: &dyn Fn(Progress),
) -> Result<Summary, String> {
    let source = browser::source(SourceId::Modrinth)
        .ok_or_else(|| "Modrinth isn't set up in this launcher.".to_string())?;
    Ok(install_with(&*source, target, home, progress))
}

/// [`install`] against a source given rather than looked up, for tests without the network.
pub(crate) fn install_with(
    source: &dyn Source,
    target: &Target,
    home: &Path,
    progress: &dyn Fn(Progress),
) -> Summary {
    let optifine = optifine(home);
    let installed = Installed::load(home);
    let total = MODS.len();
    let mut outcomes = Vec::with_capacity(total);
    for (i, m) in MODS.iter().enumerate() {
        let report = |f: f32| {
            progress(Progress {
                title: m.title.to_string(),
                index: i + 1,
                total,
                fraction: (i as f32 + f.clamp(0., 1.)) / total as f32,
            })
        };
        report(0.);
        outcomes.push(one(source, target, home, &installed, m, &optifine, &report));
        report(1.);
    }
    Summary { outcomes }
}

/// Looks for updates, missing files and damaged files in `home`, without downloading anything.
pub fn check(target: &Target, home: &Path) -> Result<Check, String> {
    let source = browser::source(SourceId::Modrinth)
        .ok_or_else(|| "Modrinth isn't set up in this launcher.".to_string())?;
    Ok(check_with(&*source, target, home))
}

/// [`check`] against a source given rather than looked up, for tests without the network.
pub(crate) fn check_with(source: &dyn Source, target: &Target, home: &Path) -> Check {
    let optifine = optifine(home);
    let installed = Installed::load(home);
    Check {
        outcomes: MODS
            .iter()
            .map(|m| one_check(source, target, home, &installed, m, &optifine))
            .collect(),
    }
}

fn one_check(
    source: &dyn Source,
    target: &Target,
    home: &Path,
    installed: &Installed,
    m: &Mod,
    optifine: &[String],
) -> CheckOutcome {
    if m.slug == "sodium" && !optifine.is_empty() {
        return CheckOutcome::Optifine {
            title: m.title.into(),
            files: optifine.join(", "),
        };
    }
    if let Some(file) = manual(home, installed, m) {
        return CheckOutcome::Existing {
            title: m.title.into(),
            file,
        };
    }
    let project = match source.project(m.slug) {
        Ok(project) => project,
        Err(error) => return check_failed(m, error),
    };
    let versions = match source.versions(&project) {
        Ok(versions) => versions,
        Err(error) => return check_failed(m, error),
    };
    let Some(version) = target.pick_release(project.kind, &versions) else {
        return CheckOutcome::NoVersion {
            title: m.title.into(),
            minecraft: target.minecraft.clone(),
        };
    };
    match installed.find(project.source, &project.id) {
        None => CheckOutcome::Missing {
            title: m.title.into(),
            version: version.number.clone(),
        },
        Some(entry) if entry.version != version.id => CheckOutcome::Update {
            title: m.title.into(),
            from: entry.number.clone(),
            to: version.number.clone(),
        },
        Some(entry) if file_ok(home, entry) => CheckOutcome::Current {
            title: m.title.into(),
            version: entry.number.clone(),
        },
        Some(entry) => CheckOutcome::Repair {
            title: m.title.into(),
            version: entry.number.clone(),
        },
    }
}

fn check_failed(m: &Mod, error: String) -> CheckOutcome {
    CheckOutcome::Failed {
        title: m.title.into(),
        error,
    }
}

/// Whether the entry's file is there and hashes to the checksum the download was checked against.
fn file_ok(home: &Path, entry: &Entry) -> bool {
    let Some(want) = entry.checksum.strip_prefix("SHA-512:") else {
        return false;
    };
    let Ok(bytes) = fs::read(home.join(&entry.file)) else {
        return false;
    };
    let got: String = sha2::Sha512::digest(&bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect();
    got.eq_ignore_ascii_case(want)
}

fn one(
    source: &dyn Source,
    target: &Target,
    home: &Path,
    installed: &Installed,
    m: &Mod,
    optifine: &[String],
    progress: &dyn Fn(f32),
) -> Outcome {
    // Sodium and OptiFine both change rendering and crash when loaded together.
    if m.slug == "sodium" && !optifine.is_empty() {
        return Outcome::Optifine {
            title: m.title.into(),
            files: optifine.join(", "),
        };
    }
    if let Some(file) = manual(home, installed, m) {
        return Outcome::Existing {
            title: m.title.into(),
            file,
        };
    }
    let project = match source.project(m.slug) {
        Ok(project) => project,
        Err(error) => return failed(m, error),
    };
    let versions = match source.versions(&project) {
        Ok(versions) => versions,
        Err(error) => return failed(m, error),
    };
    // Asked before planning so a mod without a release for this instance is one line of the
    // report, not an error that hides the version that is missing.
    if target.pick_release(project.kind, &versions).is_none() {
        return Outcome::NoVersion {
            title: m.title.into(),
            minecraft: target.minecraft.clone(),
        };
    }
    let steps = match java_instance::plan_release(source, target, &project) {
        Ok(steps) => steps,
        Err(error) => return failed(m, error),
    };
    let version = steps
        .iter()
        .find(|s| s.project.id == project.id)
        .map(|s| s.version.number.clone())
        .unwrap_or_default();
    // Everything the install would put in is already at that version with an intact file,
    // dependencies included.
    let up_to_date = steps.iter().all(|s| {
        installed
            .find(s.project.source, &s.project.id)
            .is_some_and(|e| e.version == s.version.id && file_ok(home, e))
    });
    if up_to_date {
        return Outcome::Already {
            title: m.title.into(),
            version,
        };
    }
    // `put` keeps a manifest entry at the same version only while its file is there: drop a file
    // that is gone or damaged so the install writes it again.
    for s in &steps {
        if let Some(e) = installed.find(s.project.source, &s.project.id) {
            if e.version == s.version.id && !file_ok(home, e) {
                let _ = fs::remove_file(home.join(&e.file));
            }
        }
    }
    let had = installed.find(project.source, &project.id).is_some();
    match java_instance::install_steps(source, target, steps, home, &|_, f| progress(f)) {
        Ok(_) if had => Outcome::Updated {
            title: m.title.into(),
            version,
        },
        Ok(_) => Outcome::Installed {
            title: m.title.into(),
            version,
        },
        Err(error) => failed(m, error),
    }
}

fn failed(m: &Mod, error: String) -> Outcome {
    Outcome::Failed {
        title: m.title.into(),
        error,
    }
}

/// A jar of this mod put in `mods/` by another launcher: the browser never replaces what it did
/// not install, so the run names it instead of leaving two copies of the mod loaded.
fn manual(home: &Path, installed: &Installed, m: &Mod) -> Option<String> {
    let entries = fs::read_dir(home.join("mods")).ok()?;
    for entry in entries.flatten() {
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        let lower = name.to_ascii_lowercase();
        if !lower.ends_with(".jar") || !lower.starts_with(m.file_prefix) {
            continue;
        }
        let relative = format!("mods/{name}");
        if installed.entries.iter().any(|e| e.file == relative) {
            continue;
        }
        return Some(name);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browser::download;
    use crate::browser::{FileRef, Kind, Project, Query, Version};
    use sha2::Digest;
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A source in memory: projects by slug, their versions (newest first), and the bytes each
    /// URL serves. `fail` names projects whose lookup answers with an error.
    #[derive(Default)]
    struct Fake {
        projects: HashMap<String, Project>,
        versions: HashMap<String, Vec<Version>>,
        bytes: HashMap<String, Vec<u8>>,
        fetched: AtomicUsize,
    }

    impl Source for Fake {
        fn id(&self) -> SourceId {
            SourceId::Modrinth
        }
        fn search(&self, _: &Query) -> Result<Vec<Project>, String> {
            Ok(self.projects.values().cloned().collect())
        }
        fn project(&self, id: &str) -> Result<Project, String> {
            self.projects
                .get(id)
                .cloned()
                .ok_or_else(|| "not found".into())
        }
        fn versions(&self, p: &Project) -> Result<Vec<Version>, String> {
            Ok(self.versions.get(&p.id).cloned().unwrap_or_default())
        }
        fn fetch(
            &self,
            file: &FileRef,
            folder: &Path,
            progress: &dyn Fn(f32),
        ) -> Result<PathBuf, String> {
            self.fetched.fetch_add(1, Ordering::Relaxed);
            download::save(file, &self.bytes[&file.url][..], folder, progress)
        }
    }

    impl Fake {
        fn add(&mut self, slug: &str, number: &str, release: bool) {
            let project = self.projects.entry(slug.into()).or_insert_with(|| Project {
                source: SourceId::Modrinth,
                id: format!("{slug}-id"),
                slug: slug.into(),
                title: slug.into(),
                summary: String::new(),
                author: String::new(),
                downloads: 0,
                page: format!("https://modrinth.com/mod/{slug}"),
                icon: None,
                license: "MIT".into(),
                kind: Kind::Mod,
                game_versions: vec!["26.3".into()],
                loaders: vec!["fabric".into()],
            });
            let id = project.id.clone();
            let prefix = MODS
                .iter()
                .find(|m| m.slug == slug)
                .map_or(slug, |m| m.file_prefix);
            let name = format!("{prefix}{number}.jar");
            let url = format!("https://cdn.modrinth.com/data/{id}/{number}/{name}");
            let body = format!("{slug} {number}").into_bytes();
            let file = FileRef {
                url: url.clone(),
                name,
                size: body.len() as u64,
                sha512: Some(
                    sha2::Sha512::digest(&body)
                        .iter()
                        .map(|b| format!("{b:02x}"))
                        .collect(),
                ),
                sha256: None,
                sha1: None,
                primary: true,
            };
            self.bytes.insert(url, body);
            self.versions.entry(id).or_default().insert(
                0,
                Version {
                    id: format!("{slug}@{number}"),
                    number: number.into(),
                    published: number.into(),
                    game_versions: vec!["26.3".into()],
                    loaders: vec!["fabric".into()],
                    files: vec![file],
                    required: Vec::new(),
                    release,
                    blocked: None,
                },
            );
        }

        /// Every mod of the set with one stable release.
        fn set() -> Fake {
            let mut fake = Fake::default();
            for m in MODS {
                fake.add(m.slug, "1.0.0", true);
            }
            fake
        }
    }

    fn home(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "horizon-performance-mods-{name}-{}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("mods")).unwrap();
        dir
    }

    fn target() -> Target {
        Target {
            minecraft: "26.3".into(),
            loader: Some("fabric".into()),
        }
    }

    const NONE: &dyn Fn(Progress) = &|_| {};

    fn outcome<'a>(summary: &'a Summary, title: &str) -> &'a Outcome {
        summary
            .outcomes
            .iter()
            .find(|o| o.title() == title)
            .unwrap_or_else(|| panic!("{title} is missing from {summary:?}"))
    }

    fn checked<'a>(check: &'a Check, title: &str) -> &'a CheckOutcome {
        check
            .outcomes
            .iter()
            .find(|o| o.title() == title)
            .unwrap_or_else(|| panic!("{title} is missing from {check:?}"))
    }

    #[test]
    fn the_set_installs_every_mod_from_modrinth() {
        let fake = Fake::set();
        let home = home("all");

        let summary = install_with(&fake, &target(), &home, NONE);

        assert_eq!(summary.total(), MODS.len());
        assert_eq!(summary.ready(), MODS.len(), "{summary:?}");
        for m in MODS {
            assert!(
                matches!(outcome(&summary, m.title), Outcome::Installed { .. }),
                "{:?}",
                outcome(&summary, m.title)
            );
            assert!(
                fs::read_dir(home.join("mods"))
                    .unwrap()
                    .flatten()
                    .any(|e| e.file_name().to_string_lossy().starts_with(m.file_prefix)),
                "{} has no jar",
                m.title
            );
        }
    }

    #[test]
    fn a_beta_is_never_chosen_for_the_one_click_set() {
        let mut fake = Fake::set();
        fake.add("sodium", "2.0.0-beta", false);
        let home = home("beta");

        let summary = install_with(&fake, &target(), &home, NONE);

        let Outcome::Installed { version, .. } = outcome(&summary, "Sodium") else {
            panic!("{:?}", outcome(&summary, "Sodium"));
        };
        assert_eq!(version, "1.0.0", "the stable release, not the beta");
    }

    #[test]
    fn a_second_run_downloads_nothing() {
        let fake = Fake::set();
        let home = home("again");
        install_with(&fake, &target(), &home, NONE);
        let before = fake.fetched.load(Ordering::Relaxed);

        let summary = install_with(&fake, &target(), &home, NONE);

        assert_eq!(summary.ready(), MODS.len(), "{summary:?}");
        assert!(
            summary
                .outcomes
                .iter()
                .all(|o| matches!(o, Outcome::Already { .. })),
            "{summary:?}"
        );
        assert_eq!(fake.fetched.load(Ordering::Relaxed), before, "no download");
    }

    #[test]
    fn a_check_names_updates_missing_files_and_damaged_files() {
        let mut fake = Fake::set();
        let home = home("check");
        install_with(&fake, &target(), &home, NONE);
        fake.add("sodium", "2.0.0", true);
        fs::remove_file(home.join("mods/lithium-fabric-1.0.0.jar")).unwrap();
        fs::write(home.join("mods/krypton-1.0.0.jar"), b"damaged").unwrap();

        let check = check_with(&fake, &target(), &home);

        assert!(
            matches!(
                checked(&check, "Sodium"),
                CheckOutcome::Update { from, to, .. } if from == "1.0.0" && to == "2.0.0"
            ),
            "{:?}",
            checked(&check, "Sodium")
        );
        assert!(matches!(
            checked(&check, "Lithium"),
            CheckOutcome::Repair { .. }
        ));
        assert!(matches!(
            checked(&check, "Krypton"),
            CheckOutcome::Repair { .. }
        ));
        assert!(matches!(
            checked(&check, "FerriteCore"),
            CheckOutcome::Current { .. }
        ));
        assert_eq!(check.changes(), 3);
        assert_eq!(check.missing(), 0);
        assert_eq!(check.ready(), MODS.len() - 3);
    }

    #[test]
    fn a_fresh_instance_has_the_whole_set_to_install() {
        let fake = Fake::set();
        let home = home("fresh-check");

        let check = check_with(&fake, &target(), &home);

        assert_eq!(check.total(), MODS.len());
        assert_eq!(check.missing(), MODS.len());
        assert_eq!(check.changes(), MODS.len());
        assert_eq!(check.ready(), 0);
    }

    #[test]
    fn installing_repairs_files_and_removes_the_old_jar() {
        let mut fake = Fake::set();
        let home = home("repair");
        install_with(&fake, &target(), &home, NONE);
        fake.add("sodium", "2.0.0", true);
        fs::remove_file(home.join("mods/lithium-fabric-1.0.0.jar")).unwrap();
        fs::write(home.join("mods/krypton-1.0.0.jar"), b"damaged").unwrap();

        let summary = install_with(&fake, &target(), &home, NONE);

        assert!(matches!(
            outcome(&summary, "Sodium"),
            Outcome::Updated { .. }
        ));
        assert!(outcome(&summary, "Lithium").ready());
        assert!(outcome(&summary, "Krypton").ready());
        assert!(home.join("mods/sodium-fabric-2.0.0.jar").exists());
        assert!(
            !home.join("mods/sodium-fabric-1.0.0.jar").exists(),
            "the old jar is gone"
        );
        assert_eq!(
            fs::read(home.join("mods/krypton-1.0.0.jar")).unwrap(),
            b"krypton 1.0.0"
        );
        let after = check_with(&fake, &target(), &home);
        assert_eq!(after.changes(), 0, "{after:?}");
        assert_eq!(after.ready(), MODS.len());
    }

    #[test]
    fn a_check_reports_optifine_and_a_manual_jar_like_an_install_does() {
        let fake = Fake::set();
        let home = home("check-special");
        fs::write(home.join("mods/OptiFine_1.21.4_HD_U_I8.jar"), b"optifine").unwrap();
        fs::write(home.join("mods/lithium-fabric-0.5.8.jar"), b"old").unwrap();

        let check = check_with(&fake, &target(), &home);

        assert!(matches!(
            checked(&check, "Sodium"),
            CheckOutcome::Optifine { files, .. } if files.contains("OptiFine")
        ));
        assert!(matches!(
            checked(&check, "Lithium"),
            CheckOutcome::Existing { file, .. } if file == "lithium-fabric-0.5.8.jar"
        ));
        assert_eq!(check.ready(), 0);
        assert_eq!(check.changes(), 6, "the other six go in");
    }

    #[test]
    fn optifine_keeps_sodium_out_and_the_rest_goes_in() {
        let fake = Fake::set();
        let home = home("optifine");
        fs::write(home.join("mods/OptiFine_1.21.4_HD_U_I8.jar"), b"optifine").unwrap();

        let summary = install_with(&fake, &target(), &home, NONE);

        let Outcome::Optifine { files, .. } = outcome(&summary, "Sodium") else {
            panic!("{:?}", outcome(&summary, "Sodium"));
        };
        assert!(files.contains("OptiFine"), "{files}");
        for m in MODS.iter().filter(|m| m.slug != "sodium") {
            assert!(outcome(&summary, m.title).ready(), "{}", m.title);
        }
        assert_eq!(summary.ready(), MODS.len() - 1);
    }

    #[test]
    fn a_mod_without_a_release_is_one_line_and_not_a_stop() {
        let mut fake = Fake::set();
        fake.versions.remove("modernfix-id");
        let home = home("missing");

        let summary = install_with(&fake, &target(), &home, NONE);

        assert!(matches!(
            outcome(&summary, "ModernFix"),
            Outcome::NoVersion { minecraft, .. } if minecraft == "26.3"
        ));
        assert!(outcome(&summary, "Sodium").ready());
    }

    #[test]
    fn one_failing_lookup_does_not_stop_the_others() {
        let mut fake = Fake::set();
        // A project the source answers with an error; the set's own list still names it.
        fake.projects.remove("krypton");
        let home = home("failure");

        let summary = install_with(&fake, &target(), &home, NONE);

        assert!(matches!(
            outcome(&summary, "Krypton"),
            Outcome::Failed { .. }
        ));
        assert!(outcome(&summary, "Sodium").ready());
        assert!(outcome(&summary, "ModernFix").ready());
    }

    #[test]
    fn a_jar_put_there_by_another_launcher_is_named_not_duplicated() {
        let fake = Fake::set();
        let home = home("manual");
        fs::write(home.join("mods/sodium-fabric-0.5.8.jar"), b"old").unwrap();

        let summary = install_with(&fake, &target(), &home, NONE);

        assert!(matches!(
            outcome(&summary, "Sodium"),
            Outcome::Existing { file, .. } if file == "sodium-fabric-0.5.8.jar"
        ));
        assert_eq!(
            fs::read_dir(home.join("mods"))
                .unwrap()
                .flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with("sodium-"))
                .count(),
            1,
            "no second Sodium"
        );
    }

    #[test]
    fn only_a_fabric_or_quilt_instance_can_take_the_set() {
        assert!(supports(&target()));
        assert!(supports(&Target {
            minecraft: "26.3".into(),
            loader: Some("quilt".into()),
        }));
        assert!(!supports(&Target {
            minecraft: "26.3".into(),
            loader: None,
        }));
        assert!(!supports(&Target {
            minecraft: "26.3".into(),
            loader: Some("neoforge".into()),
        }));
    }

    #[test]
    fn optifine_is_found_by_its_jar_name_only() {
        let home = home("optifine-scan");
        fs::write(home.join("mods/OptiFine_1.21.4_HD_U_I8.jar"), b"x").unwrap();
        fs::write(home.join("mods/optifine-notes.txt"), b"x").unwrap();
        fs::create_dir(home.join("mods/OptiFine-folder.jar")).unwrap();

        assert_eq!(optifine(&home), ["OptiFine_1.21.4_HD_U_I8.jar".to_string()]);
    }
}
