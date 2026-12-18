# Cluster API

For the Rust cache control plane, we recommend the singular MVC controller name
`ClusterController` and the plural collection path `/api/clusters`.
Get, Update and Delete require `clusterId` in the path.

## Routes

The routes are confirmed. Request bodies, response views and status codes are proposed.

| Operation | Method | Path | Body | Success |
| --- | --- | --- | --- | --- |
| Create | POST | /api/clusters | Create request | 201 `Cluster` |
| Get | GET | /api/clusters/{clusterId} | None | 200 `Cluster` |
| Update | PATCH | /api/clusters/{clusterId} | Partial update | 200 `Cluster` |
| Delete | DELETE | /api/clusters/{clusterId} | None | 204 No Content |
| List | GET | /api/clusters | None | 200 `ClusterSummary[]` |

## Proposed requests and responses

Before saving, the service applies the [field access and validation rules](../core/cluster.md)
to the POST body or, for PATCH, to the cluster after merging the changes with its stored values.

The shared [lifecycle state machine](../core/cluster.md#cluster-lifecycle-state-machine)
governs Create, Update and Delete. The API enqueues the [background job](../worker/cluster.md)
only after saving the cluster and returns success after enqueueing.
Clients can poll `GET /api/clusters/{clusterId}` for progress.

### POST /api/clusters

This example creates three shards with two nodes each, for six nodes in total.

```json
{
  "displayName": "cluster1",
  "softwareVersion": "Valkey 8.1",
  "nodeMemoryInGBs": 16,
  "clusterMode": "sharded",
  "nodeCount": 2,
  "shardCount": 3
}
```

The service returns 201 with the full `Cluster` view.

```json
{
  "clusterId": "cl_42",
  "lifecycleState": "CREATING",
  "lifecycleDetails": "Provisioning cluster nodes.",
  "timeCreated": "2026-12-18T14:30:00Z",
  "timeUpdated": "2026-12-18T14:30:00Z",
  "displayName": "cluster1",
  "softwareVersion": "Valkey 8.1",
  "nodeMemoryInGBs": 16,
  "clusterMode": "sharded",
  "nodeCount": 2,
  "shardCount": 3
}
```

### PATCH /api/clusters/{clusterId}

Once the example cluster is active, a client can rename it. Omitted fields retain their values.
For example,
`{"displayName": "cluster1-v2"}` keeps the existing `shardCount` of 3.

Once the API saves this rename, Get and List both show `cluster1-v2` with `UPDATING` while the
update is pending.

If the requested `clusterMode` differs from the stored mode, the service returns HTTP 400 with
`clusterMode cannot be changed after creation.` The service rejects the entire request.
For example, sending `{"clusterMode": "non-sharded", "displayName": "cluster1-v2"}` to the
sharded cluster above leaves both its mode and its name unchanged.

### GET /api/clusters

List returns HTTP 200 with an array of [ClusterSummary](../core/cluster.md#clustersummary)
objects, or `[]` when empty. The following response shows the cluster from the Create example.

```json
[
  {
    "clusterId": "cl_42",
    "displayName": "cluster1",
    "lifecycleState": "CREATING",
    "softwareVersion": "Valkey 8.1",
    "clusterMode": "sharded",
    "nodeCount": 2,
    "shardCount": 3,
    "nodeMemoryInGBs": 16
  }
]
```

### Get, Update and Delete responses

Use `GET /api/clusters/{clusterId}` to retrieve full details for a specific cluster.
Get and Update return HTTP 200 with the full `Cluster` view shown in the Create response (HTTP 201).
Delete returns HTTP 204 with no response body.

### Errors

Get, Update and Delete return 404 for an unknown `clusterId`.

Update and Delete return HTTP 409 Conflict when an existing cluster is in any state other
than `ACTIVE`. The response includes the current `lifecycleState`. For example, a Delete
request during an update returns the following body.

```json
{
  "message": "Cannot delete the cluster while an update is in progress.",
  "lifecycleState": "UPDATING"
}
```

Invalid input returns HTTP 400 without saving changes. For example, omitting `shardCount`
from the sharded POST example above returns HTTP 400 with the message
`shardCount is required when clusterMode is "sharded".`
