# ClickHouse

The gateway queues part sheets in redb and archives them in ClickHouse.
For a first deployment, follow [Server setup](#server-setup) through
[Verification](#verification) before starting the service. For a workstation,
start with [Local development](#local-development).

## Storage and access

Each Save adds to the history. The [general table](../migrations/000001_create_part_sheet_general.up.sql)
groups rows by line, part and save time for genealogy queries. Its JSON
column declares the common fields. The [operation table](../migrations/000002_create_part_sheet_operation.up.sql)
groups rows by machine, save time and part. Its JSON payload varies by
machine. Neither table expires rows automatically.

The gateway batches each queue separately and sets `async_insert=0` so
ClickHouse acknowledges the synchronous insert before the gateway removes
the batch from redb. The user's settings profile must allow this setting.
At startup the gateway checks the schema, then tries both inserts even if
the queues are empty. A failure prevents OPC-UA sessions from starting.

| Identity | Purpose |
| --- | --- |
| `traceability_migrate` | Operator account for schema changes |
| `line_gateway` | Application user with the `traceability_gateway` role |
| `traceability_gateway` | Insert into `part_sheet_*` and read `schema_migrations` |
| `traceability_viewer` | Read `part_sheet_*` for [Grafana](grafana.md) |

Migrations create the roles. Administrators create users per environment.
Roles are server-wide, so applying the migrations to several databases on
one server grants the same roles access to all of them.

## Server setup

These examples target one ClickHouse server and the Debian package's
`traceability` database. Enable [SQL access control](https://clickhouse.com/docs/operations/access-rights)
with an `access_control_path` and an administrator with `access_management`.
Keep the native TCP port (9000) and plain HTTP port (8123) on loopback or
restrict them with a firewall. Only the operator uses the native protocol.

Every gateway, including one on the ClickHouse host, requires HTTPS with
[client certificate authentication](https://clickhouse.com/docs/operations/external-authenticators/ssl-x509).
Adapt the TLS section of [server.xml](../clickhouse/server.xml) to the
server's certificate paths. Set `https_port` (for example 8443), trust the
client CA in `caConfig` and use `verificationMode` set to `strict`. This
requires a trusted client certificate on all TLS listeners. The development
file also defines a passwordless administrator and binds to loopback.
Keep those development settings out of production.

## Database and migration account

As an administrator, replace the placeholder with a random password stored
in the operators' secret store. Keep it out of gateway credentials.

```sql
CREATE DATABASE IF NOT EXISTS traceability;

CREATE USER traceability_migrate
    IDENTIFIED WITH sha256_password BY '<password>'
    HOST LOCAL DEFAULT DATABASE traceability;

GRANT CREATE TABLE ON traceability.* TO traceability_migrate;
GRANT SELECT, INSERT ON traceability.* TO traceability_migrate
    WITH GRANT OPTION;
GRANT CREATE ROLE ON *.* TO traceability_migrate;
```

The account creates the tables and roles, records migration state and
delegates read and write privileges. Review grants when adding migrations
that need further permissions, such as `ALTER TABLE`.

## Apply migrations

Use a checkout of the release being deployed. Run `mise install` in the
repository root to install [golang-migrate](https://github.com/golang-migrate/migrate)
(`gomigrate` in mise, executable `migrate`). Run the following commands in
a mise-enabled shell. The target database must already exist.

### Existing installations

Before the first run on a manually created database, compare the output
below with the two table definitions linked under [Storage and access](#storage-and-access).

```sql
SHOW CREATE TABLE traceability.part_sheet_general;
SHOW CREATE TABLE traceability.part_sheet_operation;
```

Check column types, JSON paths, materialized expressions, partition and
sorting keys. Resolve differences before recording the baseline. The first
two migrations use `IF NOT EXISTS`, so they preserve existing tables and
data but leave any schema drift in place. A clean version alone cannot
detect such differences.

### Production

Apply pending migrations before deploying the gateway. Coordinate a single
operator per database. The gateway only reads migration state.

Run on the ClickHouse host, or open a tunnel from the operator's machine
and keep it running in a separate terminal:

```sh
ssh -N -L 127.0.0.1:39000:127.0.0.1:9000 clickhouse.example.org
```

Use port 39000 through the tunnel or 9000 on the server. Supply the
URL-encoded password as `MIGRATE_PASSWORD` from the operator's secret store.
Run on a trusted host since the expanded URL appears in process arguments.

```sh
db='clickhouse://127.0.0.1:39000?database=traceability'
db="$db&username=traceability_migrate&password=${MIGRATE_PASSWORD:?}"
migrate -path migrations -database "$db" up
migrate -path migrations -database "$db" version
unset db MIGRATE_PASSWORD
```

A second `up` reports `no change` when current. Use the same database as
`default_database` in the gateway configuration. Each database has its own
`schema_migrations` table.

### Breaking changes

Prefer changes compatible with both gateway versions and any queued rows.
Before removing or retyping a JSON path, changing a sorting key or making
another incompatible change:

1. Pause Save requests on all affected lines. Keep the old gateway running.
2. Check both redb queues as described below.
3. Stop the gateway, back up the data and apply the migrations.
4. Start the compatible gateway and verify the initial drain and OPC-UA sessions.
5. Resume Save requests.

With `RUST_LOG=debug`, wait for `no row to drain` for **both** queues after
the last Save. An insert success alone only confirms one batch. Preserve
the redb file throughout.

## Gateway user

After applying the migrations, configure the gateway in `config.toml`.
Use the HTTPS port and a host name or IP address listed in the server
certificate's subject alternative names (SANs). For a local server,
`https://localhost:8443` works if the certificate covers `localhost`.

```toml
[traceability.database]
url = "https://clickhouse.example.org:8443"
user = "line_gateway"
default_database = "traceability"
part_sheets_drain_period = "10s"
general_part_sheet_table = "part_sheet_general"
operation_part_sheet_table = "part_sheet_operation"
```

### Client certificate

Issue a client certificate whose only subject alternative name (SAN) is a
URI holding the gateway's
[SPIFFE ID](https://spiffe.io/docs/latest/spiffe-about/spiffe-concepts/#spiffe-id),
here `spiffe://corp.example/opcua-line-gateway`. It names the service rather
than its host, and cannot be mistaken for a host name certificate issued by
the same CA. Restrict issuance of that identity to the gateway. Adapt the
SPIFFE ID and source IP to the deployed instance. In ClickHouse, the SAN
value is the `URI:` type followed by the SPIFFE ID, exactly as in the
certificate.

```sql
CREATE USER line_gateway
    IDENTIFIED WITH ssl_certificate SAN 'URI:spiffe://corp.example/opcua-line-gateway'
    HOST IP '10.0.0.10' DEFAULT DATABASE traceability;
GRANT traceability_gateway TO line_gateway;
```

Add the required TLS settings to `config.toml`. These paths match the
[Debian example](../debian/config.toml).

```toml
[traceability.database.tls]
ca_file = "/etc/opcua-line-gateway/db/ca.crt"
cert_file = "/etc/opcua-line-gateway/db/client.crt"
key_file = "/etc/opcua-line-gateway/db/client.key"
```

Use PEM files. Put the CA certificates that the gateway trusts for the
server in `ca.crt`. Put the gateway certificate first in `client.crt`,
followed by any intermediates. Store the matching unencrypted private key
in `client.key`. Restrict access to the key to root and the service account.

The gateway checks for certificate changes during periodic drains. When
rotating the client key, install the matching certificate as well. Keep the
same client SAN unless you also update the ClickHouse account.

### Upgrading from HTTP

- Enable [HTTPS on ClickHouse](#server-setup) and provision the three PEM
  files on the gateway host before upgrading the package.
- Create a separate certificate user with the same role as the existing
  gateway user. Adapt the [SQL example](#client-certificate) to use a
  distinct username. Keep the old account available during the transition.
- [Verify the connection](#verification) using the new username and
  certificate. Update the URL, username and TLS paths in `config.toml`.
- Remove `database_password` from `/etc/credstore/opcua-line-gateway.toml`.
  Keep the file and any OPC-UA credentials. An empty file is valid.
- Upgrade and restart the gateway. Confirm that the initial drain succeeds
  before retiring the old gateway account. The separate migration account
  keeps its existing authentication method.

## Verification

As administrator, inspect the account and role:

```sql
SHOW GRANTS FOR line_gateway;
SHOW GRANTS FOR traceability_gateway;
```

From the gateway host, check the identity, active role and latest migration
with the same credentials as the application:

```sh
query='SELECT currentUser(), currentRoles(), version, dirty
FROM schema_migrations ORDER BY sequence DESC LIMIT 1'
certs=/etc/opcua-line-gateway/db
curl --fail-with-body --cacert "$certs/ca.crt" \
    --cert "$certs/client.crt" --key "$certs/client.key" \
    -H 'X-ClickHouse-User: line_gateway' \
    -H 'X-ClickHouse-SSL-Certificate-Auth: on' \
    'https://clickhouse.example.org:8443/?database=traceability' \
    --data-binary "$query"
```

Expect one row with `line_gateway`, `traceability_gateway`, the latest
migration number and `dirty = 0`. Compare the version with
[`EXPECTED_MIGRATION`](../src/traceability/migrations.rs). A newer version
logs a warning. A missing, empty, dirty or outdated history blocks startup.

## Local development

From the repository root, install the tools and generate certificates
before starting `clickhouse-dev`:

```sh
mise install
mise run pki:init
mise run pki:generate:db
```

New development CAs use an unencrypted private key (`dev/pki/ca.key`).
Keep this key local and private. Do not trust this CA system-wide.
`pki:init` preserves existing CAs. If your CA key is already encrypted,
`step` will still prompt for its password during certificate generation.

`pki:generate:db` writes the server and client certificates and unencrypted keys
to `dev/pki/clickhouse/`.
ClickHouse uses `server.crt` and `server.key` for `localhost` and `127.0.0.1`.
Configure the gateway's ClickHouse TLS settings with these paths relative
to the project root:

- `ca_file` → `dev/pki/ca.crt`
- `cert_file` → `dev/pki/clickhouse/client.crt`
- `key_file` → `dev/pki/clickhouse/client.key`

To renew the one-year certificates, run `mise run pki:generate:db`
again and restart ClickHouse. This replaces both certificate and key pairs
while preserving the CA.

With mise activated, run:

```sh
mise run db:migrate
mise run db:client
```

The first task starts `clickhouse-dev` if needed, creates
`opcua_line_gateway_dev` (`DATABASE_NAME`) and applies pending migrations
as the local administrator. The second opens a SQL client in that database.
For the generated client certificate, run once in that client:

```sql
CREATE USER line_gateway
    IDENTIFIED WITH ssl_certificate SAN 'URI:spiffe://corp.example/opcua-line-gateway'
    HOST LOCAL DEFAULT DATABASE opcua_line_gateway_dev;
GRANT traceability_gateway TO line_gateway;
```

Use the [gateway configuration](#gateway-user) with
`default_database = "opcua_line_gateway_dev"`, the development paths above
and the actual HTTPS port. Run `mise daemons status clickhouse-dev` to
check the assigned ports. The [mise configuration](../mise.toml) requests
HTTP, HTTPS and native TCP starting at 18123, 18443 and 19000 respectively.

To inspect the development schema version from an activated shell:

```sh
db="clickhouse://127.0.0.1:$CLICKHOUSE_DEV_TCP_PORT?username=default"
migrate -path migrations -database "$db&database=$DATABASE_NAME" version
```

### Test certificates

Both `mise run test:nextest-ci` and `mise run test-deb` use the shared
[test PKI](../tests/fixtures/pki/) independently of `dev/pki/`. The server
certificate covers `127.0.0.1` for the integration daemon and `clickhouse`
for the package tests. Both authenticate the gateway with the client SAN
`DNS:test-client`. The test keys are public and belong only in tests.

Integration tests create a database and user per test. The Debian package
tests mount the certificates and keys read-only under `/pki` and create
`line_gateway` after applying migrations. Both suites use native TCP for
administration and HTTPS with mTLS for the gateway.

## Writing a migration

Generate the next pair of files with a descriptive title:

```sh
migrate create -ext sql -dir migrations -seq -digits 6 add_batch_index
```

1. Keep `NNNNNN_title.up.sql` and delete the generated `.down.sql`.
2. Write one statement per file. Leave table names unqualified.
3. Review both roles and add any required grants in separate migrations.
4. Set `EXPECTED_MIGRATION` to the highest version in the migration directory.
5. Run `cargo test --lib traceability::migrations` to check the version index.
6. Apply with `mise run db:migrate` and inspect with `mise run db:client`.
7. Run the integration tests with `mise run test:nextest-ci`.

The connection selects the target database. Existing prefix grants cover
new `part_sheet_*` tables. The [unit tests](../src/traceability/migrations.rs)
also test that migration numbers are contiguous.

Treat applied files as immutable. The migration history tracks version
numbers, so editing an applied file leaves existing installations unchanged.
To reverse a change, write a new forward migration.

## Troubleshooting

- **Missing history or outdated version.** Check the target database and
  port, then run `up` from the intended release. Confirm the latest row
  using the [verification query](#verification).
- **Dirty version.** First rule out an active migration. Follow the
  [recovery procedure](#recovering-a-failed-migration) below.
- **Access denied.** Check both grants in [Verification](#verification).
  A missing read grant on `schema_migrations` blocks startup even when
  inserts are allowed. Check `async_insert` constraints if the query works
  but the initial drain fails.
- **Authentication failed.** Check the configured username, allowed host
  and certificate SAN with `SHOW CREATE USER line_gateway`. For a migration
  tunnel, ensure the remote endpoint is loopback.
- **TLS handshake failed.** Check the server name, CA files, certificate
  chains, validity periods and private key permissions. Inspect the client
  identity with `openssl x509 -in client.crt -noout -dates -ext subjectAltName`.
- **Invalid configuration.** Use an `https://` URL and provide `ca_file`,
  `cert_file` and `key_file` under `[traceability.database.tls]`.

### Recovering a failed migration

1. Stop other deployments. Read the failed SQL and the ClickHouse error.
2. Inspect the actual tables and grants to determine what took effect.
3. Repair the database to match a known migration version.
4. Rebuild `db` as in [Production](#production) and record the verified version.
5. Apply pending migrations and repeat [Verification](#verification).

For example, if migration 7 failed, the schema and grants match version 6
and retrying migration 7 is safe, run:

```sh
migrate -path migrations -database "$db" force 6
migrate -path migrations -database "$db" up
migrate -path migrations -database "$db" version
unset db MIGRATE_PASSWORD
```

`force` changes the recorded version and clears the dirty flag. It
neither executes nor undoes SQL. Never force a version based solely
on the number in the error message.
