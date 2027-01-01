use super::*;

#[derive(Default)]
pub(crate) struct Favourites {
    pub list: Vec<ArtistDto>,
    pub revision: u64,
    pub pending: HashSet<String>,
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
        let uid = self.uid;
        let id = artist.id.clone();
        let fav = &mut self.view.favourites;
        if uid <= 0 || id.is_empty() || !fav.ready || !fav.pending.insert(id.clone()) {
            return;
        }
        let before = fav.list.iter().position(|a| a.id == id);
        let add = before.is_none();
        let original = before
            .map(|i| fav.list[i].clone())
            .unwrap_or_else(|| artist.clone());
        fav.set(artist, add.then_some(0));
        let api = self.api.clone();
        let key = id.clone();
        let done = id.clone();
        self.mutation(
            if add {
                "Артист добавлен в коллекцию"
            } else {
                "Артист удалён из коллекции"
            },
            move |a| {
                a.view.favourites.pending.remove(&key);
                a.view.favourites.set(original, before);
                if a.page == Page::Collection {
                    a.content.artists = a.view.favourites.list.clone()
                }
            },
            async move {
                let action = if add { "add-multiple" } else { "remove" };
                let result = api
                    .post_form(
                        &format!("/users/{uid}/likes/artists/{action}"),
                        &[("artist-ids", id)],
                    )
                    .await?;
                if result != "ok" {
                    return Err("Яндекс не подтвердил изменение подписки".into());
                }
                Ok(())
            },
            move |a, result| {
                a.view.favourites.pending.remove(&done);
                a.view.favourites.revision += 1;
                if let Err(e) = result {
                    a.error = e
                }
            },
        );
    }
}
