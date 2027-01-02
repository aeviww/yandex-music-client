use super::*;

#[derive(Default)]
pub(crate) struct Favourites {
    pub list: Vec<ArtistDto>,
    pub revision: u64,
    pub pending: HashSet<String>,
    queued: HashMap<String, (ArtistDto, bool)>,
    pub ready: bool,
    pub loading: bool,
}

impl Favourites {
    fn set(&mut self, artist: ArtistDto, at: Option<usize>) {
        self.list.retain(|a| a.id != artist.id);
        if let Some(i) = at {
            self.list.insert(i.min(self.list.len()), artist);
        }
        self.revision += 1;
    }
}

impl App {
    pub(crate) fn load_favourite_artists(&mut self) {
        let uid = self.uid;
        let auth = self.auth_rev;
        let api = self.api.clone();
        let rev = self.view.favourites.revision;
        self.view.favourites.loading = true;
        self.task(
            async move { api.liked_artists(uid).await },
            move |app, result| {
                if app.auth_rev != auth || uid != app.uid {
                    return;
                }
                app.view.favourites.loading = false;
                match result {
                    Ok(list) => app.accept_favourite_artists(rev, &list),
                    Err(e) if matches!(app.page, Page::Artist(_)) => app.error = e,
                    _ => {}
                }
            },
        );
    }

    pub(crate) fn accept_favourite_artists(&mut self, rev: u64, list: &[ArtistDto]) {
        let fav = &mut self.view.favourites;
        if rev == fav.revision && fav.pending.is_empty() {
            fav.list = list.to_vec();
            fav.ready = true;
        }
    }

    pub(crate) fn toggle_artist(&mut self, artist: ArtistDto) {
        let id = artist.id.clone();
        if self.uid <= 0 || id.is_empty() || !self.view.favourites.ready {
            return;
        }
        let add = !self.view.favourites.list.iter().any(|entry| entry.id == id);
        if self.view.favourites.pending.contains(&id) {
            if self.cancel_mutation(&undo::Target::ArtistFavourite(id.clone())) {
                return;
            }
            self.view.favourites.set(artist.clone(), add.then_some(0));
            self.view.favourites.queued.insert(id, (artist, add));
            self.sync_favourite_collection();
            return;
        }
        self.set_artist_favourite(artist, add, false);
    }

    fn sync_favourite_collection(&mut self) {
        if self.page == Page::Collection {
            self.content.artists = self.view.favourites.list.clone();
        }
    }

    fn set_artist_favourite(&mut self, artist: ArtistDto, add: bool, force: bool) {
        let uid = self.uid;
        let id = artist.id.clone();
        let fav = &mut self.view.favourites;
        let before = fav.list.iter().position(|a| a.id == id);
        if !force && before.is_none() != add {
            return;
        }
        let original = before.map(|i| fav.list[i].clone()).unwrap_or_else(|| artist.clone());
        fav.pending.insert(id.clone());
        fav.set(artist.clone(), add.then_some(0));
        self.sync_favourite_collection();
        let api = self.api.clone();
        let key = id.clone();
        let done = id.clone();
        self.reversible_mutation(
            undo::Target::ArtistFavourite(id.clone()),
            if add { "Артист добавлен в коллекцию" } else { "Артист удалён из коллекции" },
            undo::Artwork::Artist(artist.cover_url.clone().or_else(|| original.cover_url.clone()), if artist.name.trim().is_empty() { original.name.clone() } else { artist.name.clone() }),
            move |a| {
                a.view.favourites.pending.remove(&key);
                a.view.favourites.set(original, before);
                a.sync_favourite_collection();
            },
            async move {
                let action = if add { "add-multiple" } else { "remove" };
                let result = api.post_form(&format!("/users/{uid}/likes/artists/{action}"),
                    &[("artist-ids", id)]).await?;
                if result != "ok" {
                    return Err("Яндекс не подтвердил изменение подписки".into());
                }
                Ok(())
            },
            move |a, result| {
                a.view.favourites.pending.remove(&done);
                if result.is_ok() {
                    a.view.favourites.set(artist, add.then_some(0));
                }
                a.view.favourites.revision += 1;
                a.sync_favourite_collection();
                if let Some((latest, add)) = a.view.favourites.queued.remove(&done) {
                    a.set_artist_favourite(latest, add, result.is_err());
                } else if let Err(e) = result {
                    a.error = e;
                }
            },
        );
    }
}
