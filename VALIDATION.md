# Validation

The fixtures in `tests/fixtures/` are synthetic JSON scenarios constructed from the save format and the rule catalog. They contain no player data from a real save. The owl fixture has a zero-filled photo buffer solely to exercise the snapshot schema.

| Fixture | Expected snapshot | Pieces | Boss containers | Health |
| --- | --- | ---: | ---: | ---: |
| `owl.json` | Owl save | 33/52 | 4/4 | 15 + 1/4 |
| `new-cycle.json` and its identical backup | New cycle | 44/52 | 4/4 | 18 |

The tests cover individual reward flags, missing and invalid data, snapshot conflicts, CLI output, localized requirements, and independent health reconciliation. These synthetic cases exercise the detector. They do not establish real-world Switch hardware compatibility or prove that every in-game transition has been observed.

Run the Rust tests from the repository root:

    cargo test --locked
    cargo test --manifest-path switch/Cargo.toml --locked

See the [build guide](switch/README.md) for the host storage test, and the audited [health rules](HEART_RULES.md) and [progress rules](PROGRESS_RULES.md) for game-source references.
