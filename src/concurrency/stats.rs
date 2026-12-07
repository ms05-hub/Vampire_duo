use std::sync::{Arc, Mutex};

use bevy::prelude::*;

use crate::error::GameError;

#[derive(Default)]
pub struct GameStats {
    pub kills: u32,
    pub spent: u32,
}

#[derive(Resource, Clone)]
pub struct SharedStats(pub Arc<Mutex<GameStats>>);

pub fn record_kill(stats: &SharedStats) -> Result<(), GameError> {
    let mut guard = stats.0.lock().map_err(|_| GameError::LockPoisoned)?;
    guard.kills += 100;
    Ok(())
}

impl GameStats {
    pub fn money(&self) -> u32 {
        self.kills.saturating_sub(self.spent)
    }
}


pub fn try_spend(stats: &SharedStats, cost: u32) -> Result<bool, GameError> {
    let mut guard = stats.0.lock().map_err(|_| GameError::LockPoisoned)?;
    if guard.money() >= cost {
        guard.spent += cost;
        Ok(true)
    } else {
        Ok(false)
    }
}