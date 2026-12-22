<picture>
  <source media="(prefers-color-scheme: dark)" srcset="https://notbs.org/brand/horizontal-dark.svg">
  <img src="https://notbs.org/brand/horizontal-light.svg" alt="Not Another Business System" width="420">
</picture>

# Not Another Business System SDK

Shared Rust libraries for building and extending the [Not Another Business System](https://github.com/notbs-org/core) services.

The [crates](crates/) cover identity, messaging, notifications, HTTP, service startup,
object storage, exact values, business letters and an MCP server adapter. Service clients and business rules
live with the [owning services](https://github.com/notbs-org/core/tree/main/services).

See the [wire schemas](contracts/schemas/), [examples](contracts/examples/) and
[project architecture](https://github.com/notbs-org/core/blob/main/docs/architecture.md).

## Use

Services depend on the SDK by Git revision:

```toml
nabs-messaging = { git = "https://github.com/notbs-org/sdk", rev = "<commit>" }
```

To update, change the revision for all SDK crates in the backend `Cargo.toml` together and run
`cargo update -p <crate>` so `Cargo.lock` follows.

## Develop

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo doc --workspace --no-deps --locked
```

See [checks](AGENTS.md#checks) and the [broker integration examples](tests/integration/).
Licensed under [Apache-2.0](LICENSE).
