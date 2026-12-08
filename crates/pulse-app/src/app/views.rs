//! The song page and the artist page, opened from the player bar (the title and the artist are
//! links, as in Spotify) and from a song's menu ("Go to artist"). Pages 7 and 8 of the usual page
//! system, so back / forward and the sidebar work as everywhere; built from what is already in
//! memory (no fetching): playback is never touched.

use super::*;

/// The song page's list: the song's album among the files on this device (local files carry
/// their album), or else the queue it is playing from.
pub(super) const VIEW: i32 = 7;
/// The artist page's list. Each page keeps its own songs, so back / forward show them again.
pub(super) const ARTIST_VIEW: i32 = 9;
/// The player bar's song, for its menu (right-click on the title or the artist).
pub(super) const NOW: i32 = 8;

const SONG_PAGE: i32 = 7;
const ARTIST_PAGE: i32 = 8;

impl App {
    /// The player bar's title: the playing song's page.
    pub(super) fn open_song_page(&mut self) {
        let Some(t) = self.current.clone() else { return };
        let album = js::str_or_empty(t.get("album"));
        let (list, from) = if !album.is_empty() {
            let same: Vec<Value> = self.local.iter().filter(|x| js::str_or_empty(x.get("album")) == album).cloned().collect();
            (same, format!("Album · {album}"))
        } else {
            (self.queue.clone(), "Playing from your queue".to_string())
        };
        self.view_is_queue = album.is_empty();
        self.view = list;
        let rows = self.rows(&self.view.clone());
        self.ui.set_view(rows);
        let art = self.art(&js::str_or_empty(t.get("thumbnail")));
        self.ui.set_view_art(art);
        self.ui.set_view_title(js::str_or_empty(t.get("title")).into());
        self.ui.set_view_artist(js::str_or_empty(t.get("artist")).into());
        self.ui.set_view_sub(from.into());
        self.show_view(SONG_PAGE);
    }

    /// An artist's page: their songs that are already in Pulse (favourites, history, files,
    /// playlists, the queue, the last search), with a search for more.
    pub(super) fn open_artist_page(&mut self, artist: &str) {
        let artist = artist.trim().to_string();
        if artist.is_empty() {
            return;
        }
        let names: Vec<String> = artist.split(',').map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty()).collect();
        let by = |t: &Value| js::str_or_empty(t.get("artist")).split(',').any(|a| names.contains(&a.trim().to_lowercase()));
        let mut seen = HashSet::new();
        let mut songs = Vec::new();
        let playlists: Vec<Value> = self.store.list(PLAYLISTS).iter().flat_map(|p| js::list(p.get("tracks")).to_vec()).collect();
        for t in self
            .store
            .list(FAVORITES)
            .iter()
            .chain(self.store.list(HISTORY).iter())
            .chain(self.local.iter())
            .chain(playlists.iter())
            .chain(self.queue.iter())
            .chain(self.results.iter())
        {
            if by(t) && seen.insert(canonical_id(t)) {
                songs.push(t.clone());
            }
        }
        let n = songs.len();
        self.artist_view = songs;
        let rows = self.rows(&self.artist_view.clone());
        self.ui.set_artist_rows(rows);
        self.ui.set_artist_name(artist.into());
        self.ui.set_artist_sub(format!("{} in your library", plural(n, "song")).into());
        self.show_view(ARTIST_PAGE);
    }

    fn show_view(&mut self, page: i32) {
        self.ui.invoke_drop_focus();
        self.ui.set_page(page);
    }

    /// The pages' rows again (the playing song moved on, a heart changed).
    pub(super) fn refresh_view(&mut self) {
        match self.ui.get_page() {
            SONG_PAGE => {
                let rows = self.rows(&self.view.clone());
                self.ui.set_view(rows);
            }
            ARTIST_PAGE => {
                let rows = self.rows(&self.artist_view.clone());
                self.ui.set_artist_rows(rows);
            }
            _ => {}
        }
    }

    /// The artist page's "Search YouTube Music" (or the chosen source).
    pub(super) fn search_artist(&mut self) {
        let q = self.ui.get_artist_name().to_string();
        self.ui.set_query(q.clone().into());
        self.search(q);
    }
}
