//! The real source of version files: Mojang's, plus the profiles of the Fabric loader.

use launcher_app::loader_profiles::LoaderProfiles;
use launcher_domain::network::AllowedHosts;
use launcher_infra::hash::RustCryptoSha1;
use launcher_infra::loaders::FabricInstaller;
use launcher_infra::mojang::MojangVersionSource;
use launcher_infra::transport::ReqwestTransport;

/// The Fabric metadata service over the shared transport.
pub type RealFabric = FabricInstaller<ReqwestTransport>;

/// Resolves a Minecraft version, or the Fabric profile of one.
pub type RealVersionSource =
    LoaderProfiles<RealFabric, MojangVersionSource<RustCryptoSha1, ReqwestTransport>>;

/// The Fabric service, to ask which builds a Minecraft version has.
pub fn fabric(transport: ReqwestTransport, allowed: AllowedHosts) -> RealFabric {
    FabricInstaller::with_transport(transport, allowed)
}

/// Version files from Mojang's servers and Fabric profiles from the Fabric service.
pub fn version_source(transport: ReqwestTransport, allowed: AllowedHosts) -> RealVersionSource {
    let mojang =
        MojangVersionSource::with_transport(transport.clone(), allowed.clone(), RustCryptoSha1);
    LoaderProfiles::new(fabric(transport, allowed), mojang)
}
