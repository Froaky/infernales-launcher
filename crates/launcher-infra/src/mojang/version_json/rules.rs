//! Conversion of rules and arguments into domain types.

use launcher_domain::version::arguments::{Argument, ArgumentFormat, Arguments};
use launcher_domain::version::rules::{
    Arch, OsCondition, OsName, OsVersionPattern, Rule, RuleAction,
};

use super::VersionJsonError;
use super::dto::{ArgumentDto, ArgumentsDto, OsDto, RuleDto, ValueDto};

pub(super) fn to_rules(dtos: Vec<RuleDto>) -> Result<Vec<Rule>, VersionJsonError> {
    dtos.into_iter().map(to_rule).collect()
}

fn to_rule(dto: RuleDto) -> Result<Rule, VersionJsonError> {
    let action = match dto.action.as_str() {
        "allow" => RuleAction::Allow,
        "disallow" => RuleAction::Disallow,
        _ => return Err(VersionJsonError::UnknownRuleAction),
    };
    Ok(Rule {
        action,
        os: dto.os.as_ref().map(to_os_condition),
        features: dto.features,
    })
}

fn to_os_condition(dto: &OsDto) -> OsCondition {
    OsCondition {
        name: dto.name.as_deref().map(OsName::from_mojang),
        arch: dto.arch.as_deref().map(Arch::from_name),
        version: dto.version.as_deref().map(OsVersionPattern::new),
    }
}

/// Picks the argument format: the modern lists win when a file has both.
pub(super) fn to_arguments(
    modern: Option<ArgumentsDto>,
    legacy: Option<&str>,
) -> Result<Option<Arguments>, VersionJsonError> {
    if let Some(dto) = modern {
        return Ok(Some(Arguments {
            format: ArgumentFormat::Modern,
            game: to_argument_list(dto.game)?,
            jvm: to_argument_list(dto.jvm)?,
        }));
    }
    Ok(legacy.map(Arguments::from_legacy))
}

fn to_argument_list(dtos: Vec<ArgumentDto>) -> Result<Vec<Argument>, VersionJsonError> {
    dtos.into_iter()
        .map(|dto| match dto {
            ArgumentDto::Plain(value) => Ok(Argument::Plain(value)),
            ArgumentDto::Conditional { rules, value } => Ok(Argument::Conditional {
                rules: to_rules(rules)?,
                values: match value {
                    ValueDto::One(value) => vec![value],
                    ValueDto::Many(values) => values,
                },
            }),
        })
        .collect()
}
