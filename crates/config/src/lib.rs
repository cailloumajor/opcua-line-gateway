use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::Duration;
use std::{fs, io};

use opcua::crypto::SecurityPolicy;
use opcua::types::MessageSecurityMode;
use schemars::JsonSchema;
use serde::{Deserialize, Deserializer, de};
use thiserror::Error;
use url::Url;

pub use self::ascii_text::{AsciiDigitsOrUpper, AsciiDigitsOrUpperError};
pub use self::credentials::{Credentials, UserPass};
pub use self::node_name::{NodeName, NodeNameError};
pub use self::opcua_url::OpcUaEndpointUrl;

mod ascii_text;
mod credentials;
mod foreign;
mod node_name;
mod opcua_url;

/// Represents errors that can be encountered with configuration.
#[derive(Debug, Error)]
pub enum LineGatewayConfigError {
    #[error("error reading the configuration file")]
    ReadFile(#[source] io::Error),
    #[error(transparent)]
    ParseToml(toml::de::Error),
}

/// OPC-UA line gateway configuration.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct LineGatewayConfig {
    /// Globally unique identifier for the application instance, as of OPC-UA.
    pub application_uri: String,
    /// Root directory of the OPC-UA PKI.
    pub pki_dir: PathBuf,
    /// Traceability configuration for all machines.
    pub traceability: TraceabilityCommonConfig,
    /// Connected machines configuration, mapped by machine identifier.
    /// At least one machine must be configured.
    #[serde(deserialize_with = "deserialize_non_empty_map")]
    #[schemars(extend("minProperties" = 1))]
    pub machines: BTreeMap<String, MachineConfig>,
}

/// Deserialize a non-empty map.
fn deserialize_non_empty_map<'de, D, K, V>(deserializer: D) -> Result<BTreeMap<K, V>, D::Error>
where
    D: Deserializer<'de>,
    K: Deserialize<'de> + Ord,
    V: Deserialize<'de>,
{
    let machines = BTreeMap::deserialize(deserializer)?;

    if machines.is_empty() {
        return Err(de::Error::custom("at least one machine must be configured"));
    }

    Ok(machines)
}

impl LineGatewayConfig {
    /// Create the [`LineGatewayConfig`] from the provided path to a TOML file.
    pub fn from_toml_file<P>(path: P) -> Result<Self, LineGatewayConfigError>
    where
        P: AsRef<Path>,
    {
        let raw = fs::read_to_string(path).map_err(LineGatewayConfigError::ReadFile)?;

        toml::from_str(&raw).map_err(LineGatewayConfigError::ParseToml)
    }
}

/// Traceability configuration for all machines.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceabilityCommonConfig {
    /// Two character production line identifier for traceability.
    pub line_id: AsciiDigitsOrUpper<2>,
    /// Path to the redb file to use for traceability cache. It will be created
    /// if it does not exist.
    pub redb_file: PathBuf,
    /// ClickHouse database client configuration for archiving traceability data.
    pub database: TraceabilityDatabaseConfig,
    /// The upper limit of enqueued part sheets to consider draining as working.
    pub queues_not_draining_threshold: u64,
    /// OPC-UA traceability information model, common to all machines.
    pub opc_ua: TraceabilityCommonOpcUaConfig,
}

/// OPC-UA traceability information model, as implemented by all mailboxes of all
/// machines.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceabilityCommonOpcUaConfig {
    /// OPC-UA namespace URL used for common part of traceability.
    #[schemars(url)]
    pub namespace_url: String,
    /// OPC-UA `BrowseName` of the traceability heartbeat node.
    pub heartbeat_node: String,
    /// OPC-UA `BrowseName` of the traceability mailbox common type.
    pub mailbox_type: String,
    /// OPC-UA `BrowseName` of the traceability request node.
    pub request_node: String,
    /// OPC-UA `BrowseName` of the traceability response node.
    pub response_node: String,
    /// OPC-UA `BrowseName` of the general part sheet object.
    pub general_part_sheet_node: String,
    /// OPC-UA `BrowseName` of the operation part sheet common type.
    pub operation_part_sheet_type: String,
    /// OPC-UA `BrowseName` of the part identifier variable.
    pub part_id_node: NodeName,
    /// OPC-UA `BrowseName` of the raw part reference variable.
    pub raw_part_ref_node: NodeName,
    /// OPC-UA `BrowseName` of the raw material batch variable.
    pub raw_batch_node: NodeName,
    /// OPC-UA `BrowseName` of the nodes to be excluded from general part sheet read request.
    pub excluded_read_nodes: Vec<NodeName>,
}

