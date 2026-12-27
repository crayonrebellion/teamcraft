//! The multiplayer part of Glimmerdeep. One host controls the world, and each player has a client.
//! Players can join each other when their games have the same `VERSION` of the messages.

pub mod client;
pub mod discovery;
pub mod host;
pub mod link;
pub mod messages;

pub use client::{BlockChange, ChatLine, ClientState, GameClient, RemoteEntity, RemotePlayer};
pub use discovery::{FoundGame, GameFinder, HostListener};
pub use host::{GameHost, HostHandle};
pub use link::{Link, MemoryLink, SocketLink};
pub use messages::{protocol, ClientMessage, EntityKind, EntityState, HostMessage, ItemPlace, Lead, Member, Offers, PlayerPose, PlayerProfile, Waypoint};
