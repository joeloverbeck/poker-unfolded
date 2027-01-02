//! A running evening whose members are played by live seats. The clients are stand-ins that only
//! these tests can start. They call the table over its real socket, as a session's tool server does,
//! and the tests move the clock.

mod company;
mod evening;
mod faces;
mod one_list;
mod profile;
mod secrets;
mod stand_ins;
mod support;
mod trouble;
mod wanted;
mod words;
