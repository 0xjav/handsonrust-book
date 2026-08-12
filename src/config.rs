use serde::Serialize;
use std::{env, net::SocketAddr};

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
pub struct Network {
    pub slug: &'static str,
    pub name: &'static str,
    pub chain_id: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dune_query_id: Option<u64>,
}

#[derive(Clone, Debug)]
pub struct Config {
    pub bind: SocketAddr,
    pub dune_api_key: Option<String>,
    pub networks: Vec<Network>,
}

impl Config {
    pub fn from_env() -> Result<Self, String> {
        let bind = env::var("DAO_WATCH_BIND")
            .unwrap_or_else(|_| "127.0.0.1:3000".into())
            .parse()
            .map_err(|error| format!("invalid DAO_WATCH_BIND: {error}"))?;

        Ok(Self {
            bind,
            dune_api_key: env::var("DUNE_API_KEY").ok().filter(|key| !key.is_empty()),
            networks: vec![
                network("ethereum", "Ethereum", 1, "DUNE_ETHEREUM_QUERY_ID")?,
                network("arbitrum", "Arbitrum One", 42_161, "DUNE_ARBITRUM_QUERY_ID")?,
                network("optimism", "OP Mainnet", 10, "DUNE_OPTIMISM_QUERY_ID")?,
            ],
        })
    }
}

fn network(
    slug: &'static str,
    name: &'static str,
    chain_id: u64,
    query_variable: &str,
) -> Result<Network, String> {
    let dune_query_id = env::var(query_variable)
        .ok()
        .filter(|value| !value.is_empty())
        .map(|value| {
            value
                .parse()
                .map_err(|error| format!("invalid {query_variable}: {error}"))
        })
        .transpose()?;

    Ok(Network {
        slug,
        name,
        chain_id,
        dune_query_id,
    })
}
