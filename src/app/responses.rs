// SPDX-License-Identifier: GPL-3.0-or-later
// Copyright (C) 2025 Fezzik the Giant

use super::{App, QueueSource, StatusLevel, View};
use crate::api::models::*;
use crate::api::{ApiRequest, ApiResponse};
use crate::player::{MediaKey, PlayerCmd, PlayerEvent};

impl App {
    pub fn handle_api_response(&mut self, resp: ApiResponse) {
        match resp {
            ApiResponse::Artists(items, total) => {
                self.artists.append(items, total);
                self.artists.exhausted = true;
                self.sort_artists();
                self.rebuild_favorite_artist_ids();
            }

            ApiResponse::FavAlbumsPage { albums, next_url } => {
                let existing_ids: std::collections::HashSet<u64> =
                    self.fav_albums.items.iter().map(|a| a.id).collect();
                let unique: Vec<Album> = albums
                    .into_iter()
                    .filter(|a| !existing_ids.contains(&a.id))
                    .collect();
                self.fav_albums.append_page(unique, next_url);
                self.sort_fav_albums();
                self.rebuild_favorite_album_ids();
                if !self.fav_albums.exhausted {
                    self.load_fav_albums();
                }
            }

            ApiResponse::AlbumFavorited { album_id } => {
                self.favorite_album_ids.insert(album_id);
                self.fav_albums.items.clear();
                self.fav_albums.pagination_cursor = None;
                self.fav_albums.exhausted = false;
                self.load_fav_albums();
            }

            ApiResponse::AlbumUnfavorited { album_id } => {
                self.fav_albums.remove_where(|a| a.id != album_id);
                self.favorite_album_ids.remove(&album_id);
            }

            ApiResponse::PlaylistSaved => {}

            ApiResponse::PlaylistRemoved { uuid } => {
                self.playlists.remove_where(|p| p.uuid != uuid);
                self.favorite_playlist_ids.remove(&uuid);
            }

            ApiResponse::OwnedPlaylists(ids) => self.owned_playlist_ids = ids,

            ApiResponse::OwnedPlaylistsFailed(msg) => self.set_status(
                format!("Couldn't load your playlists, so editing is off: {msg}"),
                StatusLevel::Error,
            ),

            ApiResponse::PlaylistCreated { playlist, then_add } => {
                self.on_playlist_created(playlist, then_add)
            }

            ApiResponse::AddedToPlaylist {
                playlist,
                track,
                outcome,
            } => self.on_added_to_playlist(playlist, track, outcome),

            ApiResponse::RemovedFromPlaylist {
                playlist,
                track,
                item_id,
            } => self.on_removed_from_playlist(playlist, track, item_id),

            ApiResponse::PlaylistItemMoved { playlist, track } => {
                self.on_playlist_item_moved(playlist, track)
            }

            ApiResponse::PlaylistItemMoveFailed {
                playlist,
                track,
                error,
            } => self.on_playlist_item_move_failed(playlist, track, error),

            ApiResponse::PlaylistRenamed { playlist, name } => {
                self.on_playlist_renamed(playlist, name)
            }

            ApiResponse::PlaylistDeleted { playlist } => self.on_playlist_deleted(playlist),

            ApiResponse::Playlists(items, total) => {
                // A playlist created while this load was in flight is already
                // listed locally, and Tidal has put it in the collection too.
                let items = items
                    .into_iter()
                    .filter(|p| !self.playlists.items.iter().any(|q| q.uuid == p.uuid))
                    .collect();
                self.playlists.append(items, total);
                self.sort_playlists();
                self.rebuild_favorite_playlist_ids();
            }

            ApiResponse::Favorites(items, _total) => {
                // Tidal can hand back the same track more than once — reported by
                // users whose library was imported from another service. Showing
                // both is confusing on its own, and adjacent duplicates used to
                // send playback into a restart loop. The albums path already
                // collapses its collection the same way.
                let received = items.len();
                let mut seen = std::collections::HashSet::new();
                let items: Vec<Track> = items.into_iter().filter(|t| seen.insert(t.id)).collect();
                if items.len() < received {
                    tracing::warn!(
                        "Tidal returned {} duplicate favourite track entries ({} unique of {})",
                        received - items.len(),
                        items.len(),
                        received
                    );
                }
                let total = items.len() as u32;
                self.favorites.append(items, total);
                self.favorites.exhausted = true;
                self.sort_favorites();
                self.rebuild_favorite_track_ids();
            }

            ApiResponse::ArtistTopTracks { artist_id, tracks } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                {
                    let n = tracks.len() as u32;
                    let total = detail.tracks.total.max(n);
                    detail.tracks.append(tracks, total);
                    detail.tracks.exhausted = true;

                    if detail.albums.items.is_empty() && !detail.albums.loading {
                        let artist_id = detail.artist.id;
                        detail.albums.loading = true;
                        let _ = self.api_tx.send(ApiRequest::LoadArtistAlbums { artist_id });
                    }
                    if detail.eps.items.is_empty() && !detail.eps.loading {
                        let artist_id = detail.artist.id;
                        detail.eps.loading = true;
                        let _ = self.api_tx.send(ApiRequest::LoadArtistEPs { artist_id });
                    }
                    if detail.singles.items.is_empty() && !detail.singles.loading {
                        let artist_id = detail.artist.id;
                        detail.singles.loading = true;
                        let _ = self
                            .api_tx
                            .send(ApiRequest::LoadArtistSingles { artist_id });
                    }
                }
            }

            ApiResponse::ArtistAlbums { artist_id, albums } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                {
                    let n = albums.len() as u32;
                    let total = detail.albums.total.max(n);
                    detail.albums.append(albums, total);
                    detail
                        .albums
                        .items
                        .sort_by(|a, b| b.release_date.as_deref().cmp(&a.release_date.as_deref()));
                    detail.albums.exhausted = true;
                }
            }

