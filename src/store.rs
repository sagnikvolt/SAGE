//! What differs when Windows installed the program as a package, as the Microsoft Store does: the program's own
//! folder is read-only, and "Start with Windows" is a task that the package declares.
use std::path::PathBuf;
use std::sync::OnceLock;
use windows::core::{Result, HSTRING, PWSTR};
use windows::ApplicationModel::Activation::ActivationKind;
use windows::ApplicationModel::{AppInstance, StartupTask, StartupTaskState};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFamilyName;

/// The same as TaskId in installer/store.py.
const TASK: &str = "SageStartup";

/// The package's own data folder, or None for a normal copy. Windows removes it together with the package.
pub fn folder() -> Option<&'static PathBuf> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER.get_or_init(|| {
        let (mut name, mut len) = ([0u16; 256], 256);
        if unsafe { GetCurrentPackageFamilyName(&mut len, PWSTR(name.as_mut_ptr())) } != ERROR_SUCCESS {
            return None;
        }
        let family = String::from_utf16_lossy(&name[..(len as usize).saturating_sub(1)]);
        let local = PathBuf::from(std::env::var_os("LOCALAPPDATA")?);
        Some(local.join("Packages").join(family).join("LocalState"))
    })
    .as_ref()
}

/// Did Windows start this process at sign-in? The task cannot pass `--background`.
pub fn started_at_sign_in() -> bool {
    let kind = || AppInstance::GetActivatedEventArgs()?.Kind();
    folder().is_some() && kind().is_ok_and(|k| k == ActivationKind::StartupTask)
}

fn task() -> Result<StartupTask> {
    StartupTask::GetAsync(&HSTRING::from(TASK))?.get()
}

pub fn autostart() -> bool {
    let state = || task()?.State();
    state().is_ok_and(|s| s == StartupTaskState::Enabled || s == StartupTaskState::EnabledByPolicy)
}

/// Has no effect if the user turned the task off in Task Manager: only they can turn it on again, there.
pub fn set_autostart(on: bool) {
    let set = || {
        let task = task()?;
        if on { task.RequestEnableAsync()?.get().map(|_| ()) } else { task.Disable() }
    };
    if let Err(e) = set() {
        crate::log(&format!("{e:?}"));
    }
}
