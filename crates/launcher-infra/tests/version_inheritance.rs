//! A real Fabric profile resolved over the real Mojang version it inherits from.

#![allow(
    clippy::unwrap_used,
    reason = "the fixtures are known to be valid; a failure must stop the test"
)]

mod support;

use launcher_app::testing::InMemoryVersionSource;
use launcher_app::usecases::ResolveVersion;
use launcher_domain::version::VersionId;
use support::{details, systems};

#[tokio::test]
async fn fabric_profile_merges_over_its_game_version() {
    let source = InMemoryVersionSource::with_versions([
        details("1.20.1"),
        details("fabric-loader-0.20.1-1.20.1"),
    ]);
    let id = VersionId::parse("fabric-loader-0.20.1-1.20.1").unwrap();

    let version = ResolveVersion::new(source).execute(&id).await.unwrap();

    let [windows, ..] = systems();
    assert_eq!(version.id, id);
    assert_eq!(
        version.main_class,
        "net.fabricmc.loader.impl.launch.knot.KnotClient"
    );
    assert_eq!(version.java.major_version, 17);
    assert_eq!(version.asset_index.as_ref().unwrap().id, "5");
    assert_eq!(version.libraries.len(), 96);
    assert_eq!(version.libraries_for(&windows).count(), 72);
    assert_eq!(
        version.libraries[0].coordinates.to_string(),
        "org.ow2.asm:asm:9.10.1"
    );
    let loader = version.libraries[7].artifact.as_ref().unwrap();
    assert_eq!(
        loader.url,
        "https://maven.fabricmc.net/net/fabricmc/fabric-loader/0.20.1/fabric-loader-0.20.1.jar"
    );
    // Fabric publishes no hash for its own loader and intermediary jars, only for the rest.
    assert_eq!(loader.sha1, None);
    assert!(
        version.libraries[0]
            .artifact
            .as_ref()
            .unwrap()
            .sha1
            .is_some()
    );
    let jvm = version.arguments.jvm_for(&windows);
    assert_eq!(jvm.len(), 12);
    assert_eq!(jvm[1], "-Djava.library.path=${natives_directory}");
    assert_eq!(jvm[8], "${classpath}");
    assert_eq!(jvm[11], "-DFabricMcEmu= net.minecraft.client.main.Main ");
}
