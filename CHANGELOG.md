# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [2.2.0] - 2026-12-16

### Added
- Max releases can now play in hi-res, 24-bit at up to 192 kHz (#94). Run `riptide --hires-login` once and sign in through your browser; Tidal then shows a "Page not found" page, and you paste its address back into the terminal. Until now every track played at 16-bit/44.1 kHz whatever your subscription, because Tidal serves hi-res only to its own apps and Riptide's regular sign-in uses a car-system client. The hi-res sign-in uses the official Android app's client, as python-tidal does, so Tidal could restrict it at any time; `riptide --device-login` switches back to the regular sign-in

### Changed
- Releases no longer include an Intel macOS binary (#99). Homebrew has stopped publishing ready-built Intel packages of mpv and chafa, so building one took hours and finally failed, and on an Intel Mac you already had to compile mpv yourself to run it. Intel Mac users can build Riptide from source; the README explains how. `install.sh` now says so on an Intel Mac instead of failing on a missing download, and an older Intel binary will report this release as having no download for it

### Fixed
- On macOS, the Next and Previous media keys and the Control Center buttons now move Now Playing and the queue along with the audio (#92). mpv was answering those keys itself and skipping to the track Riptide had already lined up, so the music changed while the title, lyrics and queue stayed on the old track. They now go through Riptide's own next, previous and pause, the same as `n`, `p` and space
- Cover art now sits snugly in its border on Home and in the artist, album and playlist views, and all four show it at the same size (#90). The border used to float clear of the picture, with a strip of blank space along one side, because the frame was sized on a guessed font shape and drawn with lines that run through the middle of their cells. Artist art was also stuck at a small fixed size while the others grew with the window. The frame now follows your terminal's real cell size as you resize, the art column no longer leaves an empty band beside it, and the artist's name moves into the bio's border so the bio gets more room.
- Playback no longer stops dead at the end of a track when the next one couldn't be loaded in advance, for example because the network dropped (#97). If your mpv config set `keep-open=yes`, mpv paused at the end of the track instead of telling Riptide it had finished, so the queue never moved on until you pressed `n`. Riptide now overrides that setting, so when a track ends it loads the next one itself.

## [2.1.0] - 2026-11-05

### Added
- A Theme row in `Shift+S` brings colour to the accents and the selection bar (#83). **Album** takes its colours from the playing track's cover and changes with every record. It picks a light or dark scheme from your terminal's background, and keeps the previous colours while the next cover loads rather than flashing back in between. The colours are saved with your queue, so they're back the moment Riptide reopens. Your terminal's background is never painted over. **Default** is the look Riptide has always had, and stays the default
- Ten themes that paint the whole window, background included (#84): Catppuccin Latte, Frappé, Macchiato and Mocha, Nord, Gruvbox Dark, Tokyo Night, Dracula, Rosé Pine and Cyberpunk. Pressing `Enter` on the Theme row now opens a picker. Type to narrow the list, and the window repaints as you move through it; `Enter` keeps the theme and `Esc` puts back the one you had. You can add your own themes as `.json` files in `~/.config/riptide/themes/`, using Catppuccin's colour names, so any Catppuccin palette can be copied in. A file that's missing a colour is skipped, and the picker says how many were.

### Fixed
- Tracks from albums with an animated cover now show their cover art while playing (#79). Tidal sends those albums a video cover beside the still one, and riptide was picking the video, which it can't draw, so the art stayed blank
- Following an artist from search now shows the ❤ beside them straight away (#81). The status line said you were following them, but the heart only appeared after a restart. Unfollowing had the same problem the other way round: the heart stayed
- The visualizer now lies flat while Riptide is paused or stopped (#87). CAVA listens to your whole output device, so with Riptide paused the spectrum kept dancing to a game, a video or anything else making sound. Other audio can still show up while Riptide is playing too

### Internal
- The log now says whether each track's lyrics were found, synced or not, and a lyrics request that fails (an expired session, a server error) is logged as a failure instead of passing for a track with no lyrics. Errors that only flashed in the status line, such as network failures and unreadable responses, are now logged too, as are failed cover art downloads, and every failed API request logs its HTTP status

## [2.0.0] - 2026-10-26

### Added
- Playlists can now be created and filled from riptide (#57, #71). Press `P` on any track — in your library, search, an album, an artist or the queue — to add it to one of your own playlists, or pick `+ New playlist…` to make one on the spot; `N` on the Playlists tab creates an empty one. New playlists are unlisted. If Tidal refuses a track, the status line says so, with Tidal's reason, instead of claiming it was added
- The Playlists tab labels every playlist as Yours, Tidal (curated by Tidal), User (made by someone else) or Mix, so the ones you can edit stand out (#71). The same label heads a playlist's own view
- Tracks can be removed from your own playlists (#72). Press `d` on a track in one of your playlists to take it out. If the playlist holds the track more than once, only the copy under the cursor goes. `d` on the Playlists tab still removes the playlist from your library, as before
- Your own playlists can be renamed and deleted (#73). Press `R` on one in the Playlists tab, or inside it, to edit its name in place. `D` deletes it from Tidal after asking first: only `y` goes ahead, and `n` or `Esc` backs out. Deleting closes any view of the playlist you had open. Playlists made by Tidal or by other people can't be renamed or deleted, and the status line says so
- Tracks in your own playlists can be reordered (#74). Press `m` on a track to pick it up, move it with `j`/`k` or the arrow keys, and press `Enter` to drop it; `Esc` puts it back where it was. If Tidal refuses the move, the playlist reloads, so what you see is always the order Tidal has. With Atmos off, a playlist that hides Atmos-only tracks can't be reordered until you show them, since a dropped track could otherwise land beside one you can't see
- A spectrum visualizer above the progress bar, driven by [CAVA](https://github.com/karlstav/cava) (#40). `v` cycles through six styles — Bars, Outline, Columns, Bricks, Dots and Butterfly — and `V` turns it off; it is also a row in `Shift+S`, and the choice is remembered between sessions. CAVA is optional and is only started while a style is on. If it is not installed or stops responding, the status line says so and `v` tries again, and playback carries on regardless. CAVA listens to your default output device, so the spectrum also moves for other audio playing on the machine. Thanks to @dghelm, who designed and built it
- Search has an Albums pane, so you can find a record by name instead of finding the artist and scrolling their discography (#55). It sits between Tracks and Artists in the `Tab` cycle. `Enter` opens the album, `a` / `Alt+a` queue it, `f` adds it to or removes it from your albums, and `c` copies its link. With Atmos off, albums Tidal holds only as an Atmos mix are left out, as they are everywhere else
- Seek from the keyboard (#58). `,` and `.` skip back and forward 5 seconds, `<` and `>` 30 seconds. They work everywhere, including while the queue is focused or the art is fullscreen. Seeking past the end of a track moves on to the next one. Until now only `playerctl` and other MPRIS clients could seek
- Repeat (#56). `Z` cycles between off, repeating the whole queue and repeating the playing track, and it is also a row in `Shift+S`. Repeating the queue goes from the last track back to the first without a gap, and repeating a track loops it gaplessly, scrobbling each play. `n` and `p` still skip to the neighbouring track, wrapping around the ends when the whole queue repeats. The queue's title shows `↻` or `↻¹` while repeat is on, the choice is remembered between sessions, and `playerctl loop` and desktop widgets can read and change it
- Riptide remembers your queue between sessions (#59). Quit with tracks lined up and the next launch brings back the queue, the track you were on and how far into it you were. It comes back stopped, never playing; press `Space` to pick up where you left off, or `n` / `p` to start from a neighbouring track instead. A shuffled queue comes back shuffled and can still be unshuffled. Clearing the queue before you quit means it starts empty

### Changed
- The now-playing bar grows and shrinks with the terminal instead of always taking 16 rows (#63). It takes a third of the height, so on a tall terminal the cover art is bigger and more lyrics fit beside it, up to a 30-row bar. On a short one, where the cover would only be a thumbnail, the bar drops the cover and lyrics and keeps just the track info, leaving the rest of the screen to the list
- The queue pane hides itself when the terminal is too narrow for it, instead of taking 26 columns the list needs (#65). Below 86 columns your track list keeps its artist column rather than shrinking to numbers and durations, and the queue comes back as soon as the terminal is wide enough again. Your queue setting is untouched; turning the queue on while the terminal is too narrow says so on the status line
- Riptide now looks for a new release every 10 minutes while it is open, not just once at startup, so a session left running for days still finds out when one comes out (#68). The footer says `Riptide vX.Y.Z available — press U to upgrade` in bold, instead of a dim `↑ vX.Y.Z — U` that was easy to miss among the keybind hints, and `Updated to vX.Y.Z — restart to finish` once it is installed. A check that fails, for instance while offline, keeps the notice up rather than clearing it
- Installs from a package manager now hear about new releases too (#68). They never checked before, since riptide cannot update them itself; now the footer names the tool that can — `update with your AUR helper`, `update with dnf`, `update your flake input` or `update with cargo install` — and `U` says the same rather than opening the installer
- The progress bar is a steady line rather than a sine wave. The old wave moved at the same pace whatever was playing, so it looked like a visualizer without being one

### Fixed
- `Space` did nothing once the queue had played to the end or been stopped from a desktop widget. It now starts the queue's current track again, as MPRIS Play already did
- On Fedora, a COPR install of riptide was treated as one it could update itself (#68). Riptide recognised only pacman, Nix and Cargo installs, so it offered `U` and would have tried to replace `/usr/bin/riptide` behind dnf's back. It now asks rpm who owns the binary and leaves updates to `dnf upgrade`. Package ownership is also checked in the C locale now, so a pacman or rpm answer in another language can no longer be mistaken for an unclear one
- Lyrics now fill the space beside the cover art instead of three rows at its foot, showing several lines either side of the one being sung. Long lines were also cut off mid-word: the lyrics were squeezed in from both sides by the cover's width, leaving well under half the bar. They now use everything to the right of the cover, a current line too long for that wraps onto a second row, and the lines around it end in `…` rather than being sliced

### Internal
- CI builds the Nix flake far less often and far faster (#62). It no longer runs twice for every push to a branch with an open PR, a newer push cancels the run it supersedes, and the Nix store is cached so the dependency tree is rebuilt only when `flake.lock` or `Cargo.lock` changes. Every commit on master still has its flake built, so a release cannot ship unbuildable on Nix again (#60)
- `cargo clippy` runs clean, so a new warning stands out instead of disappearing among 130 old ones (#77). The playlist parser returns named fields instead of a five-value tuple, which mixes had been reading in a different order

## [1.6.0] - 2026-10-12

### Added
- A settings modal on `Shift+S`, covering Dolby Atmos, shuffle, the queue panel, volume and Last.fm scrobbling, over a read-only summary of the signed-in account. Everything in it was previously either a keybind you had to know about or a line in the config file
- Dolby Atmos is now a setting rather than something that happened to you. Riptide sends `immersiveaudio` with every stream request, so an Atmos release plays as its stereo FLAC master by default and as the Atmos mix when you turn it on. Toggling applies from the next track; the one playing keeps the stream it already resolved
- With Atmos off, releases Tidal holds only as an Atmos mix are hidden, the way the official apps hide them. They would otherwise sit in your lists wearing an `ATMOS` badge and play as ordinary stereo FLAC — and next to the catalogue's separate stereo release, which is what you actually want. Releases that carry both mixes stay, badged for the mix you will get. Turning Atmos back on brings them back immediately, without reloading anything, and re-runs the search you are looking at

### Changed
- Atmos releases now play the stereo FLAC master unless Atmos is turned on. Riptide never sent `immersiveaudio`, and Tidal defaults it to on, so these releases were served E-AC-3 — which mpv decodes to the 5.1 core, a lossy downmix on a two-speaker setup. If you want the Atmos mix back, it is the first row of `Shift+S`
- Last.fm scrobbling can be turned on and off without restarting

### Fixed
- Installing with Nix failed to build, stopping at `include_bytes!` with a missing `assets/wave-logo-320-transparent.png` (#60). The flake narrowed its source to Rust and Cargo files before handing it to the compiler, which threw away the fallback cover art riptide embeds for tracks with no artwork. Thanks to @Deluxo for the report and for working out the fix
- Quitting with `q` never finished when Last.fm was not set up. The screen came back but the shell prompt did not, and riptide sat pinning one CPU core until it was killed (#61). With no Last.fm credentials the scrobbler sat in a loop whose only job was to throw away incoming messages, and it ignored those channels closing on the way out — a closed channel reports itself empty instantly and forever, so the loop spun rather than ending, and riptide waits on that thread before it exits. Anyone who had configured Last.fm never saw it. Thanks to @joshbmarshall for the report and for tracking down the cause
- Playback stopped with `No stream available for "…"` once riptide had been open for about four hours — most often noticed after leaving it paused for a while and coming back to find the rest of the queue dead. Tidal's access tokens last four hours and riptide only ever got one, at startup, so every stream request after that came back "token expired". It now renews the token as it approaches expiry, for streaming and for everything else, so a session can stay open as long as you like
- A rejected session was reported as though the track were at fault. The quality fallback chain treated an expired token the same as a tier the account is not entitled to, so it retried the other two qualities and then blamed the track by name, while the real reason appeared only in a debug-level log line that the default settings do not record. An authentication failure now says so and stops
- An artist's albums, EPs, singles and top tracks were drawn straight from the backing list rather than the rows on screen. Nothing could narrow those lists before, so it never showed; hiding Atmos releases would have made the list draw rows its own header did not count
- Resolving an Atmos track took three requests to Tidal instead of one. The first returned the Atmos stream, which was rejected for not being FLAC and re-requested twice over before the lowest tier accepted the identical stream

### Internal
- CI now builds the Nix flake. Nothing did before, so the flake could break while `cargo build` stayed perfectly green — which is exactly how 1.5.0 came to be tagged unbuildable on Nix

## [1.5.0] - 2026-09-10

### Added
- `a` on an album or playlist row queues the whole thing, and `Alt+a` puts it next (#54). Works from the Albums and Playlists tabs, playlist search results, and an artist's albums, EPs and singles — a track row still queues just that track. Queue several in a row and they land in the order you pressed them however the responses come back, and a long playlist is fetched a page at a time until all of it is in. Thanks to @joshbmarshall for the suggestion
- `Alt+f` adds the playing track to your favorites from anywhere in the app. A bare `f` acts on the row under the cursor, so favoriting what you were actually listening to meant finding it in a list first — and it need not be in the list you are looking at, or on screen at all. Press it again to remove, which `u` still undoes. In the queue a bare `f` keeps its old meaning of the row under the cursor
- `Alt+a` queues a track to play after the current one instead of at the end (#53). Pressing it on several tracks in turn keeps them in the order you pressed them, rather than each one jumping ahead of the last. Available anywhere a plain `a` queues a track. Thanks to @joshbmarshall for the suggestion

### Fixed
- Pressing `a` in the moment between starting a track and it beginning to play replaced the whole queue with that one track. The check for "nothing is playing yet" read the current track, which stays unset until Tidal returns a stream URL, rather than the queue itself

## [1.4.1] - 2026-09-10

### Fixed
- Building from source in a terminal could fail in the test suite, which broke `paru`/`makepkg` installs of 1.4.0. The Home tab's art frame is laid out in whole cells against the terminal's real font metrics, so it can only be square to within one cell — but its test asserted square to the *pixel*. That holds only at an exactly 1:2 cell ratio, which is what a build server sees, because with no terminal to answer the query the image library falls back to a 10x20 default. A terminal reporting 9x20 produced a frame 279x280 px and failed. The test now allows the sub-cell difference that is unavoidable, and runs against fixed cell sizes rather than whatever the build machine reports

## [1.4.0] - 2026-09-09

### Added
- Self-update for binaries installed via `install.sh` or a manual release download. The player checks GitHub Releases shortly after startup; when a newer version exists the footer hints at it and `U` opens a dialog to download, verify the SHA-256 checksum, and install it atomically. A failed check can be retried from the dialog (`u`). Pacman/AUR, Nix and Cargo installs are left to their own package manager. Also available headless as `riptide update`
- Fullscreen album-art mode with `Shift+A`, on-demand high-resolution covers, and a compact playback HUD
- The help modal filters as you type. Its list had grown past what one screenful shows, so finding a binding meant scrolling the whole thing; a search line at the top now matches on key, action and section name, highlights the hit in each row and counts what is left. `Esc` clears the filter, or closes the modal when there is nothing to clear. Thanks to @Nichokas (#35)

### Changed
- `j` and `k` type into the help modal instead of scrolling it, now that it has a filter box of its own — the same rule the search box, the filter box and the command palette already followed. The arrow keys, `PageUp` and `PageDown` still scroll it

### Fixed
- The selected row was unreadable on light terminal themes. Its background has to be a fixed dark blue — a palette entry would follow the terminal's theme and could land anywhere — but the text over it was palette index 15, which a light theme remaps to its own *dark* foreground, leaving dark text on a dark bar. Every colour drawn over a selection is now true colour to match
- The quality badge punched an eight-column hole through the middle of the highlighted row. Each cell of a row is padded to its own width in its own style, and the badge's style carried no background, so it painted that padding in the terminal's colour — whether or not the track had a badge to show
- The library list and the queue could both draw a cursor at once, so neither looked like the pane the keys went to. Only the focused pane draws one now, and the queue marks it with the same filled bar as the library instead of a single column of border colour
- The queue's divider and title were a fixed dark grey, which on a light terminal read stronger than the focused accent and inverted the signal they exist to give. Both now use palette colours that track the theme

### Fixed
- Closing the terminal window, or stopping Riptide with `systemctl stop` or a Ctrl+C from another shell, lost the session's preference changes — sorts, volume, queue visibility. Those are only written on the way out, and a signal skipped that path entirely. A second signal still forces an immediate exit, and the config is now written through a temporary file, so being cut off mid-write can no longer cost you the saved login

## [1.3.0] - 2026-08-19

### Added
- `j` and `k` move down and up in every list — the tabs, the detail views, the queue, the help modal and the pickers. `h` and `l` already moved between panes, so the same hand now moves within one (#37). They stay ordinary letters inside the search box, the filter box and the command palette
- Volume, seek, shuffle and stop now work from desktop media widgets and `playerctl`, alongside the play/pause and skip controls that already did. Thanks to @dghelm (#49)
- The now-playing bar reports the bit depth and sample rate Tidal actually delivered, next to the quality badge. The badge describes the catalogue; the two differ whenever the client is not entitled to the advertised tier, which is why a `MAX` release can still arrive as 16-bit/44.1 kHz

### Changed
- The Home tab is a carousel. Its three sections used to split the tab in thirds regardless of content, so "New Releases" and "Daily Discovery" — one mix each — each owned a third of the screen while the eight daily mixes were squeezed into what was left. One section now fills the tab, the strip along the top names all three with their counts, and `←`/`→` switches between them, which is what the layout implied all along. Each section also shows its own cover art and its own loading state, instead of the whole tab waiting on the slowest of the three
- List rows are laid out in columns: title, artists, then duration, quality badge and favourite marker. Nothing truncated before, so the terminal clipped rows at the right edge and a long title pushed the metadata off the screen entirely. The metadata now stays put and only the text ellipsizes, the artist column stepping aside first on a narrow terminal. The row under the cursor scrolls its text if it does not fit

### Fixed
- Tracks credited to more than one artist listed only the first. Every list parser dropped the rest of the `artists` relationship, so a collaboration or a feature showed a single name — and `g` could not reach the other artists, because the picker only appears when a track has more than one
- Mix playlists showed "0 tracks". Tidal sends no item count for them at all, and the missing value was being rendered as zero rather than left out
- The Search tab's playlist results showed no favourite marker, so saved and unsaved playlists looked identical
- The command palette was unusable while the queue had focus: `:` opened it, but everything typed afterwards went to the queue, where `c` copied a link and `d` removed a track
- Album art on the now-playing bar could vanish when a track without a cover started, and stayed gone for the rest of the queue. Thanks to @dghelm (#49)
- Play from a stopped state could restart the current track instead of resuming it, if a media key repeated or a desktop sent the command twice
- Sign-in failures now say what Tidal actually reported instead of only the HTTP status. Credentials from the Tidal developer portal cannot drive the device-login flow at all, and that case now says so rather than failing with a bare `400 Bad Request`

### Internal
- Listing the Playlists tab no longer fetches every playlist's full track list to display their names — 320 KB and three quarters of a second became 26 KB. The request that did it was also redundant: everything it returned was refetched by a second call that pages correctly, and it stopped at 20 playlists
- The tab strip shared by the artist, search and Home views is one helper rather than two copies, and every list row goes through one of four row builders instead of being assembled by hand in twelve places
- Truncation is measured in display columns rather than characters, so CJK titles and emoji no longer misalign the columns around them

## [1.2.0] - 2026-08-18

### Added
- Press `u` to undo the last thing you removed from your library — a track, artist, album or playlist. The undo stays available until the next removal rather than expiring with the message, so it still works if you only notice the mistake minutes later. Note that Tidal stamps a fresh "added" date on the way back in, so a restored item sorts as newly added rather than returning to its old position
- Dolby Atmos tracks and albums now show an `ATMOS` badge. They previously showed no quality badge at all: Tidal frequently tags them `DOLBY_ATMOS` with no `LOSSLESS` alongside, and the badge only looked for the lossless tags

### Changed
- Removing something from your library moved from `f` to `d`, matching what `d` already does in the queue. In the Tracks, Artists, Albums and Playlists tabs every row is by definition already saved, so `f` there could only ever remove — which people were firing by accident with a finger resting on the key (#39). `f` still favorites, follows and saves everywhere it can actually add something, and in the library tabs it now points you at `d` instead

### Internal
- The identical quality-badge implementations on tracks and albums collapsed into one helper
- Dropped the `audioQuality` field from tracks and albums along with the MQA and 320 badges that read it. The v2 API never sends it, so those badges could not fire; the stream endpoint's own `audioQuality`, which is still live, is untouched

## [1.1.1] - 2026-08-18

### Fixed
- The Albums and Playlists tabs stopped at the first page, showing about 20 entries however large the library was. Albums synthesised a total from the page it had just received, which made the list look complete as soon as one page arrived, and the cursor for the next page was a path being used as a URL; Playlists fetched a single page and discarded the cursor entirely
- A track that appeared twice in a row in the queue restarted from the beginning over and over, and the repeated stream requests eventually drew a "429 Too Many Requests" from Tidal. Stream URLs are matched by track id, so the prefetch for the second copy was mistaken for a request to play the first. Queueing the track that is already playing triggered this too (#43)
- Tracks that Tidal reports more than once in your favorites are now listed once. Libraries imported from another service can end up with repeated entries (#43)

### Internal
- Logs are readable again. A bare `RIPTIDE_LOG_LEVEL` now applies to riptide alone, so a debug log is no longer a quarter connection-pool chatter from an HTTP dependency, and the per-object parser lines that made up another third are gone. `info` reports what loaded and every track as it starts; anomalies that explain a bug report — duplicate entries, missing references, mpv disagreeing with the queue — are warnings instead of being buried in debug
- A failed AUR or COPR publish now fails the release run instead of being tolerated

## [1.1.0] - 2026-08-17

### Added
- Filter the Tracks, Artists, Albums and Playlists tabs by pressing `/` and typing. Tracks match on title or artist, the other tabs on name. The active filter is named in the list header (`Tracks (3 of 214) · A-Z · /ts`), `Enter` keeps it applied so you can navigate the narrowed list, and `Esc` clears it

### Changed
- The command palette moved from `/` to `:`, freeing `/` for filtering. `/` already opened the search box on the Search tab, so it now means "find something here" nearly everywhere

### Fixed
- The Now Playing bar — title, album art, details and lyrics — could describe a different track than the one actually playing. Toggling shuffle removed the wrong entry from mpv's playlist, which made mpv jump to the next track without telling the app. It only happened once a track had advanced on its own, because skipping with next/previous silently repaired it
- Pressing shuffle while a track was ending could hand playback to a different track, again leaving Now Playing behind. Clearing the queued-up next track before its replacement was ready left mpv with nothing to play, and a file handed to an empty mpv playlist starts playing rather than waiting its turn
- Turning shuffle off discarded every track queued since it was turned on, and could leave the selection pointing at a different track than the one playing
- Starting a new album or playlist while shuffle was on left the previous playlist still loading pages into the queue

### Internal
- The app now tracks what mpv actually has queued and re-syncs when the two disagree, instead of assuming mpv followed along. mpv's playlist is append-only with a moving position, so the old fixed-index removal hit the playing entry once anything had advanced
- Removing an item from a library list goes through one helper rather than three near-identical copies, and the blinking input cursor is defined once instead of in every text box

## [1.0.1] - 2026-08-14

### Fixed
- Favorite tracks could appear twice once you scrolled near the end of the Tracks tab. Reaching the end re-requested the collection, and because that request always fetches everything from the start, the whole list was appended a second time
- Quality badges (MAX / HI-FI) were missing throughout the Tracks tab. The favorites parser still read `audioQuality`, a v1 field name the v2 API never sends; it now reads `mediaTags` like every other parser
- The placeholder logo only appeared when running from a source checkout. It was loaded from `assets/` via a path relative to the working directory, so an installed binary silently showed nothing; it is now embedded in the binary

### Internal
- Removed scroll-triggered loading. Every list already loads in full before it reaches the UI, so `should_load_more()`, `check_load_more()` and the per-list `load_more_*` helpers were dead weight that could still fire and duplicate data
- Dropped `offset` and `limit` from API requests and request types — the Tidal v2 API ignores both, and `offset=0`, `offset=20` and no offset all return identical pages
- Formatted the codebase with rustfmt, added a CI lint job that fails on unformatted code, and bundled an opt-in pre-commit hook (`git config core.hooksPath .githooks`)
- Bumped `softprops/action-gh-release` to v3 for the Node 24 Actions runtime

## [1.0.0] - 2026-08-13

The Tidal API migration is complete: every endpoint that can use the v2 API now
does. Stream URLs remain on v1 permanently — the v2 equivalent serves
DRM-encrypted media that mpv cannot play. See the note on `get_stream_url`.

### Added
- Sort order, volume, shuffle state and queue visibility now persist across restarts, in a new `prefs` block in `config.json`
  (the Tracks sort is stored as `tracks_sort`)
- The active sort is shown in each list header, and the sort palette opens on the sort already applied
- `t` shows/hides the queue panel; hiding it gives the content list the full width
- Favorite indicator on search artist results

### Changed
- Tabs moved from the left sidebar to a strip across the top, with the active tab boxed
- Album art moved into the now-playing bar above the track info, and is substantially larger
- Lyrics now sit directly above the waveform
- The search box only opens automatically when there are no results, so results survive leaving and returning to the tab; `Esc` closes the box rather than switching tab, and `Tab` keeps working while it is open
- Global keybinds (transport, volume, tabs, help) now work while the queue is focused
- Track lists number from 1 rather than 0
- The "Favorites" tab is now called "Tracks", and its command palette entry is now `tracks` (previously `favorites`)
- Album, track and artist favorites, lyrics, and search all moved to the v2 API

### Fixed
- Cursor lag and waveform stutter in the artist, album and playlist views, caused by rebuilding the terminal image protocol every frame
- Playlist detail showed 0 tracks: the count read a v1 field name the v2 API never sends, and the pagination response then overwrote it
- Sorting playlists by Last Added did nothing, because `addedAt` was discarded during parsing
- A sort restored from preferences is now applied when data arrives, not only when picked

### Internal
- `client.rs` (3,604 lines) split into ten domain modules, each owning its own requests and parsers
- `ui.rs`, `events.rs`, `app/state.rs` and `api/mod.rs` similarly split; the largest file in the crate dropped from 3,604 lines to 702

## [0.13.0] - 2026-08-11

### Added
- Favorite track indicator (filled heart ❤) displayed next to all favorited tracks across views
- Track counts now displayed in Favorites and Playlist detail headers for consistency

### Fixed
- Fixed duplicate track counts appearing in album and playlist detail headers

## [0.12.2] - 2026-08-11

### Fixed
- Fixed Home tab mixes (New Releases, Daily Mixes, Discovery) now show cover art and descriptions
- Fixed track count displaying correctly in mix detail panes
- Added synchronized loading for Home tab sections with loading animation in title

## [0.12.1] - 2026-08-11

### Fixed
- Reduced default logging level from debug to warn for cleaner output on installed binaries

## [0.12.0] - 2026-08-11

### Added
- Search endpoints now use v2 API with cursor-based pagination
- Modularized search and playlist functionality into dedicated modules for better code organization
- Page Up/Down support for faster navigation through lists
- Dynamic page loading for search results when cursor approaches end of list
- Startup log banner for app initialization
- Streaming buffer to reduce stuttering over mobile data

### Changed
- Improved logging clarity while reducing verbosity
- More natural scrolling behavior when navigating upwards
- Better pagination handling to prevent duplicate data fetches

### Fixed
- Toast messages now display for exactly 5 seconds instead of 20+ seconds (switched from tick-based to wall-clock timing)
- Removed ineffective retry logic from stream URL resolution
- Fixed excessive polling of favorites after each API response
- Fixed stale position/duration data persisting between tracks
- Fixed lossless audio streaming with corrected quality validation
- Improved HTTP authentication for FLAC streaming

## [0.11.0] - 2026-08-05

### Added
- New Home tab to display New Arrivals, Mixes, and Daily Discovery

### Changed
- Playlists now use v2 API for better support.
- Pagination now fetches next page of tracks only once when approaching end of list.

## [0.10.0] - 2026-08-04

### Added
- LastFM scrobbling support. Check out [the README](https://github.com/fezzik-the-giant/riptide#lastfm-scrobbling) for more information.

## [0.9.0] - 2026-08-03

### Added
- Automated install script

### Changed
- README to include instructions for automated install

## [0.8.0] - 2026-08-03

### Added
- Structured logging and ability to change logging level through environment variable

### Changed
- Replaced image rendering logic with [ratatui-image](https://crates.io/crates/ratatui-image) to include Sixel support
- Riptide now detects your terminal graphics protocol and renders image accordingly through Kitty, Sixel, or halfblock

## [0.7.3] - 2026-07-27

### Changed
- Updated styling of Queue items to be more legible and easier to distinguish.

## [0.7.2] - 2026-07-23

### Changed
- Merged Github Actions so AUR and Github Releases run in one job in parallel

## [0.7.1] - 2026-07-23

### Added
- Github Action to build binaries for Linux and MacOS and create Github Releases
- Changelog to keep track of changes -> used as release notes in Github Release

### Changed
- Updated README to include information on installing from Release binaries

## [0.7.0] - 2026-07-23

### Added
- Artist navigation: Press 'g' on any track to navigate to artist page
- Multi-artist support: If a track has multiple artists, a modal lets you select which artist to visit
- Track display now shows all artists instead of just the primary artist

### Fixed
- Quality badge alignment in track listings (badges now appear at end of line)

## [0.6.2] - 2026-07-23

### Added
- Artist Tab carousel styling with block rendering
- Artist detail now shows EPs and Singles in addition to Albums
- Share link copy functionality for tracks and albums (keybinds 'c' and 'C')

### Changed
- Updated artist view carousel styling to better indicate tab options
- Quality badges now display on all tracks

### Fixed
- Missing field from Track struct initializer
- Help modal now displays all keybinds accessibly

## [0.6.1] - 2026-07-15

### Added
- Volume control with keybinds ('+'/'-' for volume up/down)
- Help modal showing all available keybinds (press '?')
- Sorting by artist for albums and favorites

### Changed
- Improved keybind clarity and simplified controls

### Fixed
- Keybind display overflow at bottom of screen
