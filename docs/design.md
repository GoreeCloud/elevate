# Architecture and acceptance

The current binary parses fixed operations and exact synthetic inventory, and outputs a review classification, not a grant. No persistence; no executable instruction, token, approval, identity claim or permission changes. The pure evaluator and CLI are separable. Explicit lockdown simulation takes precedence.

## Threat model
- Unknown actions, mismatched target or host, argument injection and spoofed approval flags: deny or reject.
- Untrusted input: do not echo values, execute strings, accept arbitrary policy or claim an identity.
- Confused deputy, credential misuse, approval replay, race conditions, policy tampering and log exposure: live implementation is out of scope until separately addressed.
- Remote connector restrictions: remain enforced; do not route around them.

## Integration boundaries
Identity owns authentication and authorization; Wardveil cybersecurity and threat review; GoreeShield consent, retention and privacy; Mesh scoped interoperability; GoreeCloud UI applicable interface tokens. Existing platform implementations must be verified before integration. No claim that any currently authorizes Elevate.

## Future release gates
Owner-approved isolated test host; native OS authorization review; no unrestricted administrative interface; authenticated peer identity; exact immutable request binding; expiry and revocation; replay and concurrency tests; privacy-minimized audit; recovery and failure tests; independent review; owner acceptance; verified signed release. No production install until the applicable gates pass.
