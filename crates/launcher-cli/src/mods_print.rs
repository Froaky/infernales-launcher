//! What the `mods` command shows. English text on purpose: the CLI is a developer bench, and
//! the interface of the app translates the same facts through its own files.

use launcher_app::usecases::{
    InstanceModsOverview, ModInstallReport, ModSearchResults, RemovalPreview,
};
use launcher_domain::mods::recipe::Recipe;
use launcher_domain::mods::{
    InstallReason, ModInstallPlan, PlanAction, PlanEntry, SkipReason, SkippedMod,
};
use launcher_domain::settings::Language;

use crate::progress_printer::megabytes;

/// The recipes, with the mods each one installs.
pub fn recipes(recipes: &[Recipe]) {
    for recipe in recipes {
        println!(
            "{}  {}",
            recipe.id(),
            recipe.name().in_language(Language::English)
        );
        println!(
            "    {}",
            recipe.description().in_language(Language::English)
        );
        for entry in recipe.mods() {
            let why = entry.reason.in_language(Language::English);
            println!("    - {:<18} {why}", entry.slug);
        }
    }
}

/// A page of search results.
pub fn search(results: &ModSearchResults) {
    let page = &results.page;
    println!(
        "{} mods match; showing {} from {}",
        page.total,
        page.hits.len(),
        page.offset
    );
    for hit in &page.hits {
        let installed = if results.installed.contains(&hit.id) {
            "  [installed]"
        } else {
            ""
        };
        println!(
            "  {:<22} {} ({}, {} downloads){installed}",
            hit.slug, hit.title, hit.id, hit.downloads
        );
        println!("      {}", hit.description);
    }
}

fn reason_of(entry: &PlanEntry, plan: &ModInstallPlan) -> String {
    match entry.reason {
        InstallReason::Chosen => "chosen".to_owned(),
        InstallReason::Dependency => {
            let names: Vec<String> = entry
                .required_by
                .iter()
                .map(|project| {
                    plan.entries
                        .iter()
                        .find(|other| &other.project.id == project)
                        .map_or_else(|| project.to_string(), |other| other.project.title.clone())
                })
                .collect();
            if names.is_empty() {
                "needed by another mod".to_owned()
            } else {
                format!("needed by {}", names.join(", "))
            }
        }
    }
}

/// The summary of what a request would install, before anything is.
pub fn plan(plan: &ModInstallPlan) {
    println!(
        "\nfor Minecraft {} with {:?}:",
        plan.target.game, plan.target.loader
    );
    for entry in &plan.entries {
        let (mark, note) = match &entry.action {
            PlanAction::Install => ("+", String::new()),
            PlanAction::Replace { replaces } => ("~", format!("  replaces {replaces}")),
            PlanAction::Keep => ("=", "  already installed".to_owned()),
        };
        println!(
            "  {mark} {:<24} {:<28} {:>9}  {}{note}",
            entry.project.title,
            entry.version.number,
            megabytes(entry.file.size),
            reason_of(entry, plan)
        );
    }
    for skipped in &plan.skipped {
        println!("  ! {}", describe_skip(skipped));
    }
    println!("download     {}", megabytes(plan.download_bytes()));
}

fn describe_skip(skipped: &SkippedMod) -> String {
    let name = skipped
        .title
        .clone()
        .unwrap_or_else(|| skipped.project.to_string());
    let why = match &skipped.reason {
        SkipReason::NotFound => "does not exist on Modrinth".to_owned(),
        SkipReason::NoCompatibleVersion => {
            "has no version for this Minecraft version and loader".to_owned()
        }
        SkipReason::MissingDependency { dependency } => {
            format!("needs {dependency}, which has no version for this instance")
        }
        SkipReason::Conflict { with } => format!("does not work together with {with}"),
        SkipReason::TooLarge => "is too large".to_owned(),
        SkipReason::LimitExceeded => "would pull in too many mods".to_owned(),
    };
    format!("{name} left out: {why}")
}

/// What an install did.
pub fn report(report: &ModInstallReport) {
    for reported in &report.mods {
        let what = if reported.was_downloaded {
            "installed"
        } else {
            "kept"
        };
        println!("{what:<12} {} {}", reported.title, reported.version_number);
    }
    for skipped in &report.skipped {
        println!("left out     {}", describe_skip(skipped));
    }
    println!("downloaded   {}", megabytes(report.downloaded_bytes));
}

/// The mods of an instance and the jars the player put there.
pub fn overview(overview: &InstanceModsOverview) {
    println!(
        "\nmods installed by Infernales ({}):",
        overview.installed.len()
    );
    for entry in &overview.installed {
        let kept = &entry.installed;
        let reason = match kept.reason {
            InstallReason::Chosen => "chosen",
            InstallReason::Dependency => "dependency",
        };
        let missing = if entry.is_present {
            ""
        } else {
            "  [FILE MISSING]"
        };
        println!(
            "  {:<24} {:<28} {:<32} {reason}{missing}",
            kept.title, kept.version_number, kept.file_name
        );
    }
    println!("jars put there by hand ({}):", overview.external.len());
    for external in &overview.external {
        println!("  {} ({} bytes)", external.name, external.size);
    }
}

/// What a removal would do.
pub fn removal(preview: &RemovalPreview) {
    let name = |project: &launcher_domain::mods::ProjectId| {
        preview
            .names
            .get(project)
            .cloned()
            .unwrap_or_else(|| project.to_string())
    };
    for blocker in &preview.plan.blocked {
        let dependents: Vec<String> = blocker.dependents.iter().map(&name).collect();
        println!(
            "blocked      {} is needed by {}",
            name(&blocker.project),
            dependents.join(", ")
        );
    }
    for orphan in &preview.plan.orphans {
        println!(
            "orphan       {} is no longer needed by anyone (use --orphans)",
            name(orphan)
        );
    }
}
