use crate::messages::protocol;
use socket2::{Domain, Protocol, SockRef, Socket, TcpKeepalive, Type};
use std::io::{self, Read, Write};
use std::net::{Ipv4Addr, Ipv6Addr, Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Sender};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// A connection that moves full messages in the correct order.
pub trait Link: Send + Sync {
    fn send(&self, message: Vec<u8>);
    /// Returns all new messages, and removes them from the link.
    fn receive(&self) -> Vec<Vec<u8>>;
    fn is_closed(&self) -> bool;
    /// Sends the messages that are waiting, and then closes the connection.
    fn close(&self);
}

#[derive(Default)]
struct Channel { messages: Mutex<Vec<Vec<u8>>>, is_closed: AtomicBool }

/// A connection in one app. Single-player games use this link.
pub struct MemoryLink { input: Arc<Channel>, output: Arc<Channel> }

impl MemoryLink {
    pub fn pair() -> (Arc<MemoryLink>, Arc<MemoryLink>) {
        let (a, b) = (Arc::new(Channel::default()), Arc::new(Channel::default()));
        (Arc::new(MemoryLink { input: a.clone(), output: b.clone() }), Arc::new(MemoryLink { input: b, output: a }))
    }
}

impl Link for MemoryLink {
    fn send(&self, message: Vec<u8>) { if !self.is_closed() { self.output.messages.lock().unwrap().push(message); } }
    fn receive(&self) -> Vec<Vec<u8>> { std::mem::take(&mut self.input.messages.lock().unwrap()) }
    fn is_closed(&self) -> bool { self.input.is_closed.load(Ordering::Acquire) || self.output.is_closed.load(Ordering::Acquire) }
    fn close(&self) { self.output.is_closed.store(true, Ordering::Release); }
}

/// A connection with more waiting data than this limit is not correct, and it closes.
const WAITING_LIMIT: usize = 32 * 1024 * 1024;

#[derive(Default)]
struct Waiting { messages: Vec<Vec<u8>>, bytes: usize }

struct Shared { waiting: Mutex<Waiting>, is_closed: AtomicBool, unsent: std::sync::atomic::AtomicUsize }

/// A TCP connection. Each message starts with its length in four bytes. One thread reads, and one thread writes.
pub struct SocketLink { shared: Arc<Shared>, output: Mutex<Option<Sender<Vec<u8>>>> }

impl SocketLink {
    pub fn new(stream: TcpStream, largest_message: usize) -> io::Result<Arc<SocketLink>> {
        stream.set_nodelay(true)?;
        stream.set_nonblocking(false)?;
        let alive = TcpKeepalive::new().with_time(Duration::from_secs(5)).with_interval(Duration::from_secs(3));
        // The number of attempts is not available on all systems, so an error here is not important.
        let _ = SockRef::from(&stream).set_tcp_keepalive(&alive);
        let shared = Arc::new(Shared { waiting: Mutex::default(), is_closed: AtomicBool::new(false), unsent: Default::default() });
        let (sender, receiver) = channel::<Vec<u8>>();
        let (mut reader, state) = (stream.try_clone()?, shared.clone());
        std::thread::Builder::new().name("link read".into()).spawn(move || {
            while let Some(message) = read_message(&mut reader, largest_message) {
                let mut waiting = state.waiting.lock().unwrap();
                waiting.bytes += message.len();
                waiting.messages.push(message);
                if waiting.bytes > WAITING_LIMIT { break; }
            }
            state.is_closed.store(true, Ordering::Release);
            let _ = reader.shutdown(Shutdown::Both);
        })?;
        let (mut writer, state) = (stream, shared.clone());
        std::thread::Builder::new().name("link write".into()).spawn(move || {
            for message in receiver {
                state.unsent.fetch_sub(message.len(), Ordering::Relaxed);
                let mut data = (message.len() as u32).to_le_bytes().to_vec();
                data.extend_from_slice(&message);
                if writer.write_all(&data).is_err() { break; }
            }
            state.is_closed.store(true, Ordering::Release);
            let _ = writer.shutdown(Shutdown::Write);
            // The other side gets some time to read the last message.
            let _ = writer.set_read_timeout(Some(Duration::from_secs(2)));
            std::thread::sleep(Duration::from_millis(300));
            let _ = writer.shutdown(Shutdown::Both);
        })?;
        Ok(Arc::new(SocketLink { shared, output: Mutex::new(Some(sender)) }))
    }

    /// Connects to the first address that answers.
    pub fn connect(addresses: &[SocketAddr]) -> io::Result<Arc<SocketLink>> {
        let mut problem = io::Error::other("The game has no address.");
        for address in addresses {
            match TcpStream::connect_timeout(address, Duration::from_secs(4)) {
                Ok(stream) => return Self::new(stream, protocol::LARGEST_HOST_MESSAGE + 64),
                Err(error) => problem = error,
            }
        }
        Err(problem)
    }
}

fn read_message(reader: &mut TcpStream, largest: usize) -> Option<Vec<u8>> {
    let mut length = [0; 4];
    reader.read_exact(&mut length).ok()?;
    let length = u32::from_le_bytes(length) as usize;
    if length == 0 || length > largest { return None; }
    let mut message = vec![0; length];
    reader.read_exact(&mut message).ok()?;
    Some(message)
}

impl Link for SocketLink {
    fn send(&self, message: Vec<u8>) {
        if self.is_closed() { return; }
        // A receiver that reads nothing must not fill the memory of the host.
        if self.shared.unsent.fetch_add(message.len(), Ordering::Relaxed) > WAITING_LIMIT { return self.shared.is_closed.store(true, Ordering::Release); }
        if let Some(output) = &*self.output.lock().unwrap() { let _ = output.send(message); }
    }

    fn receive(&self) -> Vec<Vec<u8>> {
        let mut waiting = self.shared.waiting.lock().unwrap();
        waiting.bytes = 0;
        std::mem::take(&mut waiting.messages)
    }

    fn is_closed(&self) -> bool { self.shared.is_closed.load(Ordering::Acquire) }

    fn close(&self) {
        // The writer thread stops after the last message.
        self.output.lock().unwrap().take();
        self.shared.is_closed.store(true, Ordering::Release);
    }
}

impl Drop for SocketLink { fn drop(&mut self) { self.close(); } }

/// Accepts connections with IPv6 and IPv4. Port zero selects a free port.
pub(crate) fn listen(port: u16) -> io::Result<TcpListener> {
    let both = || -> io::Result<TcpListener> {
        let socket = Socket::new(Domain::IPV6, Type::STREAM, Some(Protocol::TCP))?;
        socket.set_only_v6(false)?;
        #[cfg(unix)]
        socket.set_reuse_address(true)?;
        socket.bind(&SocketAddr::from((Ipv6Addr::UNSPECIFIED, port)).into())?;
        socket.listen(16)?;
        Ok(socket.into())
    };
    both().or_else(|_| TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)))
}
