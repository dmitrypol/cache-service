# cache-service
Rust CP system for a cache service

## Local prototype

See the [design and API contracts](docs/design/README.md).

Build the application and run the integration tests from the checkout root.

```sh
cargo fmt --all --check
cargo test --locked
cargo build --locked
```

Run the server, the worker, and the cleanup scheduler in separate terminals from the checkout
root. Start the server first so the initial database migration completes before the worker starts.

```sh
cargo run --locked -- start
cargo run --locked -- start --worker
cargo run --locked -- scheduler
```

All three processes use `data/cache-service.sqlite` by default. Set `CACHE_DATABASE_URL` to the
same SQLite URL for each process to use a different file. The worker completes jobs in SQLite.

- [Console](http://localhost:5150/console)
- [Operator console](http://localhost:5150/internal-console)
- [Public Swagger](http://localhost:5150/swagger)
- [Internal Swagger](http://localhost:5150/internal-swagger)
- [Read-only SQLite viewer](http://localhost:5150/sql-viewer)

### Demo seed data

After starting the server and worker, run this from the project root. It uses `curl` and `jq`.

```sh
bash scripts/seed_data.sh
```

The script creates five sharded and five nonsharded demo clusters through the public API.
The worker brings them to `ACTIVE`. Reruns skip names already present, including soft-deleted
rows that are still visible. For a different local server port, pass `--port`.
