use std::env;
use std::path::Path;
use std::time::Duration;

use duct::cmd;
use indoc::formatdoc;
use opcua_line_gateway_config::{TlsConfig, TraceabilityDatabaseConfig};
use serde_json::Value;

/// Initialize the database, i.e. creates a database (a.k.a. schema) according
/// to the test name.
///
/// Return the database configuration and password.
pub fn init_database() -> TraceabilityDatabaseConfig {
    let test_name = env::var("NEXTEST_TEST_NAME")
        .expect("NEXTEST_TEST_NAME environment variable should be set");
    let database = format!("traceability_it_{test_name}");

    let https_port = env::var("CLICKHOUSE_TEST_HTTPS_PORT")
        .expect("CLICKHOUSE_TEST_HTTPS_PORT should be set by the Nextest task");
    let tcp_port = env::var("CLICKHOUSE_TEST_TCP_PORT")
        .expect("CLICKHOUSE_TEST_TCP_PORT should be set by the Nextest task");

    let recreate_db_cmd = cmd!(
        "clickhouse",
        "client",
        "--host",
        "127.0.0.1",
        "--port",
        &tcp_port,
        "--query",
        format!("DROP DATABASE IF EXISTS {database}; CREATE DATABASE {database}")
    );
    recreate_db_cmd
        .run()
        .expect("recreating the traceability database should not fail");

    let migrate_cmd = cmd!(
        "migrate",
        "-path",
        concat!(env!("CARGO_MANIFEST_DIR"), "/migrations"),
        "-database",
        format!("clickhouse://127.0.0.1:{tcp_port}?username=default&database={database}"),
        "up"
    );
    migrate_cmd
        .run()
        .expect("applying traceability migrations should not fail");

    // Create a user and assign him to the traceability role.
    let user = format!("test_{test_name}");
    let query = formatdoc! {"
        CREATE USER OR REPLACE {user}
            IDENTIFIED WITH ssl_certificate SAN 'DNS:test-client';
        GRANT traceability_gateway TO {user};
    "};
    let user_create_cmd = cmd!(
        "clickhouse",
        "client",
        "--host",
        "127.0.0.1",
        "--port",
        &tcp_port,
        "--query",
        query
    );
    user_create_cmd
        .run()
        .expect("executing user creation query should not fail");

    let pki = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/pki");

    TraceabilityDatabaseConfig {
        url: format!("https://127.0.0.1:{https_port}").parse().unwrap(),
        user,
        default_database: database,
        part_sheets_drain_period: Duration::from_millis(100),
        general_part_sheet_table: "part_sheet_general".into(),
        operation_part_sheet_table: "part_sheet_operation".into(),
        tls: Some(TlsConfig {
            ca_file: pki.join("ca_cert.pem"),
            cert_file: pki.join("client_cert.pem"),
            key_file: pki.join("client_key.pem"),
        }),
    }
}

/// Wait for the part sheets of the given part to have been archived in the given
/// table, and return them as JSON objects (`machine_id`, `mailbox` and `data` columns).
pub async fn wait_archived_part_sheets(
    db_config: &TraceabilityDatabaseConfig,
    table: &str,
    part_id: &str,
) -> Vec<Value> {
    let database = &db_config.default_database;
    let query = formatdoc! {"
        SELECT machine_id, mailbox, data FROM {database}.{table}
        WHERE part_id = {{part_id: String}}
        ORDER BY saved_at
        FORMAT JSONEachRow
    "};

    let tcp_port = env::var("CLICKHOUSE_TEST_TCP_PORT")
        .expect("CLICKHOUSE_TEST_TCP_PORT should be set by the Nextest task");

    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let query_cmd = cmd!(
                "clickhouse",
                "client",
                "--host",
                "127.0.0.1",
                "--port",
                &tcp_port,
                format!("--param_part_id={part_id}"),
                "--query",
                &query
            );
            let output = query_cmd
                .read()
                .expect("querying the archived part sheets should not fail");
            let rows = output
                .lines()
                .map(|line| serde_json::from_str(line).expect("rows should be valid JSON"))
                .collect::<Vec<Value>>();
            if !rows.is_empty() {
                return rows;
            }
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
    })
    .await
    .unwrap_or_else(|_| panic!("part sheets of part {part_id} should be archived in {table}"))
}
