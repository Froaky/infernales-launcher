import { describe, expect, it } from 'vitest';

import { NETWORK_DOMAINS } from './network-domains';
// The Rust list and the privacy policy, read as text (Vite's `?raw`): no Node types needed.
import rustNetworkSource from '../../../../../crates/launcher-domain/src/network.rs?raw';
import privacyPolicyDocument from '../../../../../docs/FIRMA-DE-CODIGO.md?raw';

/** The domains of `OFFICIAL_HOSTS` in the Rust source. */
function hostsInRust(): string[] {
  const list = /const OFFICIAL_HOSTS: &\[&str\] = &\[([\s\S]*?)\];/.exec(rustNetworkSource)?.[1] ?? '';
  return [...list.matchAll(/"([^"]+)"/g)].map((match) => match[1] ?? '');
}

/** The domains the privacy policy (section 5) names between backticks. */
function hostsInPolicy(): string[] {
  const section = /## 5\. Política de privacidad[\s\S]*?\n## 6\./.exec(privacyPolicyDocument)?.[0] ?? '';
  const sentence = /Actions that the user starts contact only these services:[^\n]*/.exec(section)?.[0] ?? '';
  return [...sentence.matchAll(/`([a-z0-9.-]+\.[a-z]+)`/g)].map((match) => match[1] ?? '');
}

describe('NETWORK_DOMAINS', () => {
  it('lists exactly the hosts AllowedHosts::official() allows', () => {
    expect(hostsInRust().length).toBeGreaterThan(0);
    expect([...NETWORK_DOMAINS].sort()).toEqual(hostsInRust().sort());
  });

  it('lists exactly the domains the privacy policy names', () => {
    expect(hostsInPolicy().length).toBeGreaterThan(0);
    expect([...NETWORK_DOMAINS].sort()).toEqual(hostsInPolicy().sort());
  });

  it('has no repeated domain', () => {
    expect(new Set(NETWORK_DOMAINS).size).toBe(NETWORK_DOMAINS.length);
  });
});
