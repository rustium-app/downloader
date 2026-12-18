//! Settings the app changes while the engine runs (settings branch): a folder
//! per kind of file, the queue size and the connection count.

mod common;

use common::*;
use rustium_engine::{DownloadState, Engine, EngineConfig, FileKind, Folders};

fn engine(dirs: &TestDirs, max_active: usize) -> Engine {
    let config = EngineConfig { max_active, ..dirs.config(4) };
    Engine::with_networks(config, vec![network("lo", "127.0.0.1")]).unwrap()
}

#[test]
fn each_kind_lands_in_its_own_folder() {
    let server = start(test_data(2 * MB));
    let dirs = TestDirs::new("folders");
    let engine = engine(&dirs, 3);
    let videos = dirs.root.join("my videos");
    engine.set_folders(Folders {
        default: dirs.root.join("downloads"),
        by_kind: vec![(FileKind::Video, videos.clone())],
    });

    let clip = engine.add(&server.url("/files/clip.mp4")).unwrap();
    let notes = engine.add(&server.url("/files/notes.bin")).unwrap();
    let clip = wait_for(&engine, clip, 60, completed);
    let notes = wait_for(&engine, notes, 60, completed);
    assert_eq!(clip.path.parent(), Some(videos.as_path()), "videos go to their own folder, made on the way");
    assert_eq!(notes.path.parent(), Some(dirs.root.join("downloads").as_path()), "the rest stay in the main one");
    assert_eq!(sha256_file(&clip.path), server.sha());
}

#[test]
fn raising_the_queue_size_starts_waiting_downloads() {
    let server = start(test_data(8 * MB));
    server.set_rate(256 * 1024);
    let dirs = TestDirs::new("queue");
    let engine = engine(&dirs, 1);
    let first = engine.add(&server.url("/files/a.bin")).unwrap();
    let second = engine.add(&server.url("/files/b.bin")).unwrap();
    wait_for(&engine, first, 30, |s| s.state == DownloadState::Downloading);
    assert_eq!(find(&engine, second).state, DownloadState::Queued);

    engine.set_max_active(2);
    assert_eq!(engine.max_active(), 2);
    wait_for(&engine, second, 30, |s| s.state == DownloadState::Downloading);

    engine.set_connections_per_network(2);
    assert_eq!(engine.default_connections(), 2);
    server.set_rate(0);
    for id in [first, second] {
        wait_for(&engine, id, 60, completed);
    }
}
