# Cadence 1.6.1

## New in 1.6.1

- **Word-by-word lyrics on far more songs.** Cadence now looks for word timings on every song (NetEase, and KuGou through lrcmux) before using Spotify's line-synced lyrics, so the lyrics page lights up word by word much more often. Lyrics saved from earlier versions are fetched again once.
- **New Now Playing side panel.** Bigger cover art, a bold title with a like button, and lyrics in a card tinted with the album's colour, with the current line in white.
- **No lyrics, centred player.** When a song has no lyrics, the cover, controls and progress move to the middle of the lyrics page.
- **Tidier sidebar header.** The Cadence logo and name sit on the left, back / forward on the right.
- **Smooth play button.** The play / pause disc is no longer jagged with Hardware acceleration off.
- **Karaoke button in every build.** The Karaoke button (or **K**) on the lyrics page switches to the stage view for any song with word-timed lyrics. It used to exist only in personal builds.
- **Check for updates.** Settings > Updates has a Check for updates button, so you no longer wait for the next launch to see whether there is a new version.
- **Timing buttons removed.** The -0.1s / +0.1s lyrics offset buttons are gone. Offsets you saved before still apply.

# Cadence 1.6

## What's new

- **New design, smoother animations.** A refreshed black-first look with consistent spacing, type and controls everywhere, and calmer, smoother transitions.
- **Faster loading.** Cadence opens straight into your last pages from disk and refreshes them once you're signed in.
- **Cover art and play buttons on every song.** Every song row shows its album art and a play button on hover, in playlists, albums, search and more.
- **Player bar links.** Click the song title to open its album, or any artist name to open that artist.
- **Smarter search with a Top result.** Results are ranked by what you're most likely looking for, with a large Top result to play right away.
- **Recently played plays the exact track.** Clicking a Recently played card plays the song you listened to, not just the playlist or album it came from.
- **Playlists search.** Search your playlists right from the sidebar.
- **Smart Autoplay.** When an album, playlist or your queue ends, Cadence keeps playing similar songs, and the player bar shows "Autoplaying similar songs". Turn it off in Settings > Playback.
- **In-app first-time setup.** A setup screen walks you through creating your Spotify app and pasting your Client ID, with a Copy button for the redirect address. No files or settings to edit by hand.
- **Listening stats and the Cadence profile are gone.** Both pages, the Most played shelf and the Private session switch are removed, and Cadence deletes the play history and profile it stored on your PC. Artist pages fall back to your Liked Songs when Spotify's popular tracks aren't available.
- **Auto-updates.** Settings > Updates tells you when a new version is out and installs it with one click, now or on the next restart. Your Client ID, sign-in and settings are kept.

## Fixed in 1.6

- **Picking up where you left off.** After a restart, Play resumes the song you were actually playing, also after search results, a sorted list, local files or playback moved over from another device. Seeking before that first Play now starts from where you seeked, in the mini player too.
- **Podcast progress.** Skipping from an episode to the next track no longer resets the episode's resume point.
- **Sleep timer.** "End of this track" now pauses at the end every time instead of sometimes cancelling itself.
- **Signing out.** Sign out now always sticks; a sign-in refresh finishing in the background can no longer sign you back in.
- **Starting offline.** Opening Cadence without internet no longer asks you to approve streaming again.
- **Playlist edits.** Changes to your playlists and library no longer come back after a restart.
- **Remove duplicates.** A dropped connection can no longer lose a song from the playlist; if one can't be put back, Cadence tells you which.
- **Safer updates.** From this version on, an update cut off halfway can no longer leave Cadence unable to start.
- **Search and lists.** "Load more" no longer adds the same results twice, and the Top result picture always matches the result while you type.
- **Bluetooth.** Reconnecting your headphones no longer pauses music you had already started again.

## Updating from 1.5 or earlier

Replace `cadence.exe` (or use Settings > Updates from 1.5 on). You stay signed in and nothing needs approving again.