/// ClickHouse database configuration for traceability.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceabilityDatabaseConfig {
    /// ClickHouse server URL (must use the `https` scheme).
    #[serde(deserialize_with = "deserialize_https_url")]
    pub url: Url,
    /// Database username.
    pub user: String,
    /// Default database to use.
    pub default_database: String,
    /// Part sheets draining task execution period.
    #[serde(with = "jiff::fmt::serde::unsigned_duration::friendly::compact::required")]
    #[schemars(with = "String")]
    pub part_sheets_drain_period: Duration,
    /// Table to use for general part sheet.
    pub general_part_sheet_table: String,
    /// Table to use for operation part sheet.
    pub operation_part_sheet_table: String,
    /// mTLS configuration for connecting to the database.
    pub tls: TlsConfig,
}

/// Deserialize a URL, ensuring HTTPS scheme.
fn deserialize_https_url<'de, D>(deserializer: D) -> Result<Url, D::Error>
where
    D: Deserializer<'de>,
{
    let url = Url::deserialize(deserializer)?;

    let scheme = url.scheme();
    if scheme != "https" {
        return Err(de::Error::custom(format!(
            "unsupported scheme `{scheme}`, only `https` is allowed"
        )));
    }

    Ok(url)
}

/// TLS-related configuration.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
pub struct TlsConfig {
    /// Path to the CA certificate file.
    pub ca_file: PathBuf,
    /// Path to the client certificate file.
    pub cert_file: PathBuf,
    /// Path to the client private key file.
    pub key_file: PathBuf,
}

/// Connected machine configuration.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct MachineConfig {
    /// OPC-UA server configuration for this machine.
    pub opc_ua_server: OpcUaServerConfig,
    /// Traceability settings for this machine.
    pub traceability: TraceabilityMachineConfig,
}

/// Connected OPC-UA server configuration.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct OpcUaServerConfig {
    /// OPC-UA server URL.
    #[schemars(with = "url::Url")]
    pub url: OpcUaEndpointUrl,
    /// OPC-UA security policy.
    #[serde(with = "foreign::SecurityPolicy")]
    pub security_policy: SecurityPolicy,
    /// OPC-UA security mode.
    #[serde(with = "foreign::MessageSecurityMode")]
    pub security_mode: MessageSecurityMode,
    /// Publish interval for OPC-UA subscription to request variable.
    #[serde(with = "jiff::fmt::serde::unsigned_duration::friendly::compact::required")]
    #[schemars(with = "String")]
    pub publish_interval: Duration,
}

/// Traceability related configuration for a machine.
#[derive(Debug, Clone, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct TraceabilityMachineConfig {
    /// OPC-UA namespace URL used for operation part of traceability.
    #[schemars(url)]
    pub namespace_url: String,
    /// OPC-UA node identifier of the machine object (root traceability object).
    pub machine_nid: u32,
}

#[cfg(test)]
mod tests {
    use std::iter;

    use serde::de::value::{Error, MapDeserializer, StrDeserializer};

    use super::*;

    #[test]
    fn empty_map() {
        let deserializer = MapDeserializer::<_, Error>::new(iter::empty::<(&str, u32)>());

        let err = deserialize_non_empty_map::<_, String, u32>(deserializer)
            .expect_err("deserializing an empty machines map should fail");

        assert_eq!(err.to_string(), "at least one machine must be configured");
    }

    #[test]
    fn valid_map() {
        let deserializer = MapDeserializer::<_, Error>::new([("foo", 42u32)].into_iter());

        let map: BTreeMap<String, u32> =
            deserialize_non_empty_map(deserializer).expect("non-empty map should be deserialized");

        assert_eq!(map, BTreeMap::from([("foo".into(), 42)]));
    }

    #[test]
    fn non_https_url() {
        let deserializer = StrDeserializer::<Error>::new("http://example.com:1234");

        let err = deserialize_https_url(deserializer)
            .expect_err("deserializing a non-https URL should fail");

        assert_eq!(
            err.to_string(),
            "unsupported scheme `http`, only `https` is allowed"
        );
    }

    #[test]
    fn https_url() {
        let deserializer = StrDeserializer::<Error>::new("https://example.com:1234");

        let url = deserialize_https_url(deserializer)
            .expect("deserializing an https URL should not fail");

        assert_eq!(url.as_str(), "https://example.com:1234/");
    }
}
