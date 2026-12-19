mod support;

use axum::http::header;
use serde_json::{Value, json};

use support::{create_body, run_job, with_test_app};

const CLUSTERS: &str = "/console/clusters";

#[tokio::test]
async fn console_home_links_to_the_correct_resource_list() {
    with_test_app(|http, _| async move {
        for (home, list, operator) in [
            ("/console", CLUSTERS, false),
            ("/internal-console", "/internal-console/clusters", true),
        ] {
            let response = http.get(home).await;
            response.assert_status_ok();
            let html = response.text().replace("&#x2F;", "/");
            assert!(html.contains(&format!("href=\"{list}\"")));
            assert_eq!(html.contains("<body class=\"operator-theme\">"), operator);
        }
    })
    .await;
}

#[tokio::test]
async fn cluster_console_creates_reads_updates_and_deletes() {
    with_test_app(|http, ctx| async move {
        assert!(http.get(CLUSTERS).await.text().contains("No clusters yet."));
        let new_page = http.get(&format!("{CLUSTERS}/new")).await;
        new_page.assert_status_ok();
        assert!(new_page.text().contains("Create cluster"));
        assert!(
            new_page
                .text()
                .replace("&#x2F;", "/")
                .contains(&format!("action=\"{CLUSTERS}\""))
        );

        let mut body = create_body();
        body["display_name"] = json!("console <cluster>");
        let created = http.post(CLUSTERS).form(&body).await;
        created.assert_status_see_other();
        let location = created.header(header::LOCATION);
        let path = location.to_str().unwrap();
        let id = path.rsplit('/').next().unwrap();
        run_job(&ctx, "CreateCluster", id).await;

        let detail = http.get(path).await;
        detail.assert_status_ok();
        assert!(detail.text().contains("console &lt;cluster&gt;"));
        let edit_path = format!("{path}/edit");
        let edit = http.get(&edit_path).await;
        edit.assert_status_ok();
        assert!(edit.text().contains("Save changes"));
        assert!(
            edit.text()
                .replace("&#x2F;", "/")
                .contains(&format!("action=\"{edit_path}\""))
        );
        let invalid = http.post(&edit_path).form(&json!({"node_count": 6})).await;
        invalid.assert_status_bad_request();
        assert!(invalid.text().contains("console-nav"));
        http.post(&edit_path)
            .form(&json!({"node_count": 4}))
            .await
            .assert_status_see_other();
        run_job(&ctx, "UpdateCluster", id).await;
        let json = http
            .get(&format!("/api/clusters/{id}"))
            .await
            .json::<Value>();
        assert_eq!(json["node_count"], 4);

        let delete_path = format!("{path}/delete");
        let detail = http.get(&path).await.text();
        assert!(detail.contains("Delete cluster"));
        assert!(detail.contains(&format!("method=\"post\" action=\"{delete_path}\"")));
        http.get(&delete_path)
            .await
            .assert_status(axum::http::StatusCode::METHOD_NOT_ALLOWED);
        http.post(&delete_path)
            .add_header("sec-fetch-site", "cross-site")
            .await
            .assert_status_forbidden();
        http.post(&delete_path).await.assert_status_see_other();
        run_job(&ctx, "DeleteCluster", id).await;
        assert!(http.get(path).await.text().contains("DELETED"));
    })
    .await;
}

#[tokio::test]
async fn operator_console_reuses_cluster_pages() {
    with_test_app(|http, ctx| async move {
        let created = http.post(CLUSTERS).form(&create_body()).await;
        created.assert_status_see_other();
        let location = created.header(header::LOCATION);
        let id = location.to_str().unwrap().rsplit('/').next().unwrap();
        run_job(&ctx, "CreateCluster", id).await;

        let list_path = "/internal-console/clusters";
        let detail_path = format!("{list_path}/{id}");
        let list = http.get(list_path).await;
        list.assert_status_ok();
        assert!(list.text().replace("&#x2F;", "/").contains(&detail_path));
        assert!(!list.text().contains("Create cluster"));

        let detail = http.get(&detail_path).await;
        detail.assert_status_ok();
        assert!(detail.text().contains("sessions"));
        assert!(!detail.text().contains(">Edit</a>"));
        assert!(!detail.text().contains("Delete cluster"));
        let action = format!("{detail_path}/change-lifecycle-state");
        let html = detail.text().replace("&#x2F;", "/");
        assert!(html.contains(&format!("action=\"{action}\"")));
        assert!(html.contains("<option value=\"UPDATING\">"));
        assert!(!html.contains("<option value=\"FAILED\">"));

        let change = json!({"lifecycle_state": "UPDATING"});
        let public = http.get(&format!("{CLUSTERS}/{id}")).await;
        public.assert_status_ok();
        assert!(!public.text().contains("Change lifecycle state"));
        http.post(&format!("{CLUSTERS}/{id}/change-lifecycle-state"))
            .form(&change)
            .await;
        http.post(&action)
            .add_header("sec-fetch-site", "cross-site")
            .form(&change)
            .await
            .assert_status_forbidden();
        http.post(&action)
            .form(&json!({"lifecycle_state": "DELETED"}))
            .await
            .assert_status(axum::http::StatusCode::CONFLICT);
        let api_path = format!("/internal-api/clusters/{id}");
        let cluster = http.get(&api_path).await.json::<Value>();
        assert_eq!(cluster["lifecycle_state"], "ACTIVE");

        let changed = http.post(&action).form(&change).await;
        changed.assert_status_see_other();
        changed.assert_header(header::LOCATION, &detail_path);
        let cluster = http.get(&api_path).await.json::<Value>();
        assert_eq!(cluster["lifecycle_state"], "UPDATING");

        http.post(list_path)
            .await
            .assert_status(axum::http::StatusCode::METHOD_NOT_ALLOWED);
    })
    .await;
}
