use windows::Win32::Security::Authorization::{
    ConvertStringSecurityDescriptorToSecurityDescriptorW, SDDL_REVISION_1,
};
use windows::Win32::Security::PSECURITY_DESCRIPTOR;
use windows::core::{HSTRING, Result};

use super::container::Local;

/// Who may do what with an object, written in the language of Windows (SDDL).
pub struct Rules(Local);

impl Rules {
    pub fn new(text: &str) -> Result<Self> {
        let mut rules = PSECURITY_DESCRIPTOR::default();
        // SAFETY: The string is valid for the call and `rules` receives the
        // result.
        unsafe {
            ConvertStringSecurityDescriptorToSecurityDescriptorW(
                &HSTRING::from(text),
                SDDL_REVISION_1,
                &raw mut rules,
                None,
            )
        }?;
        Ok(Self(Local(rules.0)))
    }

    /// Valid as long as `self`.
    pub fn pointer(&self) -> PSECURITY_DESCRIPTOR {
        PSECURITY_DESCRIPTOR(self.0.0)
    }
}
