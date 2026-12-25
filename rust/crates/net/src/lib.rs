//! The multiplayer part of Glimmerdeep. One host controls the world, and each player has a client.
//! The messages are the same as in the Swift version of the game, so players of both versions can join each other.

pub mod client;
pub mod discovery;
pub mod host;
pub mod link;
pub mod messages;

pub use client::{BlockChange, ChatLine, ClientState, GameClient, RemoteEntity, RemotePlayer};
pub use discovery::{FoundGame, GameFinder, HostListener};
pub use host::{GameHost, HostHandle};
pub use link::{Link, MemoryLink, SocketLink};
pub use messages::{protocol, ClientMessage, EntityKind, EntityState, HostMessage, ItemPlace, Lead, Offers, PlayerPose, PlayerProfile};
