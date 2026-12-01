//! The version fixtures shared by the integration tests (see `fixtures/versions/README.md`).

use launcher_app::ports::Sha1Hasher;
use launcher_domain::version::details::VersionDetails;
use launcher_domain::version::rules::{Arch, Environment, OsName};
use launcher_infra::hash::RustCryptoSha1;
use launcher_infra::mojang::parse_version_json;

/// One captured version file.
pub struct Fixture {
    /// Version identifier, also the file name without `.json`.
    pub id: &'static str,
    /// The file, byte for byte.
    pub body: &'static str,
    /// SHA-1 recorded when the file was captured.
    pub sha1: &'static str,
}

macro_rules! fixture {
    ($id:literal, $sha1:literal) => {
        Fixture {
            id: $id,
            body: include_str!(concat!("../fixtures/versions/", $id, ".json")),
            sha1: $sha1,
        }
    };
}

/// Every captured file.
pub const FIXTURES: [Fixture; 12] = [
    fixture!("1.7.10", "ed5d8789ed29872ea2ef1c348302b0c55e3f3468"),
    fixture!("1.8.9", "d546f1707a3f2b7d034eece5ea2e311eda875787"),
    fixture!("1.12.2", "832d95b9f40699d4961394dcf6cf549e65f15dc5"),
    fixture!("1.16.5", "fba9f7833e858a1257d810d21a3a9e3c967f9077"),
    fixture!("1.18.2", "1a561f13f2d007d968f01636e726bbb5aabbf01f"),
    fixture!("1.19.4", "20796a3daaa39e91efa5227d8692dd711e2a5167"),
    fixture!("1.20.1", "b5489b3b37d583dd6d6e6c4b8db4e02784b01efb"),
    fixture!("1.20.6", "dddcdc4566ff5a4d004f7face9cfdde41e5d26fa"),
    fixture!("1.21.1", "ff28881989ffb510d0a02b605b0aeff6aebc314b"),
    fixture!("26.3", "daeed026145a189ff7234dcd8ed5b916dc18fa9b"),
    fixture!("26.4-pre-2", "c065b489e743461297dacc2c323dad80036a9d69"),
    fixture!(
        "fabric-loader-0.20.1-1.20.1",
        "192c8d1506306cdb1de89095c29dfd13df8bb668"
    ),
];

/// Windows x64, Linux x64, macOS x64 and macOS arm64, with no features and no system version.
pub fn systems() -> [Environment; 4] {
    [
        Environment::new(OsName::Windows, Arch::X86_64),
        Environment::new(OsName::Linux, Arch::X86_64),
        Environment::new(OsName::MacOs, Arch::X86_64),
        Environment::new(OsName::MacOs, Arch::Arm64),
    ]
}

/// The parsed fixture `id`, after checking that it is still the captured file.
pub fn details(id: &str) -> VersionDetails {
    let fixture = FIXTURES.iter().find(|fixture| fixture.id == id).unwrap();
    let actual = RustCryptoSha1.sha1(fixture.body.as_bytes()).to_string();
    assert_eq!(
        actual, fixture.sha1,
        "fixture {id} changed since it was captured"
    );
    parse_version_json(fixture.body).unwrap()
}
