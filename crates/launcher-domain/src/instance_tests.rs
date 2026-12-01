use super::*;

fn instance(bits: u64, created: u64, played: Option<u64>) -> Instance {
    Instance {
        id: InstanceId::from_bits(bits),
        name: InstanceName::parse("Test").unwrap(),
        version: VersionId::parse("1.7.10").unwrap(),
        loader: Loader::Vanilla,
        memory: Memory::default(),
        jvm_arguments: JvmArguments::default(),
        display: DisplayMode::GameDefault,
        created_at: Timestamp::from_unix_seconds(created),
        last_played: played.map(Timestamp::from_unix_seconds),
    }
}

#[test]
fn writes_identifiers_as_sixteen_hexadecimal_digits() {
    assert_eq!(InstanceId::from_bits(1).as_str(), "0000000000000001");
    assert_eq!(InstanceId::from_bits(u64::MAX).as_str(), "ffffffffffffffff");
}

#[test]
fn refuses_identifiers_that_are_not_sixteen_lowercase_hex_digits() {
    for raw in [
        "",
        "..",
        "0123456789abcde",
        "0123456789abcdef0",
        "0123456789ABCDEF",
        "0123456789abcdeg",
        "../../../windows",
        "0123456789abcd/f",
    ] {
        assert_eq!(InstanceId::parse(raw), Err(InvalidInstanceId), "{raw:?}");
    }
}

#[test]
fn trims_surrounding_spaces_from_names() {
    let name = InstanceName::parse("  Survival (1.21)  ").unwrap();
    assert_eq!(name.as_str(), "Survival (1.21)");
}

#[test]
fn accepts_unicode_letters_and_common_punctuation() {
    for raw in ["Año nuevo", "Créatif_2", "Mundo-1.7", "日本", "a"] {
        assert!(InstanceName::parse(raw).is_ok(), "{raw}");
    }
}

#[test]
fn refuses_empty_names() {
    assert_eq!(InstanceName::parse(""), Err(InstanceNameError::Empty));
    assert_eq!(InstanceName::parse("   "), Err(InstanceNameError::Empty));
}

#[test]
fn refuses_names_longer_than_the_limit_counting_characters() {
    let longest = "ñ".repeat(InstanceName::MAX_LEN);
    assert!(InstanceName::parse(&longest).is_ok());
    assert_eq!(
        InstanceName::parse(&format!("{longest}a")),
        Err(InstanceNameError::TooLong { max: 32 })
    );
}

#[test]
fn refuses_characters_that_cannot_be_part_of_a_folder_name() {
    for character in [
        '/', '\\', ':', '*', '?', '"', '<', '>', '|', '\0', '\n', '\u{7f}',
    ] {
        let raw = format!("a{character}b");
        assert_eq!(
            InstanceName::parse(&raw),
            Err(InstanceNameError::InvalidCharacter { character }),
            "{raw:?}"
        );
    }
}

#[test]
fn refuses_dots_at_either_end() {
    for raw in ["..", ".", ".hidden", "name."] {
        assert_eq!(
            InstanceName::parse(raw),
            Err(InstanceNameError::InvalidCharacter { character: '.' }),
            "{raw}"
        );
    }
    assert!(InstanceName::parse("a.b").is_ok());
}

#[test]
fn refuses_names_windows_reserves_with_or_without_extension() {
    for raw in [
        "CON",
        "con",
        "Nul",
        "PRN.txt",
        "aux.tar.gz",
        "COM1",
        "lpt9",
        "con .txt",
    ] {
        assert_eq!(
            InstanceName::parse(raw),
            Err(InstanceNameError::Reserved),
            "{raw}"
        );
    }
    for raw in ["CONSOLE", "COM10", "LPT0", "icon"] {
        assert!(InstanceName::parse(raw).is_ok(), "{raw}");
    }
}

