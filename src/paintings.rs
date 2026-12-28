//! The paintings that are not in the program, to keep the download small. Each is a picture and nothing else, and lies at
//! a fixed place on GitHub. A short-lived copy of this program gets the wanted ones and keeps only what is exactly the
//! file that this program knows by its SHA-256. Until one is there, a small copy of it is shown.
use crate::{data_file, update, SCENES};
use std::path::{Path, PathBuf};
use std::process::{Child, Command};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::time::{Duration, Instant};
use std::{fs, thread};
use windows::Win32::Security::Cryptography::{BCryptHash, BCRYPT_SHA256_ALG_HANDLE};

// AWAY: the scene, where its painting lies, its size and its SHA-256; COMMIT: the state of the source that has them
include!(concat!(env!("OUT_DIR"), "/away.rs"));

/// Starts the program only to get paintings: all, or those with the numbers that follow.
pub const GET: &str = "--get-paintings";
/// Why it stopped.
pub const OFFLINE: i32 = 1;
pub const DAMAGED: i32 = 2;
pub const NO_ROOM: i32 = 3;
const AT_ONCE: usize = 3;

static HERE: [AtomicBool; AWAY.len()] = [const { AtomicBool::new(false) }; AWAY.len()];

/// The place in `AWAY` of a scene whose painting is not in the program.
pub fn away(scene: usize) -> Option<usize> {
    AWAY.iter().position(|a| a.0 == SCENES[scene].0)
}

/// Whether the scene can be shown as it should be.
pub fn here(scene: usize) -> bool {
    away(scene).map_or(true, |i| HERE[i].load(Relaxed))
}

/// The size of its painting, in bytes.
pub fn size(scene: usize) -> usize {
    away(scene).map_or(0, |i| AWAY[i].2)
}

/// The scenes whose painting is still to be had.
pub fn missing() -> Vec<usize> {
    (0..SCENES.len()).filter(|&s| !here(s)).collect()
}

fn folder() -> PathBuf {
    data_file("ini").with_file_name("paintings")
}

/// Another painting has another name, so an old one is never taken for it.
fn file(i: usize) -> String {
    AWAY[i].3[..8].iter().map(|b| format!("{b:02x}")).collect::<String>() + ".jpg"
}

/// Looks which ones are there.
pub fn refresh() {
    #[cfg(test)]
    if PRETEND.load(Relaxed) {
        return;
    }
    if AWAY.is_empty() {
        return;
    }
    let found: Vec<(String, u64)> = fs::read_dir(folder()).into_iter().flatten().flatten()
        .filter_map(|f| Some((f.file_name().into_string().ok()?, f.metadata().ok()?.len()))).collect();
    for i in 0..AWAY.len() {
        let name = file(i);
        HERE[i].store(found.iter().any(|f| f.0 == name && f.1 == AWAY[i].2 as u64), Relaxed);
    }
}

/// As if it had been downloaded, for looking at the window.
#[cfg(test)]
static PRETEND: AtomicBool = AtomicBool::new(false);
#[cfg(test)]
pub fn pretend(scene: usize, there: bool) {
    PRETEND.store(true, Relaxed);
    if let Some(i) = away(scene) {
        HERE[i].store(there, Relaxed);
    }
}

fn is_right(i: usize, bytes: &[u8]) -> bool {
    let mut hash = [0; 32];
    bytes.len() == AWAY[i].2 && unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, None, bytes, &mut hash) }.is_ok() && hash == AWAY[i].3
}

/// The painting of a scene, if it was downloaded. One that was damaged since counts as missing.
pub fn read(scene: usize) -> Option<Vec<u8>> {
    let i = away(scene).filter(|&i| HERE[i].load(Relaxed))?;
    #[cfg(test)]
    if PRETEND.load(Relaxed) {
        return None;
    }
    let path = folder().join(file(i));
    let bytes = fs::read(&path).ok().filter(|b| is_right(i, b));
    if bytes.is_none() {
        let _ = fs::remove_file(path);
        HERE[i].store(false, Relaxed);
    }
    bytes
}

/// Gets the paintings of these scenes in another process, the first ones first.
pub fn get(scenes: &[usize]) -> Option<Child> {
    if cfg!(test) {
        return None;
    }
    let numbers = scenes.iter().filter_map(|&s| Some(away(s)?.to_string()));
    Command::new(std::env::current_exe().ok()?).arg(GET).args(numbers).spawn().ok()
}

/// What that process does. Returns 0, or why it stopped.
pub fn get_here(numbers: impl Iterator<Item = String>) -> i32 {
    update::no_waiting();
    let numbers: Vec<usize> = numbers.filter_map(|n| n.parse().ok()).filter(|&n| n < AWAY.len()).collect();
    bring(&numbers, &folder(), &|i| update::fetch_either(&format!("/paintings/{}", file(i)), &format!("/sagnikvolt/SAGE/{COMMIT}/src/{}.jpg", AWAY[i].1), AWAY[i].2))
}

