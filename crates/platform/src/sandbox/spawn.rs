use std::ffi::c_void;
use std::os::windows::io::{FromRawHandle, OwnedHandle};
use std::path::Path;

use windows::Win32::Foundation::{HANDLE_FLAG_INHERIT, SetHandleInformation};
use windows::Win32::Security::{SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES};
use windows::Win32::System::Threading::{
    CREATE_SUSPENDED, CREATE_UNICODE_ENVIRONMENT, CreateProcessW, DETACHED_PROCESS,
    DeleteProcThreadAttributeList, EXTENDED_STARTUPINFO_PRESENT, InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST, PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY,
    PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, PROC_THREAD_ATTRIBUTE_HANDLE_LIST,
    PROC_THREAD_ATTRIBUTE_JOB_LIST, PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION, ResumeThread,
    STARTF_FORCEOFFFEEDBACK, STARTF_USESTDHANDLES, STARTUPINFOEXW, UpdateProcThreadAttribute,
};
use windows::core::{Error, HSTRING, PWSTR, Result};

use super::container::Container;
use super::job::Job;
use super::raw;
use super::rules::Rules;
use super::token;

/// Things the program does not need, and that attacks like to use. The numbers
/// are `PROCESS_CREATION_MITIGATION_POLICY_*` from `winbase.h`.
const MITIGATIONS: u64 = 1 // no code in data
    | 1 << 8 // move everything in memory, also what does not ask for it
    | 1 << 12 // end at a broken heap
    | 1 << 16 // random addresses
    | 1 << 20 // from the whole range
    | 1 << 24 // end at a wrong handle
    | 1 << 28 // no window system
    | 1 << 32 // no plug-ins of the window system
    | 1 << 36 // no code made at run time
    | 1 << 48 // no fonts from files
    | 1 << 52 // no libraries from the network
    | 1 << 56 // none that a container wrote
    | 1 << 60; // system libraries first

/// `PROCESS_CREATION_ALL_APPLICATION_PACKAGES_OPT_OUT`: gives up what every
/// container may read.
const LESS_PRIVILEGED: u32 = 1;
/// `PROCESS_CREATION_CHILD_PROCESS_RESTRICTED`
const NO_CHILDREN: u32 = 1;

/// Only we and Windows may touch the process and its threads. All workers have the same identity,
/// and by default Windows lets one open the other.
const OURS_ALONE: &str = "D:P(A;;GA;;;OW)(A;;GA;;;SY)";

pub struct Suspended {
    pub process: OwnedHandle,
    thread: OwnedHandle,
}

impl Suspended {
    pub fn resume(&self) -> Result<()> {
        // SAFETY: The handle is valid as long as `self`.
        match unsafe { ResumeThread(raw(&self.thread)) } {
            u32::MAX => Err(Error::from_thread()),
            _ => Ok(()),
        }
    }
}

