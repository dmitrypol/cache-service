mod support;

use cache_service::clean_garbage_at;
use chrono::{TimeDelta, Utc};
use serde_json::{Value, json};

use support::{create_body, run_job, with_test_app};

#[tokio::test]
async fn create_then_read_public_and_internal_views() {
    with_test_app(|http, ctx| async move {
        let mut input = create_body();
        input["cluster_mode"] = json!("nonsharded");
        input["node_memory_in_gbs"] = json!(2);
        input.as_object_mut().unwrap().remove("shard_count");
        let created = http.post("/api/clusters").json(&input).await;
        created.assert_status(axum::http::StatusCode::CREATED);
        let cluster = created.json::<Value>();
        let id = cluster["cluster_id"].as_str().unwrap();
        assert_eq!(cluster["lifecycle_state"], "CREATING");
        assert!(cluster.get("lifecycle_details").is_none());
        assert_eq!(cluster["cluster_mode"], "nonsharded");
        assert_eq!(cluster["node_memory_in_gbs"], 2);
        assert_eq!(cluster["shard_count"], 0);

        let summaries = http.get("/internal-api/clusters").await;
        summaries.assert_status_ok();
        let mut expected_summary = cluster.clone();
        for field in ["lifecycle_details", "time_created", "time_updated"] {
            expected_summary.as_object_mut().unwrap().remove(field);
        }
        assert_eq!(summaries.json::<Value>(), json!([expected_summary]));
        let full = http.get(&format!("/internal-api/clusters/{id}")).await;
        full.assert_status_ok();
        assert_eq!(full.json::<Value>(), cluster);

        run_job(&ctx, "CreateCluster", id).await;
        let active = http.get(&format!("/api/clusters/{id}")).await;
        active.assert_status_ok();
        assert_eq!(active.json::<Value>()["lifecycle_state"], "ACTIVE");
    })
    .await;
}

#[tokio::test]
async fn invalid_input_does_not_save_or_queue() {
    with_test_app(|http, ctx| async move {
        let mut bad = create_body();
        bad["shard_count"] = json!(4);
        http.post("/api/clusters")
            .json(&bad)
            .await
            .assert_status_bad_request();
        for memory in [json!(1), json!(501), json!(16.5)] {
            let mut input = create_body();
            input["node_memory_in_gbs"] = memory;
            http.post("/api/clusters")
                .json(&input)
                .await
                .assert_status_bad_request();
        }
        let list = http.get("/api/clusters").await;
        assert_eq!(list.json::<Value>(), json!([]));
        let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sqlt_loco_queue")
            .fetch_one(ctx.db.get_sqlite_connection_pool())
            .await
            .unwrap();
        assert_eq!(count, 0);
    })
    .await;
}

#[tokio::test]
async fn patch_validates_settings_and_writes_only_supplied_columns() {
    with_test_app(|http, ctx| async move {
        let created = http.post("/api/clusters").json(&create_body()).await;
        created.assert_status(axum::http::StatusCode::CREATED);
        let cluster = created.json::<Value>();
        let id = cluster["cluster_id"].as_str().unwrap();
        run_job(&ctx, "CreateCluster", id).await;
        let path = format!("/api/clusters/{id}");

        for invalid in [
            json!({"node_memory_in_gbs": 501}),
            json!({"node_count": 6}),
            json!({"shard_count": 4}),
        ] {
            http.patch(&path)
                .json(&invalid)
                .await
                .assert_status_bad_request();
        }

        sqlx::query(
            "CREATE TRIGGER reject_omitted_settings
             BEFORE UPDATE OF software_version, cluster_mode, node_memory_in_gbs,
                 node_count, shard_count ON clusters BEGIN
                 SELECT RAISE(ABORT, 'PATCH wrote an omitted setting');
             END",
        )
        .execute(ctx.db.get_sqlite_connection_pool())
        .await
        .unwrap();

        let update = http
            .patch(&path)
            .json(&json!({"display_name": "renamed", "node_count": 2}))
            .await;
        update.assert_status_ok();
        assert_eq!(update.json::<Value>()["display_name"], "renamed");
    })
    .await;
}

