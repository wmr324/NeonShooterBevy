use bevy::prelude::*;

#[derive(Resource)]
pub struct GameAudioHandles {
    pub laser_shot: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub struct Score(pub u32);

#[derive(Resource)]
pub struct FireRateTimer(pub Timer);

impl Default for FireRateTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(0.15, TimerMode::Repeating))
    }
}

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);

impl Default for EnemySpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(3.0, TimerMode::Repeating))
    }
}

#[derive(Resource)]
pub struct PowerupSpawnTimer(pub Timer);

impl Default for PowerupSpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(7.0, TimerMode::Repeating))
    }
}

#[derive(Resource)]
pub struct WaveState {
    pub current_wave: u32,
    pub wave_size: usize,
    pub enemies_spawned: usize,
    pub enemies_remaining: usize,
    pub spawn_interval: f32,
}

impl Default for WaveState {
    fn default() -> Self {
        let mut state = Self {
            current_wave: 1,
            wave_size: 5,
            enemies_spawned: 0,
            enemies_remaining: 5,
            spawn_interval: crate::config::DEFAULT_WAVE_SPAWN_INTERVAL,
        };
        state.start_wave(1);
        state
    }
}

impl WaveState {
    /// Sets the wave size and spawn pace, increasing pressure as waves advance.
    pub fn start_wave(&mut self, wave_number: u32) {
        self.current_wave = wave_number;
        // Add two enemies per wave and shorten the delay, down to a 0.6-second floor.
        self.wave_size = 5 + (wave_number as usize - 1) * 2;
        self.enemies_spawned = 0;
        self.enemies_remaining = self.wave_size;
        self.spawn_interval = (crate::config::DEFAULT_WAVE_SPAWN_INTERVAL
            - (wave_number as f32 - 1.0) * 0.1)
            .max(0.6);
    }

    pub fn can_spawn_more(&self) -> bool {
        self.enemies_spawned < self.wave_size
    }

    pub fn consume_spawn(&mut self) {
        self.enemies_spawned += 1;
        self.enemies_remaining = self.wave_size.saturating_sub(self.enemies_spawned);
    }

    /// A wave is not complete until its full quota has spawned and no enemies remain alive.
    pub fn is_wave_cleared(&self, active_enemies: usize) -> bool {
        self.enemies_spawned >= self.wave_size && active_enemies == 0
    }
}