#[test]
fn orders_played_instances_first_most_recent_first() {
    let mut list = [
        instance(1, 100, None),
        instance(2, 50, Some(500)),
        instance(3, 300, None),
        instance(4, 10, Some(900)),
    ];

    list.sort_by(library_order);

    let order: Vec<&str> = list.iter().map(|item| item.id.as_str()).collect();
    assert_eq!(
        order,
        [
            "0000000000000004",
            "0000000000000002",
            "0000000000000003",
            "0000000000000001",
        ]
    );
}

#[test]
fn breaks_ties_by_identifier() {
    let mut list = [instance(2, 100, None), instance(1, 100, None)];
    list.sort_by(library_order);
    assert_eq!(list[0].id.as_str(), "0000000000000001");
}

#[test]
fn timestamps_keep_their_seconds() {
    assert_eq!(Timestamp::from_unix_seconds(42).unix_seconds(), 42);
}

#[test]
fn replaces_the_settings_and_nothing_else() {
    let original = instance(1, 100, Some(200));
    let settings = InstanceSettings {
        memory: Memory::with_maximum(4096).unwrap(),
        jvm_arguments: JvmArguments::parse(["-XX:+UseG1GC"]).unwrap(),
        display: DisplayMode::Fullscreen,
    };

    let changed = original.clone().with_settings(settings.clone());

    assert_eq!(changed.settings(), settings);
    assert_eq!(changed.id, original.id);
    assert_eq!(changed.name, original.name);
    assert_eq!(changed.last_played, original.last_played);
}

#[test]
fn renaming_keeps_the_identifier_and_the_rest() {
    let original = instance(1, 100, Some(200));

    let renamed = original
        .clone()
        .renamed(InstanceName::parse("Creative").unwrap());

    assert_eq!(renamed.name.as_str(), "Creative");
    assert_eq!(renamed.id, original.id);
    assert_eq!(renamed.last_played, original.last_played);
}

#[test]
fn a_copy_has_a_new_identity_and_date_and_the_same_settings() {
    let mut original = instance(1, 100, Some(200));
    original.jvm_arguments = JvmArguments::parse(["-Da=1"]).unwrap();
    original.display = DisplayMode::Fullscreen;

    let copy = original.copy_as(
        InstanceId::from_bits(2),
        InstanceName::parse("Copy").unwrap(),
        Timestamp::from_unix_seconds(900),
    );

    assert_eq!(copy.id, InstanceId::from_bits(2));
    assert_eq!(copy.name.as_str(), "Copy");
    assert_eq!(copy.created_at, Timestamp::from_unix_seconds(900));
    assert_eq!(copy.last_played, None);
    assert_eq!(copy.version, original.version);
    assert_eq!(copy.settings(), original.settings());
}

fn fabric_instance() -> Instance {
    Instance {
        loader: Loader::Fabric {
            loader_version: LoaderVersion::parse("0.20.1").unwrap(),
        },
        version: VersionId::parse("1.20.1").unwrap(),
        ..instance(1, 100, None)
    }
}

#[test]
fn a_vanilla_instance_launches_its_minecraft_version() {
    let vanilla = instance(1, 100, None);

    assert_eq!(vanilla.launch_version(), vanilla.version);
    assert_eq!(vanilla.loader.kind(), LoaderKind::Vanilla);
}

#[test]
fn a_fabric_instance_launches_the_profile_of_its_build() {
    let fabric = fabric_instance();

    assert_eq!(
        fabric.launch_version(),
        VersionId::parse("fabric-loader-0.20.1-1.20.1").unwrap()
    );
    assert_eq!(fabric.loader.kind(), LoaderKind::Fabric);
}

#[test]
fn a_copy_keeps_the_loader_and_its_build() {
    let original = fabric_instance();

    let copy = original.copy_as(
        InstanceId::from_bits(2),
        InstanceName::parse("Copy").unwrap(),
        Timestamp::from_unix_seconds(900),
    );

    assert_eq!(copy.loader, original.loader);
    assert_eq!(copy.launch_version(), original.launch_version());
}