#[tokio::test]
async fn patch_without_changes_skips_database_write_and_job() {
    with_test_app(|http, ctx| async move {
        let body = create_body();
        let created = http.post("/api/clusters").json(&body).await.json::<Value>();
        let id = created["cluster_id"].as_str().unwrap();
        run_job(&ctx, "CreateCluster", id).await;
        let path = format!("/api/clusters/{id}");
        let previous = http.get(&path).await.json::<Value>();
        let db = ctx.db.get_sqlite_connection_pool();
        sqlx::query(
            "CREATE TRIGGER reject_noop_write BEFORE UPDATE ON clusters BEGIN
                 SELECT RAISE(ABORT, 'unchanged PATCH wrote a row');
             END",
        )
        .execute(db)
        .await
        .unwrap();

        for patch in [json!({}), body] {
            let response = http.patch(&path).json(&patch).await;
            response.assert_status_ok();
            assert_eq!(response.json::<Value>(), previous);
        }
        let jobs: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM sqlt_loco_queue WHERE name = ?")
            .bind("UpdateCluster")
            .fetch_one(db)
            .await
            .unwrap();
        assert_eq!(jobs, 0);
    })
    .await;
}

#[tokio::test]
async fn delete_during_update_returns_current_state() {
    with_test_app(|http, ctx| async move {
        let created = http
            .post("/api/clusters")
            .json(&create_body())
            .await
            .json::<Value>();
        let id = created["cluster_id"].as_str().unwrap();
        run_job(&ctx, "CreateCluster", id).await;
        let path = format!("/api/clusters/{id}");
        http.patch(&path)
            .json(&json!({"node_memory_in_gbs": 16.5}))
            .await
            .assert_status_bad_request();
        let update = http
            .patch(&path)
            .json(&json!({"display_name":"renamed", "node_memory_in_gbs": 500}))
            .await;
        update.assert_status_ok();
        assert_eq!(update.json::<Value>()["display_name"], "renamed");
        assert_eq!(update.json::<Value>()["node_memory_in_gbs"], 500);
        let conflict = http.delete(&path).await;
        conflict.assert_status(axum::http::StatusCode::CONFLICT);
        assert_eq!(conflict.json::<Value>()["lifecycle_state"], "UPDATING");
        run_job(&ctx, "UpdateCluster", id).await;
        assert_eq!(
            http.get(&path).await.json::<Value>()["lifecycle_state"],
            "ACTIVE"
        );
    })
    .await;
}

#[tokio::test]
async fn deleted_cluster_is_visible_until_strict_cutoff() {
    with_test_app(|http, ctx| async move {
        let created = http
            .post("/api/clusters")
            .json(&create_body())
            .await
            .json::<Value>();
        let id = created["cluster_id"].as_str().unwrap();
        let path = format!("/api/clusters/{id}");
        run_job(&ctx, "CreateCluster", id).await;
        http.delete(&path)
            .await
            .assert_status(axum::http::StatusCode::NO_CONTENT);
        assert_eq!(
            http.get(&path).await.json::<Value>()["lifecycle_state"],
            "DELETING"
        );
        run_job(&ctx, "DeleteCluster", id).await;
        let deleted = http.get(&path).await.json::<Value>();
        assert_eq!(deleted["lifecycle_state"], "DELETED");
        assert_eq!(
            http.get("/api/clusters").await.json::<Value>()[0]["lifecycle_state"],
            "DELETED"
        );
        let boundary = deleted["time_updated"]
            .as_str()
            .unwrap()
            .parse::<chrono::DateTime<Utc>>()
            .unwrap()
            + TimeDelta::seconds(300);
        assert_eq!(clean_garbage_at(&ctx, boundary).await.unwrap(), 0);
        assert_eq!(
            clean_garbage_at(&ctx, boundary + TimeDelta::seconds(1))
                .await
                .unwrap(),
            1
        );
        http.get(&path).await.assert_status_not_found();
        assert_eq!(http.get("/api/clusters").await.json::<Value>(), json!([]));
    })
    .await;
}