/// Creates the process with all its limits, but does not let it run yet.
pub fn suspended(
    program: &Path,
    container: &Container,
    job: &Job,
    input: &OwnedHandle,
    output: &OwnedHandle,
) -> Result<Suspended> {
    let pipes = [raw(input), raw(output)];
    for pipe in pipes {
        // SAFETY: The handle is valid and ours.
        unsafe { SetHandleInformation(pipe, HANDLE_FLAG_INHERIT.0, HANDLE_FLAG_INHERIT) }?;
    }
    // No capabilities. The list must be a null pointer then.
    let identity = SECURITY_CAPABILITIES {
        AppContainerSid: container.sid(),
        ..Default::default()
    };
    let jobs = [job.handle()];
    let mut list = Attributes::new(6)?;
    list.set(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &identity)?;
    list.set(
        PROC_THREAD_ATTRIBUTE_ALL_APPLICATION_PACKAGES_POLICY,
        &LESS_PRIVILEGED,
    )?;
    list.set(PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, &NO_CHILDREN)?;
    list.set(PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, &MITIGATIONS)?;
    // Without this list it would get every handle that can be inherited.
    list.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &pipes)?;
    // In the job from the first moment, not only after the start.
    list.set(PROC_THREAD_ATTRIBUTE_JOB_LIST, &jobs)?;

    let rules = Rules::new(OURS_ALONE)?;
    let access = SECURITY_ATTRIBUTES {
        nLength: size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: rules.pointer().0,
        bInheritHandle: false.into(),
    };
    let mut start = STARTUPINFOEXW {
        lpAttributeList: list.pointer(),
        ..Default::default()
    };
    start.StartupInfo.cb = size_of::<STARTUPINFOEXW>() as u32;
    // Without the second, Windows shows the busy pointer for a moment at each
    // start, and a mailbox takes one start per message.
    start.StartupInfo.dwFlags = STARTF_USESTDHANDLES | STARTF_FORCEOFFFEEDBACK;
    start.StartupInfo.hStdInput = raw(input);
    start.StartupInfo.hStdOutput = raw(output);
    let program = HSTRING::from(program);
    let mut line: Vec<u16> = format!("\"{program}\"\0").encode_utf16().collect();
    // Our variables can hold secrets, and they name the user. Windows wants this
    // one for every container, but any folder will do.
    let environment: Vec<u16> = "LOCALAPPDATA=C:\\\0\0".encode_utf16().collect();
    let mut made = PROCESS_INFORMATION::default();
    // Detached: a console would be a second process, which the job forbids.
    // SAFETY: All pointers live until the call returns, also those in the list.
    // The command line can be changed and ends with a zero, the environment
    // ends with two.
    unsafe {
        CreateProcessW(
            &program,
            Some(PWSTR(line.as_mut_ptr())),
            Some(&raw const access),
            Some(&raw const access),
            true,
            EXTENDED_STARTUPINFO_PRESENT
                | CREATE_SUSPENDED
                | DETACHED_PROCESS
                | CREATE_UNICODE_ENVIRONMENT,
            Some(environment.as_ptr().cast()),
            windows::core::w!("C:\\"),
            (&raw const start).cast(),
            &raw mut made,
        )
    }?;
    // SAFETY: The handle is new, valid and owned by nobody else.
    let process = unsafe { OwnedHandle::from_raw_handle(made.hProcess.0) };
    // SAFETY: As above.
    let thread = unsafe { OwnedHandle::from_raw_handle(made.hThread.0) };
    // The rules above are only for the process and its first thread. If this
    // fails, dropping the job ends the process before it ran.
    token::set_default_rules(&process, &rules)?;
    Ok(Suspended { process, thread })
}

/// The list of extras for `CreateProcessW`. It keeps pointers to the values, so
/// it borrows them.
struct Attributes<'a> {
    memory: Vec<u64>,
    values: std::marker::PhantomData<&'a ()>,
}

impl<'a> Attributes<'a> {
    fn new(count: u32) -> Result<Self> {
        let mut size = 0;
        // SAFETY: Without memory the call only reports the size.
        let _ = unsafe { InitializeProcThreadAttributeList(None, count, None, &raw mut size) };
        let mut memory = vec![0_u64; size.div_ceil(8)];
        let list = LPPROC_THREAD_ATTRIBUTE_LIST(memory.as_mut_ptr().cast());
        // SAFETY: The memory is as large as Windows asked for.
        unsafe { InitializeProcThreadAttributeList(Some(list), count, None, &raw mut size) }?;
        Ok(Self {
            memory,
            values: std::marker::PhantomData,
        })
    }

    fn pointer(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        LPPROC_THREAD_ATTRIBUTE_LIST(self.memory.as_mut_ptr().cast())
    }

    fn set<T>(&mut self, name: u32, value: &'a T) -> Result<()> {
        let list = self.pointer();
        let start: *const T = value;
        // SAFETY: The list was initialized, and the value lives longer than it.
        unsafe {
            UpdateProcThreadAttribute(
                list,
                0,
                name as usize,
                Some(start.cast::<c_void>()),
                size_of::<T>(),
                None,
                None,
            )
        }
    }
}

impl Drop for Attributes<'_> {
    fn drop(&mut self) {
        let list = self.pointer();
        // SAFETY: The list was initialized and is not used any more.
        unsafe { DeleteProcThreadAttributeList(list) };
    }
}
