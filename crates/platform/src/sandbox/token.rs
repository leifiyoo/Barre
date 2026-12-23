//! Checks what a process may do before it runs.

use std::ffi::c_void;
use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::{
    AccessCheck, DuplicateTokenEx, EqualSid, GENERIC_MAPPING, GetTokenInformation, PRIVILEGE_SET,
    PSECURITY_DESCRIPTOR, PSID, SecurityImpersonation, TOKEN_APPCONTAINER_INFORMATION,
    TOKEN_DUPLICATE, TOKEN_GROUPS, TOKEN_INFORMATION_CLASS, TOKEN_QUERY, TokenAppContainerSid,
    TokenCapabilities, TokenImpersonation, TokenIsAppContainer,
};
use windows::Win32::System::Threading::OpenProcessToken;
use windows::core::{BOOL, Error, HSTRING, Result};

use super::container::Local;
use super::raw;

/// Every container has this name, unless it is a less privileged one.
const ALL_PACKAGES: &str = "S-1-15-2-1";
/// Every container has this one.
const ALL_RESTRICTED_PACKAGES: &str = "S-1-15-2-2";

/// Whether the process runs in this container, without capabilities, and without
/// the rights that every normal container has.
pub fn is_contained(process: &OwnedHandle, container: PSID) -> Result<bool> {
    let mut token = HANDLE::default();
    let access = TOKEN_QUERY | TOKEN_DUPLICATE;
    // SAFETY: The process handle is valid and `token` receives the result.
    unsafe { OpenProcessToken(raw(process), access, &raw mut token) }?;
    // SAFETY: The handle is new, valid and owned by nobody else.
    let token = unsafe { OwnedHandle::from_raw_handle(token.0) };

    // The flag has 4 bytes, the lower half of the first number.
    if query(&token, TokenIsAppContainer)?.first() != Some(&1) {
        return Ok(false);
    }
    let groups = query(&token, TokenCapabilities)?;
    // SAFETY: Windows filled the buffer with this structure. It is aligned to 8
    // bytes and at least as large.
    let groups = unsafe { &*groups.as_ptr().cast::<TOKEN_GROUPS>() };
    let info = query(&token, TokenAppContainerSid)?;
    // SAFETY: As above.
    let info = unsafe { &*info.as_ptr().cast::<TOKEN_APPCONTAINER_INFORMATION>() };
    if groups.GroupCount != 0 || info.TokenAppContainer.is_invalid() {
        return Ok(false);
    }
    // SAFETY: Both are valid. The first points into `info`.
    if unsafe { EqualSid(info.TokenAppContainer, container) }.is_err() {
        return Ok(false);
    }
    // Windows has a number for "less privileged", but no version answers it. So
    // we let it decide about something that only a normal container may open. The
    // second question shows that the first one was asked right.
    Ok(!may_open(&token, ALL_PACKAGES)? && may_open(&token, ALL_RESTRICTED_PACKAGES)?)
}

/// Whether the token may read something that is open to everyone outside of
/// containers, and inside of them to `packages`.
fn may_open(token: &OwnedHandle, packages: &str) -> Result<bool> {
    let mut copy = HANDLE::default();
    // SAFETY: The token is valid and `copy` receives the result.
    unsafe {
        DuplicateTokenEx(
            raw(token),
            TOKEN_QUERY,
            None,
            SecurityImpersonation,
            TokenImpersonation,
            &raw mut copy,
        )
    }?;
    // SAFETY: The handle is new, valid and owned by nobody else.
    let copy = unsafe { OwnedHandle::from_raw_handle(copy.0) };
    let rules = HSTRING::from(format!("O:SYG:SYD:(A;;1;;;WD)(A;;1;;;{packages})"));
    let mut thing = PSECURITY_DESCRIPTOR::default();
    // SAFETY: The string is valid for the call and `thing` receives the result.
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            &rules,
            SDDL_REVISION_1,
            &raw mut thing,
            None,
        )
    }?;
    let _thing = Local(thing.0);
    let mapping = GENERIC_MAPPING {
        GenericRead: 1,
        ..Default::default()
    };
    let mut privileges = PRIVILEGE_SET::default();
    let mut size = size_of_val(&privileges) as u32;
    let mut granted = 0;
    let mut allowed = BOOL::default();
    // SAFETY: All pointers are valid for the call, and `size` is the size of
    // `privileges`.
    unsafe {
        AccessCheck(
            thing,
            raw(&copy),
            1,
            &raw const mapping,
            Some(&raw mut privileges),
            &raw mut size,
            &raw mut granted,
            &raw mut allowed,
        )
    }?;
    Ok(allowed.as_bool())
}

/// A piece of the token, in a buffer that is aligned for every structure.
fn query(token: &OwnedHandle, class: TOKEN_INFORMATION_CLASS) -> Result<Vec<u64>> {
    let mut size = 0;
    // SAFETY: Without a buffer the call only reports the size.
    let _ = unsafe { GetTokenInformation(raw(token), class, None, 0, &raw mut size) };
    if size == 0 {
        return Err(Error::from_thread());
    }
    let mut buffer = vec![0_u64; (size as usize).div_ceil(8).max(8)];
    let room = size_of_val(buffer.as_slice()) as u32;
    let start = buffer.as_mut_ptr().cast::<c_void>();
    // SAFETY: `start` and `room` describe the buffer.
    unsafe { GetTokenInformation(raw(token), class, Some(start), room, &raw mut size) }?;
    Ok(buffer)
}
