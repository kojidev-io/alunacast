//! Backend tests. Each gets its own temporary data folder and SQLite database,
//! so they run in parallel and need no FFmpeg or network.

mod api;
mod auth;
mod common;
mod infra;
mod streams;
mod videos;
mod workers;
