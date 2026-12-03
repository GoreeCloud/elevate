# Native authorization boundary and threat review (development)

Status: maintainer design review, not independent assessment or live authorization qualification. No privileged code is shipped. The preview CLI is not an access-control boundary; all its outputs are advisory. A successful exit code does not grant privileges. The lifecycle is a fixture, not an approval credential.

## Reuse decision

Prefer established OS administrative interfaces and their native authorization and owner authentication. Do not implement a new general-purpose root execution daemon or alternative route around connector restrictions. The owner must use only supported access paths; if a connector prohibits a privileged operation it remains prohibited through Elevate. Any future integration is subject to independent review, actual authorization and applicable provider permissions. Do not add a remote root endpoint, generic command executor, password capture, blanket passwordless access, or privilege delegation to an AI agent.

Polkit separates authorization decisions from the mechanism performing an operation. Its reference manual warns that cached authorization can apply despite changed check details. Do not treat cached authorization, client flags or simulated state as operation-specific consent. Where a platform provides no suitable permitted interface, stop and report the limitation.

References:
- https://polkit.pages.freedesktop.org/polkit/polkit.8.html
- https://polkit.pages.freedesktop.org/polkit/PolkitAuthority.html
- https://www.freedesktop.org/software/polkit/docs/latest/polkit-apps.html

## Threats and required evidence

| Threat | Current control | Qualification required before live use |
| --- | --- | --- |
| Arbitrary command execution | No execution facility; fixed synthetic inventory | Native interface review; no arbitrary shell or executable input |
| Confused deputy / spoofed identity | No identity or grant facility | Verified native principal; independent authorization at the actual operation boundary |
| Replay, clock manipulation, revoked approval | Synthetic lifecycle tests only | Independent review of native lifecycle and cancellation semantics |
| Input abuse or log disclosure | Bounded argument count and length, exact matching, fixed output, no persistent logs | Fuzz and resource-limit review; privacy-controlled evidence |
| Privileged service compromise | No daemon, network listener or service installation | Prefer existing OS services; minimize authority; independent assessment |
| Provider restriction bypass | Explicitly unsupported; no execution adapter | Written supported integration path, no alternate path around blocked commands |
| Update and supply-chain compromise | Protected branch, offline dependency-free tests | Independent review, reproducible package, provenance and release acceptance |

## Acceptance decision

Do not promote to production. An independent security reviewer and the owner must approve any real OS integration; the review must include unsupported or forbidden requests, failure handling, identity, privacy, audit and recovery. Existing CLI preview remains useful for planning only.
