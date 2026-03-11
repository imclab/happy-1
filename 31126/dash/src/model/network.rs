use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct ProcessTraffic {
    pub pid: u32,
    pub name: String,
    pub bytes_in: u64,
    pub bytes_out: u64,
    pub connections: Vec<NetworkConnection>,
}

#[derive(Clone, Debug, Serialize)]
pub struct NetworkConnection {
    pub protocol: String,
    pub local_addr: String,
    pub local_port: u16,
    pub remote_addr: String,
    pub remote_port: u16,
    pub state: String,
    pub hostname: Option<String>,
}
