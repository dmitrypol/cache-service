# Cache service Rust control plane design

The local demo uses one conventional Loco application on one machine. The HTTP server and
background worker run as separate processes. The worker completes jobs by updating resource
lifecycle states in SQLite.

Cluster is the first resource type. Apply the shared conventions and testing guidance in this
document to each new resource type. Each resource’s own specifications define its contract.

- [Cluster model](core/cluster.md) defines the full and summary views, field access and validation.
- [Public Cluster API](api/cluster.md) describes routes, example requests, responses and errors.
- [Internal Cluster API](internal-api/cluster.md) describes operator reads and lifecycle changes.
- [Cluster worker](worker/cluster.md) describes the three job types and when changes become visible.

## Shared decisions

Express all application time intervals and durations in seconds, including in configuration
and documentation.

Use Loco’s Rails-like conventions and generators for controllers, models, migrations and workers.
Loco runs HTTP handlers on Axum and Tokio. Its built-in queue keeps the demo simple by handling
job storage and dispatch without a separate queue service.

Use SQLite for application data and Loco migrations for resource tables such as `clusters`.
Configure both processes to use the same local SQLite file for application data and Loco’s
queue. The path is configurable so disposable runs can use a temporary file.

Use Loco’s [SQLite queue backend](https://loco.rs/docs/how-to/choose-queue-backend/) with
`workers.mode: BackgroundQueue` and `queue.kind: Sqlite`.
Follow Loco’s [background worker conventions](https://loco.rs/docs/how-to/add-worker/).

Implement Loco’s `BackgroundWorker` trait for each job. `App::connect_workers` calls
`workers::register`, the single list of jobs registered with Loco.
After saving the resource, controllers call the job’s typed `perform_later` method directly.
The app checks for a missing queue provider at startup in `BackgroundQueue` mode.

## Model validation

Each resource defines its own input rules using the standalone `validator` crate.
On create and update, the model explicitly calls `validate()` on the proposed resource
before saving it or enqueueing work. For partial updates, merge the supplied changes with
the stored configuration first, then validate the complete result. Write only settings whose
values changed, along with any service-managed lifecycle changes. If no settings change, return
the current resource without writing or enqueueing work.

## Lifecycle transition validation

Both APIs and the worker use the same `rust-fsm` rules. Reject any transition missing from
the resource’s state machine. Check input separately. See the
[Cluster state machine](core/cluster.md#cluster-lifecycle-state-machine) for an example.

Public updates can start only from `ACTIVE`. In one conditional write, the model saves the validated
settings and sets `UPDATING` only if the stored state is still `ACTIVE`. The API enqueues work
only after that write succeeds. Subsequent requests must satisfy the rules for the new state.
A rejected transition or failed state check saves no changes and queues no work.

## Application layout

These roles share one Loco application and require no separate Cargo crates.
Keep public and internal controllers thin and in separate modules. Both call the same
resource model methods and use views to build JSON responses. Group each resource’s controllers
and shared HTTP code under `src/controllers/<resource>/`. For example, Cluster keeps its
public and internal handlers, read helpers and error mapping under `src/controllers/cluster/`.

Order resource operations in controller and model source as List, Read, Create, Update, Delete.
The model’s `get` method is the Read operation. Place resource-specific actions after those
operations.

Register each route group once in the application router. Mount public routes under `/api`
and internal routes under `/internal-api`. Controllers define resource paths relative to
their group prefix. No base controller is needed.

| Role | Location | Responsibility |
| --- | --- | --- |
| Public API | `src/controllers/` | Handle client requests and enqueue work |
| Internal API | `src/controllers/` | Handle operator requests |
| Core | `src/models/` | Apply resource rules and persist changes |
| Views | `src/views/` | Define full and summary JSON response types and map models to them |
| Worker | `src/workers/` | Complete background jobs and record lifecycle changes |

Use `serde` and `serde_json` for API JSON. Derive `Deserialize` for request types and
`Serialize` for response views. Use snake_case for request, response, and job argument fields.
Preserve the enum values defined in the API specifications.
Public and internal controllers share these types wherever their contracts match.

Within `src/models/`, keep generated SeaORM mappings separate from hand-written resource rules.
As a resource model grows, use focused submodules within that resource’s model module.

- `validation` checks proposed settings using the [model validation policy](#model-validation).
- `lifecycle` uses `rust-fsm` to enforce [allowed transitions](#lifecycle-transition-validation).

## Console and API separation

Keep JSON endpoints in each resource’s `public.rs` and `internal.rs`. Put browser pages and
form handlers in the resource’s `console.rs`. Both interfaces call the same resource operations
for reads, validation, persistence, and job enqueueing.

| Audience | JSON API prefix | Console home |
| --- | --- | --- |
| Public | `/api` | [Public console](http://localhost:5150/console) |
| Operator | `/internal-api` | [Operator console](http://localhost:5150/internal-console) |

For a resource such as Backups, add its routes to the appropriate groups in
[`src/controllers/mod.rs`](../../src/controllers/mod.rs). Reuse the console mount, Tera renderer,
and HTML error handling in [`src/controllers/console.rs`](../../src/controllers/console.rs).
Put resource templates under `assets/views/<resource>/`, extend the shared console layout, and add
a link for each supported audience to the [landing page](../../assets/views/console_home.html).

The operator cluster detail page offers the next states allowed by the model. Submitting the form
uses the same lifecycle transition operation as the internal JSON API.

## Swagger

Use `utoipa` to generate two OpenAPI documents from endpoint annotations and shared request
and response DTOs. Keep each resource’s public and internal annotations in its own OpenAPI
module, such as `src/openapi/cluster.rs`. The top-level module assembles the two documents.
In Loco’s `after_routes` hook, mount two `utoipa-swagger-ui` instances on
the same Axum server. Each UI loads only its own document, and **Try it out** calls only
the routes in that document.

- Public controllers use [http://localhost:5150/swagger](http://localhost:5150/swagger)
  with `/api-docs/openapi.json`.
- Internal controllers use
  [http://localhost:5150/internal-swagger](http://localhost:5150/internal-swagger)
  with `/api-docs/internal-openapi.json`. Include only routes under `/internal-api`, such as
  the [internal Cluster routes](internal-api/cluster.md#routes).

Document each resource’s operations with request and response examples and errors. For the five
[public Cluster operations](api/cluster.md#routes), Create, Get and Update return the full
`Cluster`. List returns [`ClusterSummary[]`](core/cluster.md#clustersummary). Delete returns
HTTP 204 with no body.

To verify the Cluster integration, use **Try it out** in each UI.

1. In `/swagger`, submit the Create example. Expect HTTP 201, then use the returned
   `cluster_id` in Get.
   Confirm HTTP 200 and the same cluster ID.
2. Repeat the sharded Create request without `shard_count`. Expect HTTP 400.
3. In `/internal-swagger`, run List and Get. Confirm both use the `/internal-api` prefix.

## Operator tooling

Mount separate internal controllers under `/internal-api`. Each resource exposes List, Get
and one operator-only mutation, `changeLifecycleState`. The action accepts only a target
state and synchronously saves any transition allowed from the current state by the shared
model. It leaves configuration unchanged and enqueues no background jobs.
See the [internal Cluster API](internal-api/cluster.md).

In development only, mount the SQLite backend of
[`axum-sql-viewer`](https://docs.rs/crate/axum-sql-viewer/latest/source/README.md)
in the existing Loco/Axum app. Restrict access to localhost and serve the viewer at
[http://localhost:5150/sql-viewer](http://localhost:5150/sql-viewer), separate from Swagger UI.

Use a dedicated read-only SQLx connection to the application’s SQLite database so operators
can inspect tables, including job statuses in Loco’s `sqlt_loco_queue`.

## Garbage collection

Use [Loco’s scheduler](https://loco.rs/docs/how-to/schedule-jobs/) to run one cleanup task
every 300 seconds for all supported soft-deleted resource types.

The proposed application setting `settings.garbage_collection.retention_seconds` belongs
in Loco’s per-environment YAML `settings` map. The application defines this custom key.
For the demo, use the following in `config/development.yaml`.

```yaml
settings:
  garbage_collection:
    retention_seconds: 300
```

The model sets `DELETED` and `time_updated` in one atomic write when deletion completes.
The record stays read-only until purge so the timestamp remains stable.

Each sweep subtracts the configured retention in seconds from the sweep time to get the cutoff.
It permanently deletes only SQLite rows still in `DELETED` with `time_updated < cutoff`.
With the demo setting, a record deleted exactly 300 seconds ago remains until the next sweep.
Repeated sweeps are safe.
Failed and in-progress resources remain untouched.

Get and List show resources in `DELETING` and `DELETED` until a sweep removes them.
After removal, Get returns HTTP 404 and List omits the resource.

## Testing

Demo test coverage consists of integration tests in `tests/`. Unit tests are outside the demo scope.
Use an isolated temporary SQLite database per test.
Use [Loco’s request-test helpers](https://loco.rs/docs/how-to/request-tests/) for HTTP.
Run workers and cleanup explicitly with controlled timestamps to avoid real delays.
For each resource, test its API contract, validation and lifecycle, including any background
work and cleanup it supports.

Limit internal API integration tests to List and Get. Where supported, use the public Create
operation to prepare records for these tests.

### Initial Cluster acceptance scenarios

- Public Create returns HTTP 201 with `CREATING`. Run the job and verify Get shows `ACTIVE`.
- Invalid model input returns HTTP 400 without saving changes or enqueueing work.
- A public Delete during an update returns HTTP 409 with `lifecycle_state` set to `UPDATING`.
- Create a cluster with `POST /api/clusters`. Use the returned `cluster_id` to verify that
  internal List includes its `ClusterSummary` and internal Get returns the full `Cluster`.
- Get and List show `DELETING` and `DELETED` clusters. Sweep at a fixed time and verify that
  a deleted row exactly at the retention cutoff survives. An older deleted row is purged,
  so Get returns HTTP 404 and List omits it.

## Demo scope

For asynchronous operations, the API saves the resource and then enqueues the job in a separate
step. If the save succeeds but enqueueing fails, special reporting and recovery are out of scope
for the local demo.

Work Request resources and endpoints are out of scope for the demo. Clients poll the resource to
check progress. For Cluster, use `GET /api/clusters/{cluster_id}` and check `lifecycle_state`.
Keep finished Loco jobs in SQLite for operator inspection with automatic job cleanup disabled.
Garbage collection purges only deleted resources.
