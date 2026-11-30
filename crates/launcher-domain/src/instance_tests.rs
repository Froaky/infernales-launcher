use super::*;

fn instance(bits: u64, created: u64, played: Option<u64>) -> Instance {
    Instance {
        id: InstanceId::from_bits(bits),
        name: InstanceName::parse("Test").unwrap(),
        version: VersionId::parse("1.7.10").unwrap(),
        loader: Loader::Vanilla,
        memory: Memory::default(),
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
