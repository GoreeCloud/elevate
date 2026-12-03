# Offline review lifecycle model

This is a testable state machine, not a privileged-access broker. It does not authenticate callers, authorize work, mint tokens, operate on real targets, run commands, store audit records or communicate with any host. Ticks are synthetic and unrelated to wall-clock time. Reviewed is a demonstration state, never a permission. Recovery is deliberately excluded.

Transitions: pending -> reviewed -> closed; pending/reviewed -> revoked or expired. Terminal states cannot reopen. Expiration is exclusive at the deadline; the duration is bounded to 1–10 fixture ticks. Reversed clock and overflow fail closed. Audit events are fixed enum values in memory, not production audit evidence; no caller input is recorded. No live OS adapter, installation or service is included.

Future production design requires owner-directed enrollment through a supported native OS interface, independent authorization and identity validation, threat review, protected operation-specific policies, independent approval, replay prevention, audit privacy, recovery and separate disposable-environment qualification. Existing connector restrictions remain binding; do not introduce indirect privileged execution to circumvent them.
