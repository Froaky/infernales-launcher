//! What an offline account needs so that the game still lets it join servers.
//!
//! The game asks the services of Mojang what the account may do. An offline account has no valid
//! token, so every answer is a refusal, and most versions treat a refused question as "no
//! information, play offline" and leave multiplayer on. Minecraft 1.16.4 and 1.16.5 do not: their
//! authlib (2.1.x) asks `GET /privileges` and, when the answer is a 401 whose body has no `error`
//! field (which is what the service sends), reads it as a valid answer in which every privilege
//! is off. The game then greys out "Multiplayer" and "Minecraft Realms" for good.
//!
//! That authlib reads the addresses of the services from system properties. Pointing the service
//! that answers `/privileges` at an address where nothing listens makes the question fail with a
//! connection error, which the game does treat as "play offline". The other three addresses must
//! be given too (the library ignores the group unless all four are set), and they get the same
//! values the game uses by default, so nothing else changes.
//!
//! This is about what the game itself asks: the launcher makes no connection because of it and
//! its list of hosts does not change. With the property in place the game also stops sending its
//! token `0` to `api.minecraftservices.com`, so it talks to one service less.

use crate::version::library::Library;

const AUTHLIB_GROUP: &str = "com.mojang";
const AUTHLIB_ARTIFACT: &str = "authlib";
/// The authlib series that reads the 401 of `/privileges` as "everything is off".
const MISREADING_AUTHLIB_SERIES: &str = "2.1.";

/// The addresses the game uses by default, which the library needs next to the one we change.
const AUTH_HOST: &str = "https://authserver.mojang.com";
const ACCOUNT_HOST: &str = "https://api.mojang.com";
const SESSION_HOST: &str = "https://sessionserver.mojang.com";
/// Nothing listens on port 1 of the machine itself: the connection is refused at once, without
/// a name lookup or any traffic outside the computer.
const UNREACHABLE_SERVICES_HOST: &str = "http://127.0.0.1:1";

/// The JVM arguments that keep multiplayer on for an offline account whose game ships
/// `libraries`: none for every version whose game already ignores a refused question.
#[must_use]
pub(super) fn offline_service_arguments(libraries: &[Library]) -> Vec<String> {
    if !libraries.iter().any(misreads_a_refused_privileges_call) {
        return Vec::new();
    }
    [
        ("auth", AUTH_HOST),
        ("account", ACCOUNT_HOST),
        ("session", SESSION_HOST),
        ("services", UNREACHABLE_SERVICES_HOST),
    ]
    .into_iter()
    .map(|(service, host)| format!("-Dminecraft.api.{service}.host={host}"))
    .collect()
}

fn misreads_a_refused_privileges_call(library: &Library) -> bool {
    let coordinates = &library.coordinates;
    coordinates.group() == AUTHLIB_GROUP
        && coordinates.artifact() == AUTHLIB_ARTIFACT
        && coordinates.version().starts_with(MISREADING_AUTHLIB_SERIES)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::version::maven::MavenCoordinates;

    fn library(coordinates: &str) -> Library {
        Library {
            coordinates: MavenCoordinates::parse(coordinates).unwrap(),
            artifact: None,
            natives: Vec::new(),
            native_artifacts: BTreeMap::new(),
            extract_excludes: Vec::new(),
            rules: Vec::new(),
        }
    }

    #[test]
    fn points_the_privileges_service_at_a_closed_port_for_authlib_2_1() {
        let libraries = [library("com.mojang:authlib:2.1.28")];

        assert_eq!(
            offline_service_arguments(&libraries),
            [
                "-Dminecraft.api.auth.host=https://authserver.mojang.com",
                "-Dminecraft.api.account.host=https://api.mojang.com",
                "-Dminecraft.api.session.host=https://sessionserver.mojang.com",
                "-Dminecraft.api.services.host=http://127.0.0.1:1",
            ]
        );
    }

    #[test]
    fn leaves_every_other_authlib_alone() {
        for version in [
            "1.5.21", "1.5.25", "2.2.30", "3.3.39", "4.0.43", "6.0.54", "10.0.77",
        ] {
            let libraries = [library(&format!("com.mojang:authlib:{version}"))];

            assert!(
                offline_service_arguments(&libraries).is_empty(),
                "{version}"
            );
        }
    }

    #[test]
    fn ignores_a_library_that_only_looks_like_authlib() {
        let libraries = [
            library("org.example:authlib:2.1.28"),
            library("com.mojang:brigadier:2.1.28"),
        ];

        assert_eq!(offline_service_arguments(&libraries), Vec::<String>::new());
    }

    #[test]
    fn finds_authlib_among_the_other_libraries_of_a_profile() {
        let libraries = [
            library("net.fabricmc:fabric-loader:0.14.0"),
            library("com.mojang:authlib:2.1.28"),
        ];

        assert_eq!(offline_service_arguments(&libraries).len(), 4);
    }
}
