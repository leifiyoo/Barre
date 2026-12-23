use std::os::windows::io::{FromRawHandle, OwnedHandle};

use windows::Win32::Foundation::HANDLE;
use windows::Win32::System::JobObjects::{
    CreateJobObjectW, JOB_OBJECT_LIMIT_ACTIVE_PROCESS, JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION,
    JOB_OBJECT_LIMIT_JOB_MEMORY, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows::core::Result;

use super::raw;

/// A 60 MB mail and a picture of 40 megapixels both need less.
const MOST_MEMORY: usize = 512 * 1024 * 1024;

/// Limits memory, allows one process, and ends it when the last handle closes.
/// Windows closes ours even if Barre crashes.
pub struct Job(OwnedHandle);

impl Job {
    pub fn new() -> Result<Self> {
        // SAFETY: Both arguments may be empty.
        let handle = unsafe { CreateJobObjectW(None, None) }?;
        // SAFETY: The handle is new, valid and owned by nobody else.
        let job = Self(unsafe { OwnedHandle::from_raw_handle(handle.0) });
        let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_ACTIVE_PROCESS
            | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
            | JOB_OBJECT_LIMIT_JOB_MEMORY
            | JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
            | JOB_OBJECT_LIMIT_PROCESS_MEMORY;
        limits.BasicLimitInformation.ActiveProcessLimit = 1;
        limits.ProcessMemoryLimit = MOST_MEMORY;
        limits.JobMemoryLimit = MOST_MEMORY;
        // SAFETY: The pointer and the size describe `limits`, which is the
        // structure that this class of information asks for.
        unsafe {
            SetInformationJobObject(
                job.handle(),
                JobObjectExtendedLimitInformation,
                (&raw const limits).cast(),
                size_of_val(&limits) as u32,
            )
        }?;
        Ok(job)
    }

    pub fn handle(&self) -> HANDLE {
        raw(&self.0)
    }

    pub fn kill(&self) {
        // SAFETY: The handle is valid as long as `self`. It only fails if the
        // process is gone, which is what we want.
        let _ = unsafe { TerminateJobObject(self.handle(), 1) };
    }
}
