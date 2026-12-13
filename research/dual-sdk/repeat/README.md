# Additional private node run

Use the [node replay instructions](../../authoring-v16/signed/) with
`research/dual-sdk/repeat/replay.sh` and the [new compiler](compiler.rev).
The same pinned upstream Lock, IMC currency, native order and translated
order digests are required. This deployment supplies the alternate
mixed-order fill and settlement checked in the [SDK study](../).
The node binary, all signed bytes and refusal controls are in the
three JSON receipts. The replay checks the hashes and reruns all six
receipt and VM ledger tests. Use `--fresh` to start a separate trial.
