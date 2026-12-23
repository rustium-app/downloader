//! The browser page plays a pick in the order it was made. The app shares the
//! picks in reverse (the library lists newest first), so the page's Previous
//! and Next, and its play-in-order switch, follow the pick across kinds.

mod common;

use common::{get, path_of, Fixture};
use rustium_cast::SharedItem;

/// Shares `names` as the app does: in reverse, so the first name lists first.
fn share_in_pick_order(fx: &Fixture, names: &[&str]) -> Vec<SharedItem> {
    let mut items: Vec<SharedItem> = names.iter().rev().map(|n| fx.server.share(fx.file(n, 100), None).unwrap()).collect();
    items.reverse();
    items
}

fn page(fx: &Fixture, item: &SharedItem) -> String {
    let url = fx.server.page_url(&item.id).unwrap();
    let r = get(fx.addr, &path_of(&url));
    assert_eq!(r.status, 200);
    r.text()
}

fn page_path(fx: &Fixture, item: &SharedItem) -> String {
    path_of(&fx.server.page_url(&item.id).unwrap())
}

/// The href of the link with `id`, if the page has one.
fn link(html: &str, id: &str) -> Option<String> {
    let at = html.find(&format!("id=\"{id}\""))?;
    let tag_start = html[..at].rfind('<')?;
    let tag = &html[tag_start..html[tag_start..].find('>')? + tag_start];
    let href = tag.split("href=\"").nth(1)?;
    Some(href[..href.find('"')?].to_string())
}

#[test]
fn mixed_picks_play_in_the_order_they_were_made() {
    let fx = Fixture::new();
    // Picked as 1 video, 2 photo, 3 song.
    let items = share_in_pick_order(&fx, &["clip.mp4", "beach.jpg", "song.mp3"]);
    let listed: Vec<_> = fx.server.items().into_iter().map(|i| i.id).collect();
    assert_eq!(listed, items.iter().map(|i| i.id.clone()).collect::<Vec<_>>(), "the page lists them as picked");

    let first = page(&fx, &items[0]);
    assert!(first.contains("Play all in order"), "a mix plays in order, not as a slideshow");
    assert_eq!(link(&first, "next"), Some(page_path(&fx, &items[1])), "1 goes on to 2, a photo after a video");
    assert!(link(&first, "first").is_none(), "a mix stops at the end");

    let second = page(&fx, &items[1]);
    assert_eq!(link(&second, "next"), Some(page_path(&fx, &items[2])), "2 goes on to 3, a song after a photo");

    let last = page(&fx, &items[2]);
    assert!(link(&last, "next").is_none(), "nothing after the last");
    assert!(link(&last, "first").is_none(), "and it does not start over");
}

#[test]
fn photos_alone_are_a_slideshow_that_starts_over() {
    let fx = Fixture::new();
    let items = share_in_pick_order(&fx, &["a.jpg", "b.jpg", "c.jpg"]);
    let first = page(&fx, &items[0]);
    assert!(first.contains("Play slideshow"));
    assert_eq!(link(&first, "next"), Some(page_path(&fx, &items[1])));
    let last = page(&fx, &items[2]);
    assert!(link(&last, "next").is_none());
    assert_eq!(link(&last, "first"), Some(page_path(&fx, &items[0])), "the last photo goes back to the first");
}

#[test]
fn one_file_plays_on_its_own() {
    let fx = Fixture::new();
    let items = share_in_pick_order(&fx, &["clip.mp4"]);
    let html = page(&fx, &items[0]);
    assert!(!html.contains("id=\"show\""), "nothing to play in order");
    assert!(link(&html, "next").is_none());
}
