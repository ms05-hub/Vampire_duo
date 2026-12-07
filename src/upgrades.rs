use std::time::Duration;

use bevy::prelude::*;

use crate::components::{Player, Speed};
use crate::concurrency::stats::{try_spend, SharedStats};
use crate::state::GameState;
use crate::weapon::{FireTimer, WeaponStats, BASE_COOLDOWN};

const BASE_COST: u32 = 15;
const MAX_LEVEL: u32 = 5;

const SPEED_STEP: f32 = 150.0;
const DAMAGE_STEP: f32 = 10.0;
const FIRE_RATE_FACTOR: f32 = 0.75; // chaque niveau : cooldown x 0.85

pub struct UpgradesPlugin;

#[derive(Clone, Copy)]
pub enum UpgradeKind {
    Speed,
    Damage,
    FireRate,
}

#[derive(Resource, Default)]
pub struct UpgradeLevels {
    speed: u32,
    damage: u32,
    fire_rate: u32,
}


impl UpgradeLevels {
    fn level(&self, kind: UpgradeKind) -> u32 {
        match kind {
            UpgradeKind::Speed => self.speed,
            UpgradeKind::Damage => self.damage,
            UpgradeKind::FireRate => self.fire_rate,
        }
    }

    fn level_mut(&mut self, kind: UpgradeKind) -> &mut u32 {
        match kind {
            UpgradeKind::Speed => &mut self.speed,
            UpgradeKind::Damage => &mut self.damage,
            UpgradeKind::FireRate => &mut self.fire_rate,
        }
    }

    /// Texte du prix pour l'interface ("15", "30"... ou "MAX").
    pub fn cost_label(&self, kind: UpgradeKind) -> String {
        let level = self.level(kind);
        if level >= MAX_LEVEL {
            "MAX".to_string()
        } else {
            cost_for(level).to_string()
        }
    }
}

/// Niveau 0 -> 15, niveau 1 -> 30, niveau 2 -> 45...
fn cost_for(level: u32) -> u32 {
    BASE_COST * (level + 1)
}

impl Plugin for UpgradesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<UpgradeLevels>()
            .add_systems(Update, buy_upgrades.run_if(in_state(GameState::Playing)));
    }
}

fn buy_upgrades(
    keys: Res<ButtonInput<KeyCode>>,
    stats: Res<SharedStats>,
    mut levels: ResMut<UpgradeLevels>,
    mut weapon: ResMut<WeaponStats>,
    mut timer: ResMut<FireTimer>,
    mut player: Query<&mut Speed, With<Player>>,
) {
    let kind = if keys.just_pressed(KeyCode::Digit1) {
        UpgradeKind::Speed
    } else if keys.just_pressed(KeyCode::Digit2) {
        UpgradeKind::Damage
    } else if keys.just_pressed(KeyCode::Digit3) {
        UpgradeKind::FireRate
    } else {
        return;
    };

    let level = levels.level(kind);
    if level >= MAX_LEVEL {
        return;
    }

    match try_spend(&stats, cost_for(level)) {
        Ok(true) => {}
        Ok(false) => return, // pas assez d'argent
        Err(e) => {
            warn!("achat impossible : {e}");
            return;
        }
    }

    *levels.level_mut(kind) += 1;

    match kind {
        UpgradeKind::Speed => {
            if let Ok(mut speed) = player.single_mut() {
                speed.0 += SPEED_STEP;
            }
        }
        UpgradeKind::Damage => weapon.damage += DAMAGE_STEP,
        UpgradeKind::FireRate => {
            let secs = BASE_COOLDOWN * FIRE_RATE_FACTOR.powi(levels.fire_rate as i32);
            timer.0.set_duration(Duration::from_secs_f32(secs));
        }
    }
}