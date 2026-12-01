//! The mods an instance already has: what Infernales installed (and why), the `.jar` files the
//! player put by hand, and the rules to remove a mod without breaking the ones that need it.

use std::collections::BTreeSet;

use crate::integrity::Sha512Hex;

use super::file_name::ModFileName;
use super::ids::{ModVersionId, ProjectId};

/// Why a mod is in the instance.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallReason {
    /// The player asked for it.
    Chosen,
    /// Another mod needs it.
    Dependency,
}

/// A mod Infernales installed, as `mods.json` remembers it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledMod {
    /// The project.
    pub project: ProjectId,
    /// The short name of the project.
    pub slug: String,
    /// The name to show.
    pub title: String,
    /// The installed version.
    pub version: ModVersionId,
    /// The number of the installed version.
    pub version_number: String,
    /// The file in the `mods` folder.
    pub file_name: ModFileName,
    /// The SHA-512 the file had when it was verified.
    pub sha512: Sha512Hex,
    /// The size in bytes the file had when it was verified.
    pub size: u64,
    /// Why it is here.
    pub reason: InstallReason,
    /// The projects this version cannot work without. Kept so that removing a mod needs no
    /// network.
    pub requires: Vec<ProjectId>,
    /// The projects this version refuses to work with.
    pub incompatible: Vec<ProjectId>,
}

impl InstalledMod {
    /// Whether `name` (an id or a slug, which a source accepts for the same project) names this
    /// mod.
    #[must_use]
    pub fn is_named(&self, name: &ProjectId) -> bool {
        self.project == *name || self.slug == name.as_str()
    }
}

/// A `.jar` found in the `mods` folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ListedJar {
    /// The name on disk.
    pub name: String,
    /// The size in bytes.
    pub size: u64,
}

/// A jar nobody installed through Infernales: the player's own. It is listed and never
/// touched.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExternalMod {
    /// The name on disk.
    pub name: String,
    /// The size in bytes.
    pub size: u64,
}

/// The mods Infernales installed in one instance.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct InstalledMods(Vec<InstalledMod>);

/// Which dependencies nobody needs any more are removed together with a mod.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrphanPolicy {
    /// Keep them.
    Keep,
    /// Remove them too.
    Remove,
}

/// A mod that cannot be removed alone because others need it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Blocker {
    /// The mod to remove.
    pub project: ProjectId,
    /// Everything that needs it, directly or not, and is not being removed.
    pub dependents: Vec<ProjectId>,
}

/// What removing some mods would do.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct RemovalPlan {
    /// The mods the player asked to remove and that Infernales installed.
    pub requested: Vec<ProjectId>,
    /// Requested mods that other mods still need. While there are any, nothing is removed:
    /// the player must also remove the dependents (or keep the mod).
    pub blocked: Vec<Blocker>,
    /// Dependencies that only the removed mods needed. Offered, never removed unasked.
    pub orphans: Vec<ProjectId>,
}

impl RemovalPlan {
    /// Whether the removal can go ahead: no mod is still needed by one that stays.
    #[must_use]
    pub fn is_allowed(&self) -> bool {
        self.blocked.is_empty() && !self.requested.is_empty()
    }

    /// Every project that goes when the removal runs with `policy`.
    #[must_use]
    pub fn projects_to_remove(&self, policy: OrphanPolicy) -> Vec<ProjectId> {
        let orphans = match policy {
            OrphanPolicy::Keep => &[][..],
            OrphanPolicy::Remove => &self.orphans[..],
        };
        self.requested.iter().chain(orphans).cloned().collect()
    }
}

impl InstalledMods {
    /// The mods in the given order.
    #[must_use]
    pub fn new(mods: Vec<InstalledMod>) -> Self {
        Self(mods)
    }

    /// Every mod, in the order they were installed.
    #[must_use]
    pub fn all(&self) -> &[InstalledMod] {
        &self.0
    }

    /// The mod of `project` (named by id or by slug), if installed.
    #[must_use]
    pub fn get(&self, project: &ProjectId) -> Option<&InstalledMod> {
        self.0.iter().find(|installed| installed.is_named(project))
    }

    /// The same list without the mods of `projects`.
    #[must_use]
    pub fn without(&self, projects: &[ProjectId]) -> Self {
        Self(
            self.0
                .iter()
                .filter(|installed| !projects.iter().any(|name| installed.is_named(name)))
                .cloned()
                .collect(),
        )
    }

