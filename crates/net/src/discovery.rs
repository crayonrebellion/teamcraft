use crate::link::{listen, Link, SocketLink};
use crate::messages::protocol;
use mdns_sd::{ResolvedService, ServiceDaemon, ServiceEvent, ServiceInfo};
use std::collections::HashMap;
use std::io;
use std::net::{IpAddr, Ipv6Addr, SocketAddr, SocketAddrV6, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// The type of the game for the search with Bonjour. All computers must use the same type.
pub const SERVICE_TYPE: &str = "_glimmerdeep._tcp.local.";

/// Shows a game on the local network and accepts connections from other computers.
pub struct HostListener { pub port: u16, is_stopped: Arc<AtomicBool>, show: Option<(ServiceDaemon, String)>, pub show_problem: Option<String> }

impl HostListener {
    /// Other computers can find the game when there is a name.
    pub fn start(name: Option<&str>, port: u16, accept: impl Fn(Arc<dyn Link>) + Send + 'static) -> io::Result<HostListener> {
        let listener = listen(port)?;
        let port = listener.local_addr()?.port();
        let is_stopped = Arc::new(AtomicBool::new(false));
        let flag = is_stopped.clone();
        std::thread::Builder::new().name("listener".into()).spawn(move || {
            for stream in listener.incoming() {
                if flag.load(Ordering::Acquire) { break; }
                match stream.and_then(|s| SocketLink::new(s, protocol::LARGEST_CLIENT_MESSAGE)) {
                    Ok(link) => accept(link),
                    Err(_) => std::thread::sleep(Duration::from_millis(50)),
                }
            }
        })?;
        let (mut show, mut show_problem) = (None, None);
        if let Some(name) = name {
            match show_game(name, port) { Ok(value) => show = Some(value), Err(error) => show_problem = Some(error.to_string()) }
        }
        Ok(HostListener { port, is_stopped, show, show_problem })
    }

    pub fn stop(&mut self) {
        if self.is_stopped.swap(true, Ordering::AcqRel) { return; }
        if let Some((daemon, name)) = self.show.take() {
            if let Ok(done) = daemon.unregister(&name) { let _ = done.recv_timeout(Duration::from_millis(500)); }
            let _ = daemon.shutdown();
        }
        // One connection wakes the thread, so it can end.
        let _ = TcpStream::connect_timeout(&SocketAddr::from(([127, 0, 0, 1], self.port)), Duration::from_millis(500));
    }
}

impl Drop for HostListener { fn drop(&mut self) { self.stop(); } }

fn show_game(name: &str, port: u16) -> mdns_sd::Result<(ServiceDaemon, String)> {
    let daemon = ServiceDaemon::new()?;
    // Each game has its own computer name, so it cannot be the same as the name from the system.
    let computer = format!("glimmerdeep-{:08x}.local.", glimmer_rules::chance::number() as u32);
    // One part of a name can have a maximum of 63 bytes.
    let mut short = name.replace('.', " ");
    while short.len() > 60 { short.pop(); }
    let info = ServiceInfo::new(SERVICE_TYPE, &short, &computer, "", port, None::<HashMap<String, String>>)?.enable_addr_auto();
    let full_name = info.get_fullname().to_string();
    daemon.register(info)?;
    Ok((daemon, full_name))
}

/// A game that a different computer shows on the local network.
#[derive(Clone, Debug, PartialEq)]
pub struct FoundGame { pub name: String, pub addresses: Vec<SocketAddr> }

/// Finds games on the local network.
pub struct GameFinder { daemon: ServiceDaemon, games: Arc<Mutex<HashMap<String, FoundGame>>> }

impl GameFinder {
    pub fn start() -> mdns_sd::Result<GameFinder> {
        let daemon = ServiceDaemon::new()?;
        let events = daemon.browse(SERVICE_TYPE)?;
        let games: Arc<Mutex<HashMap<String, FoundGame>>> = Arc::default();
        let list = games.clone();
        std::thread::Builder::new().name("finder".into()).spawn(move || {
            for event in events {
                match event {
                    ServiceEvent::ServiceResolved(service) => {
                        let game = found(&service);
                        if !game.addresses.is_empty() { list.lock().unwrap().insert(service.fullname.clone(), game); }
                    }
                    ServiceEvent::ServiceRemoved(_, name) => { list.lock().unwrap().remove(&name); }
                    _ => {}
                }
            }
        }).map_err(|e| mdns_sd::Error::Msg(e.to_string()))?;
        Ok(GameFinder { daemon, games })
    }

    pub fn games(&self) -> Vec<FoundGame> {
        let mut games: Vec<FoundGame> = self.games.lock().unwrap().values().cloned().collect();
        games.sort_by(|a, b| a.name.cmp(&b.name));
        games
    }
}

impl Drop for GameFinder { fn drop(&mut self) { let _ = self.daemon.shutdown(); } }

fn found(service: &ResolvedService) -> FoundGame {
    let name = service.fullname.strip_suffix(&format!(".{SERVICE_TYPE}")).unwrap_or(&service.fullname);
    let mut addresses: Vec<SocketAddr> = service.addresses.iter().map(|address| match address {
        mdns_sd::ScopedIp::V6(v6) => SocketAddr::V6(SocketAddrV6::new(*v6.addr(), service.port, 0, if is_local(v6.addr()) { v6.scope_id().index } else { 0 })),
        other => SocketAddr::new(other.to_ip_addr(), service.port),
    }).collect();
    // An IPv4 address is the most reliable choice in a home network.
    addresses.sort_by_key(|a| (match a.ip() { IpAddr::V4(_) => 0, IpAddr::V6(v6) if !is_local(&v6) => 1, _ => 2 }, *a));
    FoundGame { name: name.replace("\\ ", " ").replace("\\.", "."), addresses }
}

fn is_local(address: &Ipv6Addr) -> bool { address.segments()[0] & 0xFFC0 == 0xFE80 }