fn bring(numbers: &[usize], to: &Path, fetch: &(dyn Fn(usize) -> Option<Vec<u8>> + Sync)) -> i32 {
    if fs::create_dir_all(to).is_err() {
        return NO_ROOM;
    }
    // What a stopped download left behind
    for old in fs::read_dir(to).into_iter().flatten().flatten() {
        let long_ago = old.metadata().and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|t| t.as_secs() > 600));
        if long_ago && old.path().extension().is_some_and(|e| e == "part") {
            let _ = fs::remove_file(old.path());
        }
    }
    let next = AtomicUsize::new(0);
    let one = |i: usize| -> i32 {
        let path = to.join(file(i));
        if fs::read(&path).is_ok_and(|b| is_right(i, &b)) {
            return 0;
        }
        let mut why = OFFLINE;
        for pause in [0, 700, 2500] {
            thread::sleep(Duration::from_millis(if cfg!(test) { 0 } else { pause }));
            let Some(bytes) = fetch(i) else { continue };
            if !is_right(i, &bytes) {
                why = DAMAGED;
                continue;
            }
            // Under another name first, so that nobody ever sees half of it
            let part = to.join(format!("{}.{}.part", file(i), std::process::id()));
            if fs::write(&part, bytes).and_then(|_| fs::rename(&part, &path)).is_err() {
                let _ = fs::remove_file(&part);
                return NO_ROOM;
            }
            return 0;
        }
        why
    };
    thread::scope(|scope| {
        let workers: Vec<_> = (0..AT_ONCE).map(|_| scope.spawn(|| {
            while let Some(&i) = numbers.get(next.fetch_add(1, Relaxed)) {
                let why = one(i);
                if why != 0 {
                    next.store(numbers.len(), Relaxed); // the others would end the same way
                    return why;
                }
            }
            0
        })).collect();
        workers.into_iter().map(|w| w.join().unwrap_or(OFFLINE)).max().unwrap_or(0)
    })
}

/// For the uninstaller.
pub fn forget() {
    let _ = fs::remove_dir_all(folder());
}

/// The wallpaper's part: the painting of the wallpaper that is on can be missing after an update of SAGE.
#[derive(Default)]
pub struct Need {
    getting: Option<Child>,
    tried: Option<Instant>,
}

impl Need {
    /// Called about twice a second. Returns whether it has just come. `on`: SAGE may go online by itself.
    pub fn step(&mut self, on: bool, scene: usize) -> bool {
        if here(scene) {
            return false;
        }
        refresh();
        if here(scene) {
            return true;
        }
        if let Some(child) = &mut self.getting {
            if matches!(child.try_wait(), Ok(None)) {
                return false;
            }
            self.getting = None;
        }
        if on && self.tried.map_or(true, |t| t.elapsed() > Duration::from_secs(600)) {
            self.tried = Some(Instant::now());
            self.getting = get(&[scene]);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_is_right() {
        if !cfg!(feature = "share") {
            assert!(AWAY.is_empty() && missing().is_empty());
            return;
        }
        assert!(AWAY.len() >= 50 && COMMIT.len() == 40);
        for (i, a) in AWAY.iter().enumerate() {
            assert!(SCENES.iter().any(|s| s.0 == a.0), "{} is no wallpaper", a.0);
            assert!((50_000..4_000_000).contains(&a.2) && !a.1.contains(".."), "{}", a.0);
            assert_eq!(AWAY.iter().filter(|b| b.0 == a.0).count(), 1);
            let source = fs::read(format!("{}/src/{}.jpg", env!("CARGO_MANIFEST_DIR"), a.1)).unwrap();
            assert!(is_right(i, &source), "{} was painted again: run installer/paintings.py", a.0);
        }
        // The shelf begins with ten that are there from the start
        assert!(crate::gallery::best().iter().take(10).all(|&s| away(s).is_none()));
    }

    #[test]
    fn only_the_right_file_is_kept() {
        if AWAY.is_empty() {
            return;
        }
        let to = std::env::temp_dir().join(format!("sage-paintings-{}", std::process::id()));
        let source = |i: usize| fs::read(format!("{}/src/{}.jpg", env!("CARGO_MANIFEST_DIR"), AWAY[i].1)).ok();
        assert_eq!(bring(&[0, 1, 2, 3], &to, &|_| None), OFFLINE);
        assert_eq!(bring(&[0], &to, &|_| Some(b"<html>Please sign in</html>".to_vec())), DAMAGED);
        let changed = |i: usize| source(i).map(|mut b| { b[900] ^= 1; b });
        assert_eq!(bring(&[0], &to, &changed), DAMAGED);
        assert_eq!(fs::read_dir(&to).unwrap().count(), 0, "something wrong was kept");
        assert_eq!(bring(&[0, 1, 2, 3], &to, &source), 0);
        assert_eq!(fs::read_dir(&to).unwrap().count(), 4);
        assert!((0..4).all(|i| is_right(i, &fs::read(to.join(file(i))).unwrap())));
        // One that was damaged on the disk is brought again, a good one is not
        fs::write(to.join(file(1)), b"no").unwrap();
        assert_eq!(bring(&[0, 1], &to, &|i| if i == 1 { source(i) } else { None }), 0);
        assert!(is_right(1, &fs::read(to.join(file(1))).unwrap()));
        fs::remove_dir_all(to).unwrap();
    }
}
