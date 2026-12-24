# OPC-UA Line Gateway

Gateway for machines of an industrial production line, using OPC-UA to connect to
PLCs, with data caching and archiving.

See the [production metrics proposal](docs/production-metrics.md) for the planned
ClickHouse collection modes and migration steps.

## How it works

This project provides executable services, intended to run forever. The service
connects to the PLCs of the machines to allow them to request data save or retrieval.
The data is kept in a disk-backed memory cache to allow efficient storage and fetching.

### OPC-UA

The service acts as multiple OPC-UA clients, each one connected to an OPC-UA server
on a machine (PLC). Upon disconnection from the machine, the client tries to reconnect
forever.

### Configuration

The application binary expects the path to a TOML configuration file as its first
command line argument.

The configuration structure is described in this [documentation](docs/configuration.md).

### Credentials

Credentials (ClickHouse and OPC-UA servers usernames and passwords) are kept out
of the configuration file. They are read from a `credentials.toml` file, in the
directory pointed to by the `CREDENTIALS_DIRECTORY` environment variable, which
is set by [systemd credentials](https://systemd.io/CREDENTIALS/) or a similar
mechanism:

```toml
[database]
user = "…"
password = "…"

# Keys are the machines identifiers of the configuration file.
[opc_ua.machine1]
user = "…"
password = "…"
```

The database credential is required. Machines without an entry in the `opc_ua`
table use anonymous authentication.

## Systemd service

The service and user setup is handled by the Debian package, for a single gateway
instance per host.

### Configuration

The service only starts once both `/etc/opcua-line-gateway/config.toml` and
`/etc/credstore/opcua-line-gateway.toml` exist. Commented examples of these
files are shipped in `/usr/share/doc/opcua-line-gateway/examples`, to be copied
and adapted:

```sh
examples=/usr/share/doc/opcua-line-gateway/examples
sudo install -d /etc/opcua-line-gateway
sudo install -m 0644 "$examples/config.toml" /etc/opcua-line-gateway/
sudo install -m 0600 "$examples/credentials.toml" /etc/credstore/opcua-line-gateway.toml
sudoedit /etc/opcua-line-gateway/config.toml /etc/credstore/opcua-line-gateway.toml
sudo systemctl start opcua-line-gateway
```

The unit passes `/etc/opcua-line-gateway/config.toml` as the first positional
argument. Paths inside it may be relative, in which case they resolve against
`/var/lib/opcua-line-gateway` (the unit's working directory).

The unit loads the credentials file as a systemd credential, from the systemd
credential store: `/etc/credstore` is only accessible by root, so the secrets
are protected whatever the file mode. Systemd reads the file when the service
starts, so restart it after changing credentials.

The OPC-UA certificate and private key are expected at
`pki_dir/own/opcua-line-gateway-cert.der` and
`pki_dir/private/opcua-line-gateway-key.pem`. Servers' certificates to trust go
into `pki_dir/trusted`.

### Database

The gateway inserts into ClickHouse as the user set in `config.toml`, which
needs the `traceability_gateway` role defined in the
[schema](clickhouse/tables/traceability.sql).

Inserts are synchronous: the gateway sets `async_insert=0` on every query, so
that a successful response means the rows are written before they are removed
from the local cache. Rows are already batched by the gateway, which drains its
queues periodically, so asynchronous inserts would bring nothing. The user's
settings profile must therefore allow this setting: if a constraint forces
`async_insert`, every insert fails and the service exits on the first draining.

### Operation

Logs are written in files in `/var/log/opcua-line-gateway/` directory, rotated and
compressed daily.

Log verbosity is set by `RUST_LOG` in the unit (`info` by default); override it
with `sudo systemctl edit opcua-line-gateway` rather than by editing the
installed unit.

### Visualization

A Grafana dashboard displays the archived part sheets, see the
[setup documentation](docs/grafana.md).

## Traceability

This service handles traceability management, which involves moving data between,
on one side, OPC-UA servers it connects to, and on the other side, an in-memory
disk-persisted cache and a ClickHouse database.

The data consists of groups of OPC-UA variables, which can be scalars or arrays
of scalars. Grouping is achieved by organizing variables in a group as data
variables (components) of an OPC-UA object. In this project's terminology, some
groups are called "part sheets".

Each machine exposes a heartbeat, changed regularly by the gateway, and one or
more mailboxes. Each mailbox handles its requests independently, and holds:

* The traceability protocol variables: the request code and the response code;
* The "general part sheet", which includes data that is common to all OPC-UA
servers;
* The "operation part sheet", which includes data that is specific for each
operation on the production line.

The [information model documentation](docs/information-model.md) describes the
model the machines must implement, and how the gateway resolves its nodes.

### Protocol

```mermaid
sequenceDiagram
    box slategrey Machine controller
        participant Program
        participant Data as Traceability Data
    end
    box slategrey Traceability Application
        participant us as Runtime
        participant Cache@{ "type": "database" }
    end
    participant Database@{ "type": "database" }

    Program->>Data:Set request code
    critical❗ Machine program must not write traceability data ❗
        Data-->>us: Get request code notification
        alt Create request
            us->>+Data: Read required variables
            Data-->>-us: Response
            us->>us: Generate part ID
            us->>Data: Write part ID
        else Load request
            Cache->>us: Read general part sheet
            us->>+Data: Write general part sheet
            Data-->>-us: Response
        else Save request
            us->>+Data: Read part sheets
            Data-->>-us: Response
            us->>Cache: Write general part sheet
            us->>Database: Write general part sheet
            us->>Database: Write operation part sheet
        end
        us->>Data:Write response code
    end
    Program->>Data:Reset request code
    Data-->>us:Get request code notification
    us->>Data:Reset response code
```

#### Request and response codes

The machine program sets one of the following request codes:

| Request code | Request |
| --- | --- |
| `0` | Reset: the gateway resets the response code |
| `1` | Create: generate the part ID and write it to the general part sheet |
| `2` | Load: write the general part sheet cached for the part ID to the machine |
| `3` | Save: save the part sheets to the cache and to the database |

The gateway answers with one of the following response codes:

| Response code | Request | Meaning |
| --- | --- | --- |
| `0` | Reset | Response code reset |
| `1` | Create, Load, Save | Request succeeded |
| `12` | Create | Raw part reference and raw material batch could not be read |
| `13` | Create | Invalid raw part reference value (not a string) |
| `14` | Create | Invalid raw material batch value (not a string of 2 digits or uppercase letters) |
| `15` | Create | Next serial number could not be obtained from the cache |
| `16` | Create | Part ID could not be generated (raw part reference format not recognized, or more than 99999 parts for the day) |
| `17` | Create | Part ID could not be written |
| `21` | Load | Part ID could not be read |
| `22` | Load | Invalid part ID value (not a string of 23 digits or uppercase letters) |
| `23` | Load | General part sheet could not be read from the cache |
| `24` | Load | No general part sheet cached for the part ID |
| `25` | Load | General part sheet could not be written, some of its variables may have been written |
| `31` | Save | Part sheets could not be read |
| `32` | Save | Invalid part sheet variable value |
| `33` | Save | Invalid part ID (format, date or serial number) |
| `34` | Save | Part sheets could not be saved to the cache |
| `35` | Save | Too many part sheets waiting to be written to the database, nothing was read or saved |
| `91` | Any | Invalid request code value (not a byte) |
| `92` | Any | Unknown request code |
| `93` | Any but Reset | Request refused at connection, see [below](#request-code-at-connection) |

Details on each error are given in the gateway logs.

Code `35` means the part sheets saved earlier are not being written to the
database fast enough, for example because the database cannot be reached. The
threshold is set by `queues_not_draining_threshold` in the configuration.

#### Request code at connection

Each time the gateway connects to a machine, at startup or after a connection
loss, the first request code it gets from each mailbox is the current value of
the variable, which may have been set while the gateway was not connected. As it
cannot tell whether such a request has already been handled, the gateway does
not handle it:

* A reset request code (`0`) resets the response code, as usual;
* Any other request code is refused with the `93` response code, without
  reading or writing any traceability data.

After a `93` response code, the machine program must reset the request code,
wait for the response code to be reset, then set the request code again, if the
request is still needed.

A request answered just before a connection loss, whose request code was not
reset yet when the gateway reconnects, also gets its response code overwritten
with `93`, although it succeeded. The machine program should therefore act on a
response code as soon as it gets it.

## Local ClickHouse certificates

Before starting `clickhouse-dev`, run these tasks from the project root:

```sh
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

* `ca_file` → `dev/pki/ca.crt`
* `cert_file` → `dev/pki/clickhouse/client.crt`
* `key_file` → `dev/pki/clickhouse/client.key`

To renew the one-year certificates, run `mise run pki:generate:db`
again and restart ClickHouse. This replaces both certificate and key pairs
while preserving the CA.
