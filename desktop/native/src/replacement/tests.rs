use super::*;
use std::cell::RefCell;
fn item(id: &str) -> Item {
    Item {
        id: id.into(),
        album: "9".into(),
    }
}
struct Fake(RefCell<Vec<Item>>);
impl Fake {
    fn new(ids: &[&str]) -> Self {
        Self(RefCell::new(ids.iter().map(|id| item(id)).collect()))
    }
    fn ids(&self) -> Vec<String> {
        self.0.borrow().iter().map(|t| t.id.clone()).collect()
    }
}
impl Store for Fake {
    async fn read(&self) -> Result<Snapshot, String> {
        Ok(Snapshot {
            items: self.0.borrow().clone(),
            revision: 5,
            uuid: None,
        })
    }
    async fn write(&self, revision: i64, op: Edit) -> Result<(), String> {
        assert_eq!(revision, 5);
        let mut v = self.0.borrow_mut();
        match op {
            Edit::Add(at, t) => {
                assert!(!v.iter().any(|e| e.id == t.id));
                v.insert(at, t)
            }
            Edit::Remove(at, t) => {
                assert_eq!(v[at].id, t.id);
                v.remove(at);
            }
            Edit::Move(from, to, t) => {
                assert_eq!(v[from].id, t.id);
                v.remove(from);
                v.insert(to, t)
            }
        }
        Ok(())
    }
}
#[tokio::test]
async fn restore_order_after_upload_and_catalog_replacement() {
    for insert in 0..=3 {
        let store = Fake::new(&["a", "old", "c"]);
        let s = store.read().await.unwrap();
        let c = Change::plan(Some(5), "t".into(), &s, &item("old"), "new").unwrap();
        store.0.borrow_mut().insert(insert, item("new"));
        c.finish(&store, store.read().await.unwrap()).await.unwrap();
        assert_eq!(store.ids(), ["a", "new", "c"]);
        let bytes = serde_json::to_vec(&c).unwrap();
        let saved: Change = serde_json::from_slice(&bytes).unwrap();
        saved.restore(&store).await.unwrap();
        saved.restore(&store).await.unwrap();
        assert_eq!(store.ids(), ["a", "old", "c"]);
    }
}
#[tokio::test]
async fn missing_insert_duplicate_and_external_edit_preserve_original() {
    let store = Fake::new(&["a", "old", "b"]);
    let s = store.read().await.unwrap();
    assert!(Change::plan(Some(5), String::new(), &s, &item("old"), "b").is_err());
    let c = Change::plan(Some(5), String::new(), &s, &item("old"), "new").unwrap();
    assert!(c.finish(&store, s).await.is_err());
    assert_eq!(store.ids(), ["a", "old", "b"]);
    store.0.borrow_mut().insert(1, item("new"));
    store.0.borrow_mut().push(item("foreign"));
    assert!(c.finish(&store, store.read().await.unwrap()).await.is_err());
    assert!(c.restore(&store).await.is_err());
    assert_eq!(store.ids(), ["a", "new", "old", "b", "foreign"]);
    store.0.borrow_mut().pop();
    c.restore(&store).await.unwrap();
    assert_eq!(store.ids(), ["a", "old", "b"]);
}
#[tokio::test]
async fn likes_may_be_sorted_by_server() {
    let store = Fake::new(&["a", "old", "b"]);
    let s = store.read().await.unwrap();
    let c = Change::plan(None, String::new(), &s, &item("old"), "new").unwrap();
    store.0.borrow_mut().insert(0, item("new"));
    c.finish(&store, store.read().await.unwrap()).await.unwrap();
    assert_eq!(store.ids(), ["new", "a", "b"]);
    c.restore(&store).await.unwrap();
    let mut ids = store.ids();
    ids.sort();
    assert_eq!(ids, ["a", "b", "old"]);
}