    /// The jars of the `mods` folder that are not mods Infernales installed. The comparison
    /// ignores letter case, as the file systems of Windows and macOS do.
    #[must_use]
    pub fn external_among(&self, jars: &[ListedJar]) -> Vec<ExternalMod> {
        let is_installed = |jar: &ListedJar| {
            self.0
                .iter()
                .any(|installed| installed.file_name.as_str().eq_ignore_ascii_case(&jar.name))
        };
        jars.iter()
            .filter(|jar| jar.name.to_ascii_lowercase().ends_with(".jar") && !is_installed(jar))
            .map(|jar| ExternalMod {
                name: jar.name.clone(),
                size: jar.size,
            })
            .collect()
    }

    /// What removing `requested` would do. Mods that Infernales did not install are ignored.
    #[must_use]
    pub fn plan_removal(&self, requested: &[ProjectId]) -> RemovalPlan {
        // Whatever the caller names a mod by (id or slug), the plan speaks in ids.
        let requested: Vec<ProjectId> = requested
            .iter()
            .filter_map(|name| self.get(name))
            .map(|installed| installed.project.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        // A dependent that only exists for the mods being removed goes with them (a pair of
        // mods that need each other, for example): it must not block the removal.
        let orphans = self.orphans_after(&requested);
        let blocked = requested
            .iter()
            .filter_map(|project| {
                let mut dependents = self.dependents_outside(project, &requested);
                dependents.retain(|dependent| !orphans.contains(dependent));
                (!dependents.is_empty()).then(|| Blocker {
                    project: project.clone(),
                    dependents,
                })
            })
            .collect();
        RemovalPlan {
            requested,
            blocked,
            orphans,
        }
    }

    /// Everything that needs `project`, directly or through another mod, except `removed`.
    fn dependents_outside(&self, project: &ProjectId, removed: &[ProjectId]) -> Vec<ProjectId> {
        let mut found = BTreeSet::new();
        let mut pending = vec![project.clone()];
        while let Some(current) = pending.pop() {
            for installed in &self.0 {
                let needs_it = installed.requires.contains(&current);
                if needs_it
                    && !removed.contains(&installed.project)
                    && found.insert(installed.project.clone())
                {
                    pending.push(installed.project.clone());
                }
            }
        }
        found.into_iter().collect()
    }

    /// The dependencies that no mod left needs once `removed` is gone, found repeatedly:
    /// removing an orphan can orphan its own dependencies.
    fn orphans_after(&self, removed: &[ProjectId]) -> Vec<ProjectId> {
        let mut gone: BTreeSet<ProjectId> = removed.iter().cloned().collect();
        let mut orphans = BTreeSet::new();
        loop {
            let next: Vec<ProjectId> = self
                .0
                .iter()
                .filter(|installed| installed.reason == InstallReason::Dependency)
                .filter(|installed| !gone.contains(&installed.project))
                .filter(|installed| {
                    !self.0.iter().any(|other| {
                        !gone.contains(&other.project)
                            && other.requires.contains(&installed.project)
                    })
                })
                .map(|installed| installed.project.clone())
                .collect();
            if next.is_empty() {
                return orphans.into_iter().collect();
            }
            for project in next {
                gone.insert(project.clone());
                orphans.insert(project);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(raw: &str) -> ProjectId {
        ProjectId::parse(raw).unwrap()
    }

    fn installed(project: &str, reason: InstallReason, requires: &[&str]) -> InstalledMod {
        InstalledMod {
            project: id(project),
            slug: project.to_owned(),
            title: project.to_uppercase(),
            version: ModVersionId::parse("v1").unwrap(),
            version_number: "1.0".to_owned(),
            file_name: ModFileName::sanitize(&format!("{project}-1.0.jar")).unwrap(),
            sha512: Sha512Hex::from_bytes([7; 64]),
            size: 10,
            reason,
            requires: requires.iter().map(|raw| id(raw)).collect(),
            incompatible: Vec::new(),
        }
    }

    /// iris (chosen) needs sodium (dependency); lithium is chosen and stands alone.
    fn mods() -> InstalledMods {
        InstalledMods::new(vec![
            installed("sodium", InstallReason::Dependency, &[]),
            installed("iris", InstallReason::Chosen, &["sodium"]),
            installed("lithium", InstallReason::Chosen, &[]),
        ])
    }

    #[test]
    fn removing_a_mod_that_another_needs_is_blocked_and_says_who() {
        let plan = mods().plan_removal(&[id("sodium")]);

        assert!(!plan.is_allowed());
        assert_eq!(
            plan.blocked,
            [Blocker {
                project: id("sodium"),
                dependents: vec![id("iris")]
            }]
        );
    }

    #[test]
    fn removing_the_dependent_too_unblocks_it() {
        let plan = mods().plan_removal(&[id("sodium"), id("iris")]);

        assert!(plan.is_allowed());
        assert_eq!(plan.blocked.len(), 0);
    }

    #[test]
    fn removing_a_mod_offers_to_remove_the_dependencies_nobody_else_needs() {
        let plan = mods().plan_removal(&[id("iris")]);

        assert!(plan.is_allowed());
        assert_eq!(plan.orphans, [id("sodium")]);
        assert_eq!(plan.projects_to_remove(OrphanPolicy::Keep), [id("iris")]);
        assert_eq!(
            plan.projects_to_remove(OrphanPolicy::Remove),
            [id("iris"), id("sodium")]
        );
    }

    #[test]
    fn a_dependency_still_needed_by_another_mod_is_not_an_orphan() {
        let mut list = mods().all().to_vec();
        list.push(installed("indium", InstallReason::Chosen, &["sodium"]));

        let plan = InstalledMods::new(list).plan_removal(&[id("iris")]);

        assert_eq!(plan.orphans.len(), 0);
    }

    #[test]
    fn a_chosen_mod_is_never_an_orphan_even_if_nobody_needs_it() {
        let plan = mods().plan_removal(&[id("iris")]);

        assert!(!plan.orphans.contains(&id("lithium")));
    }

    #[test]
    fn orphans_are_found_down_the_whole_chain() {
        let chain = InstalledMods::new(vec![
            installed("app", InstallReason::Chosen, &["middle"]),
            installed("middle", InstallReason::Dependency, &["base"]),
            installed("base", InstallReason::Dependency, &[]),
        ]);

        let plan = chain.plan_removal(&[id("app")]);

        assert_eq!(plan.orphans, [id("base"), id("middle")]);
    }

    #[test]
    fn a_dependent_that_needs_it_through_another_mod_blocks_too() {
        let chain = InstalledMods::new(vec![
            installed("app", InstallReason::Chosen, &["middle"]),
            installed("middle", InstallReason::Dependency, &["base"]),
            installed("base", InstallReason::Dependency, &[]),
        ]);

        let plan = chain.plan_removal(&[id("base")]);

        assert_eq!(plan.blocked[0].dependents, [id("app"), id("middle")]);
    }

    #[test]
    fn a_dependency_cycle_does_not_loop_forever() {
        let cycle = InstalledMods::new(vec![
            installed("a", InstallReason::Chosen, &["b"]),
            installed("b", InstallReason::Dependency, &["a"]),
        ]);

        let plan = cycle.plan_removal(&[id("a")]);

        assert!(plan.is_allowed());
        assert_eq!(plan.orphans, [id("b")]);
    }

    #[test]
    fn ignores_projects_that_were_not_installed_by_the_launcher() {
        let plan = mods().plan_removal(&[id("unknown"), id("lithium"), id("lithium")]);

        assert_eq!(plan.requested, [id("lithium")]);
        assert!(!mods().plan_removal(&[id("unknown")]).is_allowed());
    }

    #[test]
    fn a_mod_can_be_named_by_its_slug_as_well_as_by_its_id() {
        let mut sodium = installed("AANobbMI", InstallReason::Chosen, &[]);
        sodium.slug = "sodium".to_owned();
        let list = InstalledMods::new(vec![sodium]);

        let plan = list.plan_removal(&[id("sodium")]);

        assert_eq!(plan.requested, [id("AANobbMI")]);
        assert!(list.get(&id("sodium")).is_some());
        assert_eq!(list.without(&[id("sodium")]).all().len(), 0);
    }

    #[test]
    fn jars_put_by_hand_are_external_and_the_installed_ones_are_not() {
        let jar = |name: &str| ListedJar {
            name: name.to_owned(),
            size: 5,
        };
        let jars = [
            jar("sodium-1.0.jar"),
            jar("MyOwnMod.jar"),
            jar("IRIS-1.0.JAR"),
            jar("notes.txt"),
        ];

        let external = mods().external_among(&jars);

        assert_eq!(
            external,
            [ExternalMod {
                name: "MyOwnMod.jar".to_owned(),
                size: 5
            }]
        );
    }

    #[test]
    fn removes_projects_from_the_list_without_touching_the_rest() {
        let rest = mods().without(&[id("iris")]);

        let names: Vec<_> = rest.all().iter().map(|m| m.project.to_string()).collect();
        assert_eq!(names, ["sodium", "lithium"]);
    }
}
