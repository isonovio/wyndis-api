use std::sync::Arc;

use anyhow::Result;

use crate::models::Persons;
use crate::sites::faceit::client::{Client, Config};

use super::Ai;

#[derive(Clone)]
pub struct State {
    pub persons: Arc<Persons>,
    pub faceit: Client,
    pub ai: Option<Ai>,
}

impl State {
    pub fn new(persons: Persons, faceit: Config, ai: Option<Ai>) -> Result<Self> {
        Ok(Self {
            persons: Arc::new(persons),
            faceit: Client::new(faceit)?,
            ai,
        })
    }
}
