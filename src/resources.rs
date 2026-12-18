use bevy::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Language {
    #[default]
    English,
    Polish,
}

impl Language {
    pub fn toggle(&mut self) {
        *self = match self {
            Language::English => Language::Polish,
            Language::Polish => Language::English,
        };
    }

    pub fn label(self) -> &'static str {
        match self {
            Language::English => "LANGUAGE: ENGLISH",
            Language::Polish => "JĘZYK: POLSKI",
        }
    }
}

#[derive(Resource)]
pub struct GameAudioHandles {
    pub laser_shot: Handle<AudioSource>,
    pub explosion: Handle<AudioSource>,
}

#[derive(Resource, Default)]
pub struct Score(pub u32);

#[derive(Resource)]
pub struct HighScore(pub u32);

impl Default for HighScore {
    fn default() -> Self {
        Self(load_high_score(&high_score_path()))
    }
}

impl HighScore {
    pub fn check_and_update(&mut self, score: u32) -> bool {
        if score > self.0 {
            self.0 = score;
            true
        } else {
            false
        }
    }
}

pub fn high_score_path() -> PathBuf {
    if let Some(path) = std::env::var_os("XDG_DATA_HOME") {
        return PathBuf::from(path).join("neon_shooter_bevy").join("high_score.txt");
    }

    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home)
            .join(".local/share/neon_shooter_bevy")
            .join("high_score.txt");
    }

    PathBuf::from("high_score.txt")
}

pub fn load_high_score(path: &Path) -> u32 {
    fs::read_to_string(path)
        .ok()
        .and_then(|value| value.trim().parse().ok())
        .unwrap_or(0)
}

pub fn save_high_score(path: &Path, score: u32) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, score.to_string())
}

#[derive(Resource)]
pub struct FireRateTimer(pub Timer);

impl Default for FireRateTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            crate::config::DEFAULT_FIRE_RATE,
            TimerMode::Repeating,
        ))
    }
}

#[derive(Resource)]
pub struct EnemySpawnTimer(pub Timer);

impl Default for EnemySpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            crate::config::DEFAULT_WAVE_SPAWN_INTERVAL,
            TimerMode::Repeating,
        ))
    }
}

#[derive(Resource)]
pub struct PowerupSpawnTimer(pub Timer);

impl Default for PowerupSpawnTimer {
    fn default() -> Self {
        Self(Timer::from_seconds(
            crate::config::DEFAULT_POWERUP_INTERVAL,
            TimerMode::Repeating,
        ))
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

#[cfg(test)]
mod tests {
    use super::{HighScore, Language, load_high_score, save_high_score, WaveState};

    #[test]
    fn language_toggles_between_english_and_polish() {
        let mut lang = Language::default();
        assert_eq!(lang, Language::English);

        lang.toggle();
        assert_eq!(lang, Language::Polish);

        lang.toggle();
        assert_eq!(lang, Language::English);
    }

    #[test]
    fn high_score_updates_only_for_higher_scores() {
        let mut high_score = HighScore(10);

        assert!(!high_score.check_and_update(10));
        assert!(!high_score.check_and_update(5));
        assert!(high_score.check_and_update(11));
        assert_eq!(high_score.0, 11);
    }

    #[test]
    fn high_score_load_save_round_trip() {
        let path = std::env::temp_dir().join(format!(
            "neon_shooter_bevy_test_{}.txt",
            std::process::id()
        ));

        save_high_score(&path, 42).unwrap();
        assert_eq!(load_high_score(&path), 42);

        let _ = std::fs::remove_file(path);
    }

    #[test]
    fn missing_high_score_file_returns_zero() {
        let path = std::env::temp_dir().join("neon_shooter_missing_high_score.txt");
        let _ = std::fs::remove_file(&path);

        assert_eq!(load_high_score(&path), 0);
    }

    #[test]
    fn start_wave_sets_size_and_resets_progress() {
        let mut state = WaveState::default();
        state.consume_spawn();

        state.start_wave(3);

        assert_eq!(state.current_wave, 3);
        assert_eq!(state.wave_size, 9);
        assert_eq!(state.enemies_spawned, 0);
        assert_eq!(state.enemies_remaining, 9);
        assert!((state.spawn_interval - 2.8).abs() < 0.001);
    }

    #[test]
    fn consume_spawn_updates_remaining_and_spawn_limit() {
        let mut state = WaveState::default();

        for remaining in (0..state.wave_size).rev() {
            assert!(state.can_spawn_more());
            state.consume_spawn();
            assert_eq!(state.enemies_remaining, remaining);
        }

        assert!(!state.can_spawn_more());
    }

    #[test]
    fn wave_is_cleared_only_after_all_enemies_are_spawned_and_defeated() {
        let mut state = WaveState::default();

        assert!(!state.is_wave_cleared(0));

        for _ in 0..state.wave_size {
            state.consume_spawn();
        }

        assert!(!state.is_wave_cleared(1));
        assert!(state.is_wave_cleared(0));
    }

    #[test]
    fn spawn_interval_has_a_minimum() {
        let mut state = WaveState::default();

        state.start_wave(100);

        assert!((state.spawn_interval - 0.6).abs() < 0.001);
    }
}
