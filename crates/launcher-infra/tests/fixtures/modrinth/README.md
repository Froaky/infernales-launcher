# Modrinth fixtures

Real answers of `https://api.modrinth.com/v2`, captured on 2026-12-01 with
`User-Agent: infernales-launcher/0.1.0 (github.com/Froaky/infernales-launcher)`.
The adapter tests serve them from a fake transport, so no test touches the network.

| File | Request |
|---|---|
| `project-<slug>.json` | `GET /project/<slug>` (sodium, iris, lithium, fabric-api, ferrite-core) |
| `versions-<slug>-1.20.1.json` | `GET /project/<slug>/version?game_versions=["1.20.1"]&loaders=["fabric"]&include_changelog=false` |
| `versions-sodium-1.7.10.json` | The same for Minecraft 1.7.10: `[]` |
| `search-sodium-1.20.1.json` | `GET /search?query=sodium&facets=[["project_type:mod"],["versions:1.20.1"],["categories:fabric"]]&index=relevance&offset=0&limit=5` |
| `projects-contract.json` | `GET /projects?ids=["no-such-mod-xyz","sodium"]`: the one that does not exist is left out |
| `versions-contract.json` | `GET /versions?ids=["zzzzzzzz","OihdIimA"]` |
| `versions-pinned-sodium.json` | `GET /versions?ids=["ryOMVRuG"]`: the version Iris 1.7.6 pins as its dependency |

To capture them again, use the same requests with `curl -G --data-urlencode` and the
`User-Agent` above. Do not edit them by hand: when Modrinth changes its answer, capture it
again and fix what the tests find.

Something worth knowing from the real data: Iris 1.7.6 requires Sodium and pins
`ryOMVRuG` (0.5.12-beta.2) while the newest Sodium for 1.20.1 is 0.5.13; older Iris versions
require Sodium without pinning a version.
