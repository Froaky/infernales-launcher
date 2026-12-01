/** A service Infernales talks to, with every domain it uses. */
export interface NetworkService {
  /** Translation key suffix: `settings.network.service.<id>`. */
  readonly id: 'mojang' | 'fabric' | 'modrinth';
  readonly domains: readonly string[];
}

/**
 * The closed list of domains the launcher may contact, grouped by service. It is the only
 * copy in the interface and must match `AllowedHosts::official()` (Rust) and section 5 of
 * `docs/FIRMA-DE-CODIGO.md`; `network-domains.test.ts` compares the three.
 */
export const NETWORK_SERVICES: readonly NetworkService[] = [
  {
    id: 'mojang',
    domains: [
      'piston-meta.mojang.com',
      'piston-data.mojang.com',
      'launchermeta.mojang.com',
      'launcher.mojang.com',
      'libraries.minecraft.net',
      'resources.download.minecraft.net',
    ],
  },
  { id: 'fabric', domains: ['meta.fabricmc.net', 'maven.fabricmc.net'] },
  { id: 'modrinth', domains: ['api.modrinth.com', 'cdn.modrinth.com'] },
];

/** Every allowed domain, flat. */
export const NETWORK_DOMAINS: readonly string[] = NETWORK_SERVICES.flatMap((service) => service.domains);
