//! The live members' way to the table of the running evening.
//!
//! - [`LiveSeats`] is what the evening knows of them: it calls a client for each member, puts each
//!   question to the right session and gives the evening its answers.
//! - `asked` holds every word that a member's session reads, and `tools` the two tools with which it
//!   answers. `desk` keeps who has which place, and what each still has to be told.
//! - `profile` and `launch` are what a client is started with, and [`Official`] starts it. `serve` is
//!   the program as those clients run it.
//! - `once` has the two steps that the owner takes once for each client.
//! - `why` tells the owner in plain words why somebody cannot come.
//!
//! What a session may know is decided before any of this: a question holds only its member's view.

mod asked;
mod clients;
mod desk;
mod launch;
mod once;
mod profile;
mod seats;
mod serve;
mod tools;
pub mod why;

pub use clients::{Clients, Official, Running, Stopped, WentOn};
pub use desk::{Request, Told};
pub use launch::{Launch, Rooms};
pub use once::Step;
pub use profile::{GAME, MARKER, played_by};
pub use seats::{Company, LiveSeats, Member};
pub use serve::{launch, serve};
pub use unfolded_client_launch::{Client, Start};