            ApiResponse::ArtistEPs { artist_id, albums } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                {
                    let eps: Vec<Album> = albums
                        .into_iter()
                        .filter(|a| a.number_of_tracks.unwrap_or(0) >= 3)
                        .collect();
                    let n = eps.len() as u32;
                    let total = detail.eps.total.max(n);
                    detail.eps.append(eps, total);
                    detail
                        .eps
                        .items
                        .sort_by(|a, b| b.release_date.as_deref().cmp(&a.release_date.as_deref()));
                    detail.eps.exhausted = true;
                }
            }

            ApiResponse::ArtistSingles { artist_id, albums } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                {
                    let singles: Vec<Album> = albums
                        .into_iter()
                        .filter(|a| a.number_of_tracks.unwrap_or(0) <= 2)
                        .collect();
                    let n = singles.len() as u32;
                    let total = detail.singles.total.max(n);
                    detail.singles.append(singles, total);
                    detail
                        .singles
                        .items
                        .sort_by(|a, b| b.release_date.as_deref().cmp(&a.release_date.as_deref()));
                    detail.singles.exhausted = true;
                }
            }

            ApiResponse::AlbumLoaded { album } => {
                let album_id = album.id;
                let cover = album.cover.clone();
                tracing::debug!("AlbumLoaded album_id={}, cover={:?}", album_id, cover);

                if let Some(View::Album(detail)) = self.view_stack.last_mut()
                    && detail.album.id == album.id
                {
                    detail.album = album.clone();
                    if let Some(cover_url) = cover.clone() {
                        detail.art_loading = true;
                        let _ = self.api_tx.send(ApiRequest::FetchAlbumArt {
                            album_id,
                            cover_id: cover_url,
                        });
                    }
                }

                // Also handle when album is loaded for now_playing track (from fetch_now_playing_art)
                if self.now_playing.is_current_album(album_id) {
                    if let Some(cover_url) = cover {
                        if self.now_playing.presentation_art_discovering_cover() {
                            self.now_playing.finish_presentation_art_load();
                        }
                        self.now_playing.set_art_source(Some(cover_url.clone()));
                        self.now_playing.art_loading = true;
                        let _ = self.api_tx.send(ApiRequest::FetchAlbumArt {
                            album_id,
                            cover_id: cover_url,
                        });
                        if self.art_fullscreen {
                            self.fetch_presentation_art();
                        }
                        self.push_mpris_state();
                    } else if self.now_playing.art_source.is_none() {
                        self.set_album_art(None);
                        self.now_playing.art_loading = false;
                        self.now_playing.finish_presentation_art_load();
                    }
                }
            }

            ApiResponse::AlbumLoadFailed { album_id, error } => {
                if let Some(View::Album(detail)) = self.view_stack.last_mut()
                    && detail.album.id == album_id
                {
                    detail.art_loading = false;
                }
                if self.now_playing.is_current_album(album_id) {
                    self.set_album_art(None);
                    self.now_playing.art_loading = false;
                    if self.now_playing.presentation_art_discovering_cover() {
                        self.now_playing.finish_presentation_art_load();
                    }
                }
                self.set_status(format!("album: {error}"), StatusLevel::Error);
            }

            ApiResponse::AlbumTracks { album_id, tracks } => {
                if let Some(View::Album(detail)) = self.view_stack.last_mut()
                    && detail.album.id == album_id
                {
                    let n = tracks.len() as u32;
                    detail.tracks.append(tracks.clone(), n);
                    detail.tracks.exhausted = true;
                }
                // The client drains an album's tracks internally, so one
                // response is the whole thing.
                if let Some(pending) = self.pending_queue_entry(&QueueSource::Album(album_id)) {
                    pending.tracks = tracks;
                    pending.complete = true;
                    self.drain_pending_queue();
                }
            }

            ApiResponse::AlbumArt {
                album_id,
                image_data,
            } => {
                tracing::debug!(
                    "AlbumArt response for album_id={}, bytes={}",
                    album_id,
                    image_data.len()
                );
                let is_now_playing = self.now_playing.is_current_album(album_id);
                if is_now_playing {
                    self.set_album_art(Some(&image_data));
                    self.now_playing.set_art_bytes(Some(image_data.clone()));
                    self.now_playing.art_loading = false;
                }
                if let Some(View::Album(detail)) = self.view_stack.last_mut()
                    && detail.album.id == album_id
                {
                    detail.art_bytes = Some(image_data);
                    detail.art_loading = false;
                }
            }

            ApiResponse::AlbumArtFailed { album_id, error } => {
                if self.now_playing.is_current_album(album_id) {
                    self.set_album_art(None);
                    self.now_playing.art_loading = false;
                }
                if let Some(View::Album(detail)) = self.view_stack.last_mut()
                    && detail.album.id == album_id
                {
                    detail.art_loading = false;
                }
                self.set_status(format!("album art: {error}"), StatusLevel::Error);
            }

            ApiResponse::PresentationArt {
                album_id,
                cover_id,
                image_data,
            } => {
                let is_now_playing = self.now_playing.wants_art_source(&cover_id);
                tracing::debug!(
                    album_id,
                    bytes = image_data.as_ref().map_or(0, Vec::len),
                    is_now_playing,
                    "received presentation artwork"
                );
                if is_now_playing {
                    self.now_playing.set_presentation_art_bytes(image_data);
                    self.now_playing.finish_presentation_art_load();
                }
            }

            ApiResponse::ArtistArt {
                artist_id,
                image_data,
            } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                {
                    detail.art_bytes = Some(image_data);
                    detail.art_loading = false;
                }
            }

            ApiResponse::PlaylistArt { uuid, image_data } => {
                if let Some(View::Playlist(detail)) = self.view_stack.last_mut()
                    && detail.playlist.uuid == uuid
                {
                    detail.art_bytes = Some(image_data.clone());
                    detail.art_loading = false;
                }
                // Every playlist cover comes through here; only the mixes Home
                // can show are worth keeping, or the cache grows with each
                // playlist opened.
                if self.is_home_mix(&uuid) {
                    self.home_art.store(uuid, image_data);
                }
            }

            ApiResponse::ArtistBio { artist_id, text } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                {
                    detail.bio = if text.is_empty() { None } else { Some(text) };
                    detail.bio_loading = false;
                }
            }

            ApiResponse::ArtistPicture {
                artist_id,
                picture_url,
            } => {
                if let Some(View::Artist(detail)) = self.view_stack.last_mut()
                    && detail.artist.id == artist_id
                    && let Some(url) = picture_url
                {
                    detail.art_loading = true;
                    let _ = self.api_tx.send(ApiRequest::FetchArtistArt {
                        artist_id,
                        picture_id: url,
                    });
                }
            }

            ApiResponse::PlaylistTracks {
                uuid,
                tracks,
                total,
                next_cursor,
                description,
                cover,
            } => {
                // 1. Update the detail view while it's open.
                if let Some(View::Playlist(detail)) = self.view_stack.last_mut()
                    && detail.playlist.uuid == uuid
                {
                    tracing::debug!(
                        "PlaylistTracks response: has_description={}, has_cover={}, total_tracks={}",
                        description.is_some(),
                        cover.is_some(),
                        total
                    );
                    if let Some(desc) = description {
                        detail.playlist.description = Some(desc);
                    }
                    // Only the initial /playlists/{uuid} request carries the
                    // playlist's item count. Later pages come from the
                    // relationship endpoint, which has no attributes block
                    // and reports 0 — don't let that clobber a real count.
                    if total > 0 {
                        detail.playlist.number_of_tracks = Some(total);
                    }
                    if let Some(cov_url) = cover {
                        detail.playlist.cover = Some(cov_url.clone());
                        detail.art_loading = true;
                        let _ = self.api_tx.send(ApiRequest::FetchPlaylistArt {
                            uuid: uuid.clone(),
                            cover_url: cov_url,
                        });
                    }
                    detail.tracks.append(tracks.clone(), total);
                    detail.tracks.pagination_cursor = next_cursor.clone();
                    detail.tracks.exhausted = next_cursor.is_none();
                    match &next_cursor {
                        Some(c) => tracing::debug!(
                            "Stored cursor: {} | Total items loaded: {}",
                            c,
                            detail.tracks.items.len()
                        ),
                        None => tracing::debug!(
                            "No more pages | Total items loaded: {}",
                            detail.tracks.items.len()
                        ),
                    }
                }

                // 2. Eagerly request the next page (no waiting for the user to scroll).
                self.load_more_playlist_tracks();

                // 2a. A queue-append takes every page as it arrives. It drives its
                // own pagination unless the detail view is open and doing it, since
                // asking for the same cursor twice would queue that page twice.
                let source = QueueSource::Playlist(uuid.clone());
                if self.pending_queue_entry(&source).is_some() {
                    let detail_open = matches!(
                        self.view_stack.last(),
                        Some(View::Playlist(d)) if d.playlist.uuid == uuid
                    );
                    let more = next_cursor.clone();
                    if let Some(pending) = self.pending_queue_entry(&source) {
                        pending.tracks.extend(tracks.clone());
                        pending.complete = more.is_none();
                    }
                    match more {
                        Some(cursor) if !detail_open => {
                            let _ = self.api_tx.send(ApiRequest::LoadPlaylistTracks {
                                uuid: uuid.clone(),
                                next_url: Some(cursor),
                            });
                        }
                        _ => {}
                    }
                    self.drain_pending_queue();
                }

                // 3. Extend the live queue if we're playing from this playlist.
                let is_source = self.now_playing.source_playlist_uuid.as_deref() == Some(&uuid);
                if is_source {
                    let qi = self.now_playing.queue_index;
                    let old_next_id = self.now_playing.next_up_id();

                    if self.now_playing.shuffle {
                        self.now_playing.original_queue.extend(tracks.clone());
                        use rand::Rng;
                        let mut rng = rand::thread_rng();
                        for track in tracks {
                            let pos = if self.now_playing.queue.len() > qi + 1 {
                                rng.gen_range(qi + 1..=self.now_playing.queue.len())
                            } else {
                                self.now_playing.queue.len()
                            };
                            self.now_playing.queue.insert(pos, track);
                        }
                        self.now_playing.source_playlist_next_offset =
                            self.now_playing.original_queue.len() as u32;
                    } else {
                        self.now_playing.queue.extend(tracks);
                        self.now_playing.source_playlist_next_offset =
                            self.now_playing.queue.len() as u32;
                    }

                    self.now_playing.source_playlist_cursor = next_cursor.clone();

                    // If the detail view is gone, keep firing page requests ourselves (if more pages available).
                    let detail_open = if let Some(View::Playlist(d)) = self.view_stack.last() {
                        d.playlist.uuid == uuid
                    } else {
                        false
                    };
                    if !detail_open
                        && next_cursor.is_some()
                        && self.now_playing.source_playlist_next_offset < total
                    {
                        let _ = self.api_tx.send(ApiRequest::LoadPlaylistTracks {
                            uuid,
                            next_url: self.now_playing.source_playlist_cursor.clone(),
                        });
                    }

                    // A shuffled insert can land directly after the current track, so
                    // it is not enough to check whether the queue merely grew past it.
                    if self.now_playing.next_up_id() != old_next_id {
                        self.replace_prefetched_next();
                    }
                }
            }

            ApiResponse::SearchTracks(page) => {
                let tracks = self.shown_tracks(page.tracks);
                if self.search.tracks.is_empty() {
                    // Initial search response
                    self.search.tracks = tracks;
                    if let Some(next_url) = &page.next_url {
                        self.search.tracks_awaiting_page2 = true;
                        let _ = self.api_tx.send(ApiRequest::SearchTracksNext {
                            next_url: next_url.clone(),
                        });
                    } else {
                        self.search.tracks_awaiting_page2 = false;
                        if self.search.all_settled() {
                            self.search.loading = false;
                        }
                    }
                } else {
                    // Pagination response - append
                    self.search.tracks.extend(tracks);
                    if let Some(next_url) = &page.next_url {
                        let _ = self.api_tx.send(ApiRequest::SearchTracksNext {
                            next_url: next_url.clone(),
                        });
                    } else {
                        self.search.tracks_awaiting_page2 = false;
                        if self.search.all_settled() {
                            self.search.loading = false;
                        }
                    }
                }
                self.search.tracks_next_url = page.next_url;
            }

            ApiResponse::SearchAlbumsResults(page) => {
                let albums = self.shown_albums(page.albums);
                self.search.albums.extend(albums);
                if let Some(next_url) = &page.next_url {
                    let _ = self.api_tx.send(ApiRequest::SearchAlbumsNext {
                        next_url: next_url.clone(),
                    });
                } else {
                    self.search.albums_awaiting_page2 = false;
                    if self.search.all_settled() {
                        self.search.loading = false;
                    }
                }
                self.search.albums_next_url = page.next_url;
            }

            ApiResponse::SearchArtistsResults(page) => {
                if self.search.artists.is_empty() {
                    // Initial search response
                    self.search.artists = page.artists;
                    if let Some(next_url) = &page.next_url {
                        self.search.artists_awaiting_page2 = true;
                        let _ = self.api_tx.send(ApiRequest::SearchArtistsNext {
                            next_url: next_url.clone(),
                        });
                    } else {
                        self.search.artists_awaiting_page2 = false;
                        if self.search.all_settled() {
                            self.search.loading = false;
                        }
                    }
                } else {
                    // Pagination response - append
                    self.search.artists.extend(page.artists);
                    if let Some(next_url) = &page.next_url {
                        let _ = self.api_tx.send(ApiRequest::SearchArtistsNext {
                            next_url: next_url.clone(),
                        });
                    } else {
                        self.search.artists_awaiting_page2 = false;
                        if self.search.all_settled() {
                            self.search.loading = false;
                        }
                    }
                }
                self.search.artists_next_url = page.next_url;
            }

            ApiResponse::SearchPlaylistsResults(page) => {
                if self.search.playlists.is_empty() {
                    // Initial search response
                    self.search.playlists = page.playlists;
                    if let Some(next_url) = &page.next_url {
                        self.search.playlists_awaiting_page2 = true;
                        let _ = self.api_tx.send(ApiRequest::SearchPlaylistsNext {
                            next_url: next_url.clone(),
                        });
                    } else {
                        self.search.playlists_awaiting_page2 = false;
                        if self.search.all_settled() {
                            self.search.loading = false;
                        }
                    }
                } else {
                    // Pagination response - append
                    self.search.playlists.extend(page.playlists);
                    if let Some(next_url) = &page.next_url {
                        let _ = self.api_tx.send(ApiRequest::SearchPlaylistsNext {
                            next_url: next_url.clone(),
                        });
                    } else {
                        self.search.playlists_awaiting_page2 = false;
                        if self.search.all_settled() {
                            self.search.loading = false;
                        }
                    }
                }
                self.search.playlists_next_url = page.next_url;
            }

            ApiResponse::StreamUrl {
                track_id,
                url,
                delivered,
                prefetch,
            } => {
                let idx = self.now_playing.queue_index;
                // Every path that genuinely wants playback to start clears `active`
                // first, so a response for the track already playing is a stale
                // duplicate. Treating it as the current track re-issues `Play`,
                // which restarts the song and requests the URL again, looping until
                // Tidal answers 429.
                let already_playing = self.now_playing.active
                    && self.now_playing.track.as_ref().map(|t| t.id) == Some(track_id);
                if !prefetch
                    && self.now_playing.queue.get(idx).map(|t| t.id) == Some(track_id)
                    && !already_playing
                {
                    self.now_playing.play_pending = None;
                    // Always update the track when we get a successful stream URL for the current track
                    let track_changed =
                        self.now_playing.track.as_ref().map(|t| t.id) != Some(track_id);
                    self.now_playing.track = self.now_playing.queue.get(idx).cloned();

                    if track_changed {
                        // Clear old art and lyrics so we don't show the previous track's content.
                        // The album palette is deliberately kept: it changes when the new
                        // cover arrives, so the colours never flash the default in between.
                        self.now_playing.set_art_bytes(None);
                        self.now_playing.art_loading = true;
                        self.now_playing.lyrics_synced.clear();
                        self.now_playing.lyrics_plain.clear();
                        self.now_playing.lyrics_loading = true;
                        // Paths that already made this track current — `play_from_queue`,
                        // removing the playing row — fetched metadata then. Doing it
                        // again here would wipe presentation art that has already landed.
                        self.fetch_now_playing_metadata();
                    }

                    let _ = self.api_tx.send(ApiRequest::GetTrackDetails { track_id });
                    self.push_mpris_state();

                    // `loadfile replace` wipes mpv's playlist and always loads media,
                    // so anything prefetched into it is gone and mpv is no longer dry.
                    let _ = self.player_tx.send(PlayerCmd::Play(url));
                    self.now_playing.delivered = delivered;
                    self.now_playing.next_prefetched = None;
                    self.now_playing.mpv_exhausted = false;
                    if let Some(next) = self.now_playing.next_up_id() {
                        self.resolve_prefetch(next);
                    }
                } else if prefetch
                    && self.now_playing.next_up_id() == Some(track_id)
                    && !self.now_playing.mpv_exhausted
                {
                    // Only queue behind media mpv still has loaded — see the field's
                    // doc comment. A prefetch dropped here is recovered by the
                    // divergence check in `TrackEnded`.
                    let _ = self.player_tx.send(PlayerCmd::SetNext(url));
                    self.now_playing.next_prefetched = Some(track_id);
                }
            }

            ApiResponse::Lyrics {
                track_id,
                synced,
                plain,
            } => {
                if self.now_playing.track.as_ref().map(|t| t.id) == Some(track_id) {
                    self.now_playing.lyrics_synced = synced;
                    self.now_playing.lyrics_plain = plain;
                    self.now_playing.lyrics_loading = false;
                }
            }

            ApiResponse::TrackDetails {
                track_id,
                track,
                cover_url,
            } => {
                tracing::debug!(
                    "TrackDetails for track_id={}, cover_url={:?}",
                    track_id,
                    cover_url
                );
                if self.now_playing.track.as_ref().map(|t| t.id) == Some(track_id) {
                    self.now_playing.track = Some(track);
                    // Only fetch track cover if it's a valid image (not video)
                    if let Some(url) = cover_url {
                        if url.ends_with(".jpg") || url.ends_with(".png") || url.ends_with(".jpeg")
                        {
                            self.now_playing.set_art_source(Some(url.clone()));
                            self.now_playing.art_loading = true;
                            let _ = self.api_tx.send(ApiRequest::FetchTrackArt {
                                track_id,
                                cover_url: url,
                            });
                            if self.art_fullscreen {
                                self.fetch_presentation_art();
                            }
                        } else {
                            tracing::debug!(
                                "TrackDetails has non-image cover_url ({}), skipping",
                                url
                            );
                        }
                    }
                    // The details are the last word on a cover; with none
                    // usable and none on screen or on its way, there is none.
                    if self.now_playing.art_bytes().is_none() && !self.now_playing.art_loading {
                        self.set_album_art(None);
                    }
                    // The replacement track may correct title, album, or art;
                    // push now instead of letting the next 500 ms position tick
                    // deliver it.
                    self.push_mpris_state();
                }
            }

            ApiResponse::TrackArt {
                track_id,
                image_data,
            } => {
                if self.now_playing.track.as_ref().map(|t| t.id) == Some(track_id) {
                    self.set_album_art(Some(&image_data));
                    self.now_playing.set_art_bytes(Some(image_data));
                    self.now_playing.art_loading = false;
                }
            }

            ApiResponse::TrackArtFailed { track_id, error } => {
                tracing::warn!("track art unavailable for track {track_id}: {error}");
                if self.now_playing.track.as_ref().map(|track| track.id) == Some(track_id) {
                    self.set_album_art(None);
                    self.now_playing.art_loading = false;
                }
                self.set_status(format!("track art: {error}"), StatusLevel::Error);
            }

            ApiResponse::FavoriteAdded | ApiResponse::ArtistFollowed => {}

            ApiResponse::FavoriteRemoved { track_id } => {
                self.favorites.remove_where(|t| t.id != track_id);
                self.rebuild_favorite_track_ids();
            }

            ApiResponse::ArtistUnfollowed { artist_id } => {
                self.artists.remove_where(|a| a.id != artist_id);
                self.rebuild_favorite_artist_ids();
            }

            ApiResponse::RadioTracks { tracks } => {
                if tracks.is_empty() {
                    self.set_status("No radio tracks available".to_string(), StatusLevel::Error);
                } else {
                    self.play_tracks(tracks, 0);
                }
            }

            ApiResponse::SearchedArtists(artists) => {
                if let Some(search_query) = self.artist_selection.searching_for.take() {
                    let exact_match: Option<Artist> = artists
                        .into_iter()
                        .find(|a| a.name.to_lowercase() == search_query.to_lowercase());

                    if let Some(artist) = exact_match {
                        self.open_artist(artist);
                    } else {
                        self.set_status(
                            format!("Artist '{}' not found", search_query),
                            StatusLevel::Error,
                        );
                    }
                }
            }

            ApiResponse::NewReleases(items) => {
                self.home_new_releases.items = items;
                self.home_new_releases.loading = false;
                self.sync_home_art();
            }

            ApiResponse::DailyMixes(items) => {
                self.home_daily_mixes.items = items;
                self.home_daily_mixes.loading = false;
                self.sync_home_art();
            }

            ApiResponse::DiscoveryMixes(items) => {
                self.home_discovery_mixes.items = items;
                self.home_discovery_mixes.loading = false;
                self.sync_home_art();
            }

            ApiResponse::Error(msg) => {
                tracing::error!("{msg}");
                let display_msg = if msg.contains("no stream URL available for track") {
                    // The URL a Play was waiting on is never coming; leaving it
                    // pending would make Play a no-op from then on.
                    self.now_playing.play_pending = None;
                    // Try to enhance the error message with track name
                    if let Some(track_id_str) = msg.split("track ").last() {
                        if let Ok(track_id) = track_id_str.parse::<u64>() {
                            // Look for this track in the queue
                            if let Some(track) =
                                self.now_playing.queue.iter().find(|t| t.id == track_id)
                            {
                                format!("No stream available for \"{}\"", track.title)
                            } else {
                                msg.clone()
                            }
                        } else {
                            msg.clone()
                        }
                    } else {
                        msg.clone()
                    }
                } else {
                    msg.clone()
                };

                self.set_status(display_msg.clone(), StatusLevel::Error);
                // Also set error on home sections if they're loading
                if self.home_new_releases.loading {
                    self.home_new_releases.error = Some(display_msg.clone());
                    self.home_new_releases.loading = false;
                }
                if self.home_daily_mixes.loading {
                    self.home_daily_mixes.error = Some(display_msg.clone());
                    self.home_daily_mixes.loading = false;
                }
                if self.home_discovery_mixes.loading {
                    self.home_discovery_mixes.error = Some(display_msg);
                    self.home_discovery_mixes.loading = false;
                }
            }
        }
    }

    pub fn handle_player_event(&mut self, event: PlayerEvent) {
        match event {
            PlayerEvent::TrackStarted => {
                self.now_playing.position = 0.0;
                self.now_playing.duration = 0.0;
                self.now_playing.active = true;
                self.now_playing.paused = false;
                self.now_playing.seek_pending = None;
                self.now_playing.play_pending = None;
                self.now_playing.sample_rate = None;
                self.now_playing.codec = None;
                self.now_playing.lastfm_sent = false;
                if let Some(track) = &self.now_playing.track {
                    tracing::info!(
                        "playing [{}/{}] {} — {} (track {})",
                        self.now_playing.queue_index + 1,
                        self.now_playing.queue.len(),
                        track.artist_name(),
                        track.title,
                        track.id
                    );
                    let title = format!("{} — {}", track.artist_name(), track.title);
                    let _ = self.player_tx.send(PlayerCmd::SetMediaTitle(title));
                }
                let current = self.now_playing.track.as_ref().map(|t| t.id);
                match self.now_playing.resume_at.take() {
                    Some((id, secs)) if Some(id) == current => self.seek_to_secs(secs),
                    _ => self.push_mpris_state(),
                }
            }
            PlayerEvent::TrackEnded => {
                if let Some(next_idx) = self.now_playing.next_index() {
                    // mpv rolls over to whatever it had prefetched, which is only the
                    // track we are about to display if that is what we appended. When
                    // it is not, the two sides have diverged — re-resolve the track so
                    // the StreamUrl handler issues a fresh `Play` and puts them back in
                    // step, instead of narrating a track that is not being played.
                    let prefetched = self.now_playing.next_prefetched;
                    let diverged = prefetched != self.now_playing.queue.get(next_idx).map(|t| t.id);

                    self.now_playing.queue_index = next_idx;
                    self.now_playing.track = self.now_playing.queue.get(next_idx).cloned();
                    // mpv rolled onto the entry it had queued; if it had none it has
                    // now run off the end of its playlist.
                    self.now_playing.mpv_exhausted = self.now_playing.next_prefetched.is_none();
                    self.now_playing.next_prefetched = None;

                    if diverged {
                        tracing::warn!(
                            "mpv did not advance to queue[{next_idx}] (expected track {:?}, had {:?}); replaying to resync",
                            self.now_playing.queue.get(next_idx).map(|t| t.id),
                            prefetched
                        );
                        self.now_playing.active = false;
                        if let Some(current) = self.now_playing.queue.get(next_idx) {
                            self.resolve_stream(current.id);
                        }
                    } else if let Some(next) = self.now_playing.next_up_id() {
                        self.resolve_prefetch(next);
                    }

                    if let Some(current) = self.now_playing.queue.get(next_idx) {
                        let _ = self.api_tx.send(ApiRequest::GetTrackDetails {
                            track_id: current.id,
                        });
                    }
                    self.fetch_now_playing_metadata();
                } else {
                    self.now_playing.active = false;
                    self.now_playing.next_prefetched = None;
                    self.now_playing.mpv_exhausted = true;
                }
                self.now_playing.position = 0.0;
                self.push_mpris_state();
            }
            PlayerEvent::Position(p) => {
                if !self.now_playing.active {
                    return;
                }
                if let Some(pending) = &mut self.now_playing.seek_pending {
                    let stale = (p - pending.origin_secs).abs() < (p - pending.target_secs).abs();
                    if stale && pending.polls_remaining > 0 {
                        pending.polls_remaining -= 1;
                        return;
                    }
                    self.now_playing.seek_pending = None;
                    if !stale {
                        self.now_playing.position = p;
                        self.push_mpris_state();
                        return;
                    }
                }
                let delta = p - self.now_playing.position;
                // Sub-poll backward jitter is dropped so the progress bar never
                // wobbles, but a jump of more than a second either way is a real
                // seek (e.g. through mpv's IPC socket) and must be taken — and
                // signalled, which is what the epoch bump does.
                if !(-1.0..-0.01).contains(&delta) {
                    if delta.abs() > 1.0 {
                        self.now_playing.position_epoch += 1;
                    }
                    self.now_playing.position = p;
                    self.push_mpris_state();
                }
            }
            PlayerEvent::Duration(d) => {
                if !self.now_playing.active {
                    return;
                }
                self.now_playing.duration = d;
                // Send track to Last.fm once when we first learn the duration
                if !self.now_playing.lastfm_sent
                    && d > 0.0
                    && let Some(track) = &self.now_playing.track
                {
                    let artist_names = if !track.artists.is_empty() {
                        track
                            .artists
                            .iter()
                            .map(|a| a.name.clone())
                            .collect::<Vec<_>>()
                            .join(", ")
                    } else if let Some(ref artist) = track.artist {
                        artist.name.clone()
                    } else {
                        "Unknown".to_string()
                    };
                    let album = Some(track.album.title.clone());

                    let _ = self
                        .lastfm_tx
                        .send(crate::lastfm::LastfmCmd::UpdatePlayingTrack {
                            track_id: track.id,
                            artist: artist_names,
                            track_name: track.title.clone(),
                            album,
                            duration: d,
                        });
                    self.now_playing.lastfm_sent = true;
                }
            }
            PlayerEvent::Paused(p) => {
                // Only send pause/resume command if state actually changed
                if self.now_playing.paused != p {
                    if p {
                        let _ = self.lastfm_tx.send(crate::lastfm::LastfmCmd::Pause);
                    } else {
                        let _ = self.lastfm_tx.send(crate::lastfm::LastfmCmd::Resume);
                    }
                }
                self.now_playing.paused = p;
                self.push_mpris_state();
            }
            PlayerEvent::SampleRate(r) => {
                self.now_playing.sample_rate = Some(r);
            }
            PlayerEvent::Codec(c) => {
                self.now_playing.codec = Some(c);
            }
            PlayerEvent::Error(e) => {
                self.set_status(format!("Player: {e}"), StatusLevel::Error);
            }
            PlayerEvent::CurrVolume(v) => {
                if self.now_playing.volume != v {
                    self.now_playing.volume = v;
                    self.push_mpris_state();
                }
            }
            PlayerEvent::MediaKey(key) => match key {
                MediaKey::Next => self.next_track(),
                MediaKey::Previous => self.prev_track(),
                MediaKey::PlayPause => self.toggle_pause(),
                MediaKey::Play => self.mpris_play(),
                MediaKey::Pause => self.set_paused(true),
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::test_support::test_app;

    fn track(album_id: u64) -> Track {
        Track {
            id: 1,
            title: "Track".to_string(),
            duration: 180,
            artist: None,
            artists: Vec::new(),
            album: Album {
                id: album_id,
                title: "Album".to_string(),
                number_of_tracks: None,
                release_date: None,
                cover: None,
                artist: None,
                media_metadata: None,
                added_at: None,
                album_type: None,
            },
            media_metadata: None,
            added_at: None,
            playlist_item_id: None,
        }
    }

    #[test]
    fn stale_presentation_art_does_not_replace_the_current_request() {
        let mut t = test_app();
        t.app.now_playing.track = Some(track(2));
        // Favourite tracks all carry album.id == 0, so only the cover tells two
        // in-flight responses apart.
        t.app
            .now_playing
            .set_art_source(Some("wanted-cover".to_string()));
        t.app.now_playing.begin_presentation_art_fetch();

        t.app.handle_api_response(ApiResponse::PresentationArt {
            album_id: 0,
            cover_id: "previous-cover".to_string(),
            image_data: Some(vec![9, 9, 9]),
        });

        assert!(t.app.now_playing.presentation_art_loading());
        assert!(t.app.now_playing.presentation_art_bytes().is_none());

        t.app.handle_api_response(ApiResponse::PresentationArt {
            album_id: 0,
            cover_id: "wanted-cover".to_string(),
            image_data: Some(vec![1, 2, 3]),
        });
        assert!(!t.app.now_playing.presentation_art_loading());
        assert_eq!(
            t.app.now_playing.presentation_art_bytes(),
            Some([1, 2, 3].as_slice())
        );
    }

    #[test]
    fn album_without_a_cover_finishes_art_loading() {
        let mut t = test_app();
        t.app.now_playing.track = Some(track(2));
        t.app.now_playing.art_loading = true;
        t.app.now_playing.begin_presentation_art_discovery();

        t.app.handle_api_response(ApiResponse::AlbumLoaded {
            album: track(2).album,
        });

        assert!(!t.app.now_playing.art_loading);
        assert!(!t.app.now_playing.presentation_art_loading());
    }

    #[test]
    fn unrelated_album_refresh_does_not_cancel_a_known_art_request() {
        let mut t = test_app();
        t.app.now_playing.track = Some(track(2));
        t.app.now_playing.art_source = Some("cover-id".to_string());
        t.app.now_playing.begin_presentation_art_fetch();

        t.app.handle_api_response(ApiResponse::AlbumLoaded {
            album: track(2).album,
        });

        assert!(t.app.now_playing.presentation_art_loading());
    }

    #[test]
    fn discovered_cover_starts_the_presentation_fetch() {
        let mut t = test_app();
        t.drain_api();
        t.app.now_playing.track = Some(track(2));
        t.app.now_playing.begin_presentation_art_discovery();
        t.app.art_fullscreen = true;
        let mut album = track(2).album;
        album.cover = Some("cover-id".to_string());

        t.app
            .handle_api_response(ApiResponse::AlbumLoaded { album });

        assert!(t.app.now_playing.presentation_art_loading());
        assert!(matches!(
            t.api_rx.try_recv(),
            Ok(ApiRequest::FetchAlbumArt { album_id: 2, cover_id })
                if cover_id == "cover-id"
        ));
        assert!(matches!(
            t.api_rx.try_recv(),
            Ok(ApiRequest::FetchPresentationArt { album_id: 2, cover_id })
                if cover_id == "cover-id"
        ));
    }

    #[test]
    fn album_lookup_failure_finishes_discovery() {
        let mut t = test_app();
        t.app.now_playing.track = Some(track(2));
        t.app.now_playing.art_loading = true;
        t.app.now_playing.begin_presentation_art_discovery();

        t.app.handle_api_response(ApiResponse::AlbumLoadFailed {
            album_id: 2,
            error: "offline".to_string(),
        });

        assert!(!t.app.now_playing.art_loading);
        assert!(!t.app.now_playing.presentation_art_loading());
        assert!(matches!(
            &t.app.status,
            Some((message, StatusLevel::Error, _)) if message == "album: offline"
        ));
    }

    /// v2 track details can carry artwork the album does not, and the fullscreen
    /// canvas kept showing the album cover because its cached bytes made
    /// `fetch_presentation_art` early-return.
    #[test]
    fn a_track_level_cover_replaces_the_fullscreen_canvas() {
        let mut t = test_app();
        t.app.art_fullscreen = true;
        t.app.now_playing.track = Some(track(2));
        t.app
            .now_playing
            .set_art_source(Some("album-cover".to_string()));
        t.app
            .now_playing
            .set_presentation_art_bytes(Some(vec![9, 9, 9]));
        t.drain_api();

        let cover_url = "https://resources.tidal.com/images/a/b/320x320.jpg";
        t.app.handle_api_response(ApiResponse::TrackDetails {
            track_id: 1,
            track: track(2),
            cover_url: Some(cover_url.to_string()),
        });

        assert!(t.app.now_playing.presentation_art_bytes().is_none());
        let mut requested = false;
        while let Ok(req) = t.api_rx.try_recv() {
            if matches!(req, ApiRequest::FetchPresentationArt { ref cover_id, .. } if cover_id == cover_url)
            {
                requested = true;
            }
        }
        assert!(requested, "the track cover must be fetched for fullscreen");
    }

    #[test]
    fn unavailable_presentation_art_finishes_loading() {
        let mut t = test_app();
        t.app.now_playing.track = Some(track(2));
        t.app
            .now_playing
            .set_art_source(Some("cover-id".to_string()));
        t.app.now_playing.begin_presentation_art_fetch();

        t.app.handle_api_response(ApiResponse::PresentationArt {
            album_id: 2,
            cover_id: "cover-id".to_string(),
            image_data: None,
        });

        assert!(!t.app.now_playing.presentation_art_loading());
        assert!(t.app.now_playing.presentation_art_bytes().is_none());
    }
}
