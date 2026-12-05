# GoreeCloud Elevate

Native Rust administrative-request policy preview for the GoreeCloud personal and family ecosystem. Apache-2.0.

**0.1.0-dev — simulation only.** No elevation, permission grant, privileged service, shell execution, host change, socket, remote API, credential processing or persistent authorization. A successful preview is not permission. Only fixed synthetic inventory is recognized. Do not install as a privileged program.

## Try locally

```sh
cargo test --offline --locked
cargo run --offline --locked -- status
cargo run --offline --locked -- plan restart-service demo-host demo.service
cargo run --offline --locked -- plan diagnose demo-host demo-health --simulate-lockdown
```

Exit 0 = successful informational preview; 2 = invalid CLI; 3 = denied preview. No request output is an authorization token. The lockdown flag simulates policy denial, not a host control.

## Roadmap

1. Offline typed action and risk preview (this checkpoint).
2. Independent threat review, authenticated OS principal binding and immutable action catalog; no live execution until reviewed.
3. Owner-approved native OS administration integration, separately qualified in a disposable environment and only via permitted interfaces.
4. Scoped Identity, Wardveil, GoreeShield and Mesh integration; CLI/API/MCP qualification; GoreeCloud UI approval experience.
5. Recovery, revocation, audit privacy, independent review and release gates.

See [security boundary](SECURITY.md), [design and acceptance](docs/design.md). Existing OS access control and connector safeguards remain authoritative. Elevate must never be used to work around a blocked command or provider policy.

Offline lifecycle model: [review state machine](docs/review-lifecycle.md). Not a credential or live approval workflow.

## License

GoreeCloud-owned source is covered by the [Apache License 2.0](LICENSE). Existing third-party terms and notices remain applicable. This license does not grant runtime privileges or authorization to execute administrative actions.
