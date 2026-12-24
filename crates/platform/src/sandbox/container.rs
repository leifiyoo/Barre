use std::collections::BTreeSet;
use std::ffi::c_void;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, HLOCAL, LocalFree};
use windows::Win32::Security::Authorization::{
    EXPLICIT_ACCESS_W, GRANT_ACCESS, GetNamedSecurityInfoW, SE_FILE_OBJECT, SetEntriesInAclW,
    SetNamedSecurityInfoW, TRUSTEE_IS_SID, TRUSTEE_W,
};
use windows::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeleteAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows::Win32::Security::{
    ACL, DACL_SECURITY_INFORMATION, FreeSid, NO_INHERITANCE, PSECURITY_DESCRIPTOR, PSID,
};
use windows::core::{HSTRING, PWSTR, Result};

/// `FILE_GENERIC_READ | FILE_GENERIC_EXECUTE`
const READ_AND_RUN: u32 = 0x0012_00A9;

/// The names that this process registered. Windows takes a registration apart and
/// builds it again even if the name is there. Two at once fail, and so does a
/// program that starts in between.
static REGISTERED: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());

/// The identity of the sandbox.
pub struct Container(PSID);

impl Container {
    /// Windows starts only containers that it knows, so the first start registers
    /// the name for this user. That also makes an empty folder in
    /// `AppData\Local\Packages`, the only one that the container may write to.
    pub fn new(name: &str) -> Result<Self> {
        let mut registered = REGISTERED.lock().unwrap_or_else(PoisonError::into_inner);
        if registered.contains(name) {
            return Self::known(&HSTRING::from(name));
        }
        let made = Self::register(&HSTRING::from(name))?;
        registered.insert(name.to_owned());
        Ok(made)
    }

    fn register(name: &HSTRING) -> Result<Self> {
        let about = windows::core::w!("Reads messages without access to anything else");
        // SAFETY: All strings are valid for the time of the call.
        let made = unsafe { CreateAppContainerProfile(name, name, about, None) };
        match made {
            Err(error) if error.code() == ERROR_ALREADY_EXISTS.into() => Self::known(name),
            made => made.map(Self),
        }
    }

    /// Only computes the identity from the name.
    fn known(name: &HSTRING) -> Result<Self> {
        // SAFETY: The string is valid for the time of the call.
        unsafe { DeriveAppContainerSidFromAppContainerName(name) }.map(Self)
    }

    pub fn sid(&self) -> PSID {
        self.0
    }

    /// Lets the sandbox read and run one program file.
    pub fn allow_reading(&self, program: &Path) -> Result<()> {
        let program = HSTRING::from(program);
        let mut old: *mut ACL = std::ptr::null_mut();
        let mut descriptor = PSECURITY_DESCRIPTOR::default();
        // SAFETY: All pointers are valid for the call. `old` points into
        // `descriptor`, which is freed at the end.
        unsafe {
            GetNamedSecurityInfoW(
                &program,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(&raw mut old),
                None,
                &raw mut descriptor,
            )
        }
        .ok()?;
        let _descriptor = Local(descriptor.0);
        let entry = EXPLICIT_ACCESS_W {
            grfAccessPermissions: READ_AND_RUN,
            grfAccessMode: GRANT_ACCESS,
            grfInheritance: NO_INHERITANCE,
            Trustee: TRUSTEE_W {
                TrusteeForm: TRUSTEE_IS_SID,
                ptstrName: PWSTR(self.0.0.cast()),
                ..Default::default()
            },
        };
        let mut new: *mut ACL = std::ptr::null_mut();
        // SAFETY: The entry names a SID that lives as long as `self`, and `old`
        // is still alive.
        unsafe { SetEntriesInAclW(Some(&[entry]), Some(old), &raw mut new) }.ok()?;
        let _new = Local(new.cast());
        // SAFETY: `new` is a complete list, freed only after this call.
        unsafe {
            SetNamedSecurityInfoW(
                &program,
                SE_FILE_OBJECT,
                DACL_SECURITY_INFORMATION,
                None,
                None,
                Some(new),
                None,
            )
        }
        .ok()
    }
}

impl Drop for Container {
    fn drop(&mut self) {
        // SAFETY: The SID was allocated for us, and nobody keeps a copy.
        unsafe { FreeSid(self.0) };
    }
}

/// Removes the name and its folder for this user, if they are there.
pub fn forget(name: &str) -> Result<()> {
    let mut registered = REGISTERED.lock().unwrap_or_else(PoisonError::into_inner);
    registered.remove(name);
    // SAFETY: The string is valid for the time of the call.
    unsafe { DeleteAppContainerProfile(&HSTRING::from(name)) }
}

/// Memory that Windows allocated for us.
pub struct Local(pub *mut c_void);

impl Drop for Local {
    fn drop(&mut self) {
        // SAFETY: The pointer comes from `LocalAlloc` or is null, which is fine.
        unsafe { LocalFree(Some(HLOCAL(self.0))) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The first sync reads many mails at once, each in a process of its own.
    #[test]
    fn many_can_ask_for_the_container_at_once() {
        let name = format!("Barre.TestMany{}", std::process::id());
        let failed: Vec<_> = std::thread::scope(|scope| {
            let ask = || (0..10).filter_map(|_| Container::new(&name).err());
            let threads: Vec<_> = (0..8)
                .map(|_| scope.spawn(move || ask().collect::<Vec<_>>()))
                .collect();
            let failed = threads.into_iter().flat_map(|one| one.join().unwrap());
            failed.collect()
        });
        forget(&name).unwrap();
        assert!(failed.is_empty(), "{} failed: {failed:?}", failed.len());
    }

    #[test]
    fn a_forgotten_container_leaves_no_folder() {
        let name = format!("Barre.Test{}", std::process::id());
        let packages = std::env::var("LOCALAPPDATA").unwrap() + "\\Packages\\";
        let folder = packages + &name;
        drop(Container::new(&name).unwrap());
        let made = Path::new(&folder).exists();
        forget(&name).unwrap();
        assert!(made && !Path::new(&folder).exists());
        forget(&name).unwrap();
    }
}
