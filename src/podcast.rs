//! Podcasts: episode playback with resume, progress saving, mark played, and playback speed
//! (local time-stretching in the audio sink, episodes only).

use crate::db;
use crate::{MainWindow, Playback};
use slint::ComponentHandle;
use std::sync::Mutex;

/// (uri, duration) of the episode playing now, if any.
static CURRENT: Mutex<Option<(String, u32)>> = Mutex::new(None);

/// Plays an episode from where it was left off (local progress, else from the start).
pub fn play_episode(uri: &str, duration_ms: u64) {
    crate::queue::forget_restore();
    let resume = db::episode_progress(uri).filter(|p| !p.2).map_or(0, |p| p.0.max(0) as u32);
    // Within the last 30 s counts as finished: start over.
    let resume = if duration_ms > 0 && resume as u64 + 30_000 >= duration_ms { 0 } else { resume };
    crate::with_player(|p| p.load(uri, librespot_connect::PlayingTrack::Index(0), resume, true));
}

/// Track change, on the player event loop: remember the episode (or none) before the next
/// position update is handled. The UI-thread `on_track` runs later, after the new track's first
/// `Playing` event may already have been saved as progress of the episode before it.
pub fn track_changed(uri: &str, duration_ms: u32) {
    let episode = uri.starts_with("spotify:episode:");
    *CURRENT.lock().unwrap_or_else(|e| e.into_inner()) = episode.then(|| (uri.to_string(), duration_ms));
}

/// Track change (UI thread): apply the speed.
pub fn on_track(ui: &MainWindow, uri: &str) {
    let episode = uri.starts_with("spotify:episode:");
    let pb = ui.global::<Playback>();
    pb.set_is_episode(episode);
    let speed = if episode { crate::prefs::get("podcast_speed").as_f64().unwrap_or(1.0) as f32 } else { 1.0 };
    apply_speed(ui, speed);
}

/// Position updates (pause, seek, periodic): saves progress, marks played near the end.
pub fn on_position(position_ms: u32) {
    if let Some((uri, position_ms, dur, played)) = progress(position_ms) {
        std::thread::spawn(move || db::set_episode_progress(&uri, position_ms as i64, dur as i64, played));
    }
}

/// The progress row a position update writes: (episode, position, duration, played).
fn progress(position_ms: u32) -> Option<(String, u32, u32, bool)> {
    let (uri, dur) = CURRENT.lock().unwrap_or_else(|e| e.into_inner()).clone()?;
    let played = dur > 0 && position_ms.saturating_add(30_000) >= dur;
    Some((uri, position_ms, dur, played))
}

thread_local! {
    /// Saves the episode position every 15 s. Runs only while an episode is playing: with music
    /// or nothing playing, no timer exists.
    static SAVER: slint::Timer = slint::Timer::default();
}

/// Playback started or stopped (UI thread).
pub fn set_saving(ui: &MainWindow, playing: bool) {
    let on = playing && ui.global::<Playback>().get_is_episode();
    SAVER.with(|t| {
        if !on {
            return t.stop();
        }
        if t.running() {
            return;
        }
        let weak = ui.as_weak();
        t.start(slint::TimerMode::Repeated, std::time::Duration::from_secs(15), move || {
            if let Some(ui) = weak.upgrade() {
                // The bar's position belongs to the track the UI shows: skip while a track change
                // is on its way to the UI.
                let shown = ui.global::<crate::Browse>().get_current_uri();
                let same = CURRENT.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|(u, _)| u.as_str() == shown.as_str());
                if same {
                    on_position(ui.global::<Playback>().get_position_ms().max(0) as u32);
                }
            }
        });
    });
}

fn apply_speed(ui: &MainWindow, speed: f32) {
    let speed = speed.clamp(0.5, 2.0);
    crate::audio::set_speed(speed);
    crate::lyrics_view::set_rate(speed);
    ui.global::<Playback>().set_speed(speed);
}

/// Speed menu: remembered for podcasts; music always plays at 1×.
pub fn set_speed(ui: &MainWindow, speed: f32) {
    crate::prefs::set("podcast_speed", serde_json::json!(speed));
    if ui.global::<Playback>().get_is_episode() {
        apply_speed(ui, speed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Skipping from an episode to a song: the song's first position update must not be saved as
    /// the episode's progress (it reset the resume point and the played mark).
    #[test]
    fn position_after_a_track_change_belongs_to_the_new_track() {
        let ep = "spotify:episode:e";
        track_changed(ep, 3_600_000);
        assert_eq!(progress(1_200_000), Some((ep.to_string(), 1_200_000, 3_600_000, false)));
        assert_eq!(progress(3_590_000).map(|p| p.3), Some(true));
        track_changed("spotify:track:t", 200_000);
        assert_eq!(progress(0), None);
    }
}
