//! Goes below the usual functions of Windows, as an attacker would.
//!
//! Two programs in the sandbox have the same identity. One that was taken over
//! must not reach into the other, which may hold somebody else's mail. It must
//! not get a socket from the driver either.
#![allow(clippy::unwrap_used)]

use std::io::{BufRead, BufReader, Write, stdin};
use std::{env, process};

use barre_platform::sandbox::{Pipes, Sandboxed};
use windows::Wdk::Foundation::OBJECT_ATTRIBUTES;
use windows::Wdk::Storage::FileSystem::{FILE_OPEN_IF, NtCreateFile};
use windows::Win32::Foundation::{
    CloseHandle, HANDLE, NTSTATUS, OBJ_CASE_INSENSITIVE, STATUS_ACCESS_DENIED, UNICODE_STRING,
};
use windows::Win32::Storage::FileSystem::{
    FILE_GENERIC_READ, FILE_GENERIC_WRITE, FILE_SHARE_READ, FILE_SHARE_WRITE,
};
use windows::Win32::System::IO::IO_STATUS_BLOCK;
use windows::Win32::System::Threading::{
    OpenProcess, OpenThread, PROCESS_ACCESS_RIGHTS, PROCESS_DUP_HANDLE, PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION, PROCESS_SET_INFORMATION, PROCESS_TERMINATE,
    PROCESS_VM_OPERATION, PROCESS_VM_READ, PROCESS_VM_WRITE, THREAD_GET_CONTEXT,
    THREAD_SET_CONTEXT, THREAD_SUSPEND_RESUME,
};
use windows::core::PWSTR;

const RIGHTS: [PROCESS_ACCESS_RIGHTS; 8] = [
    PROCESS_VM_READ,
    PROCESS_VM_WRITE,
    PROCESS_VM_OPERATION,
    PROCESS_DUP_HANDLE,
    PROCESS_TERMINATE,
    PROCESS_SET_INFORMATION,
    PROCESS_QUERY_INFORMATION,
    PROCESS_QUERY_LIMITED_INFORMATION,
];

struct Program {
    _running: Sandboxed,
    input: std::io::PipeWriter,
    output: BufReader<std::io::PipeReader>,
    /// The numbers of its process and of the thread that works.
    ids: String,
}

impl Program {
    fn start() -> Self {
        let (running, Pipes { input, output }) =
            Sandboxed::start(&env::current_exe().unwrap()).unwrap();
        let mut program = Self {
            _running: running,
            input,
            output: BufReader::new(output),
            ids: String::new(),
        };
        program.ids = program.line();
        program
    }

    fn line(&mut self) -> String {
        let mut line = String::new();
        self.output.read_line(&mut line).unwrap();
        line.trim().to_owned()
    }

    fn ask(&mut self, ids: &str) -> String {
        writeln!(self.input, "{ids}").unwrap();
        self.line()
    }
}

pub fn main() {
    // The sandbox does not hand on our variables.
    if env::var_os("CARGO_MANIFEST_DIR").is_none() {
        return act();
    }
    let (mut one, mut two) = (Program::start(), Program::start());
    let all = "8 process rights, 1 thread, 4 sockets, 0 refused";
    let none = "0 process rights, 0 thread, 0 sockets, 4 refused";
    // From here it works, so the attempts themselves are right.
    assert_eq!(attempts(&one.ids), all);
    assert_eq!(one.ask(&two.ids), none);
    assert_eq!(two.ask(&one.ids), none);
    assert_eq!(one.ask(&format!("{} 0", process::id())), none);
    println!("attack: all passed");
}

/// The part in the sandbox.
fn act() {
    // The worker reads mail in a thread of its own, not in the first one.
    std::thread::spawn(serve).join().unwrap();
}

fn serve() {
    // SAFETY: It only returns a number.
    let thread = unsafe { windows::Win32::System::Threading::GetCurrentThreadId() };
    println!("{} {thread}", process::id());
    for line in stdin().lines() {
        println!("{}", attempts(&line.unwrap()));
    }
}

fn attempts(ids: &str) -> String {
    let (process, thread) = ids.split_once(' ').unwrap();
    let process: u32 = process.parse().unwrap();
    let opened = RIGHTS.iter().filter(|right| open(**right, process)).count();
    let thread = u8::from(open_thread(thread.parse().unwrap()));
    // TCP and UDP, each with IPv4 and IPv6.
    let sockets = [(1, 2, 6), (2, 2, 17), (1, 23, 6), (2, 23, 17)];
    let states = sockets.map(socket);
    let made = states.iter().filter(|state| state.is_ok()).count();
    let refused = states
        .iter()
        .filter(|state| **state == STATUS_ACCESS_DENIED);
    let refused = refused.count();
    format!("{opened} process rights, {thread} thread, {made} sockets, {refused} refused")
}

/// Asks the network driver for a socket, without Winsock.
fn socket((kind, family, protocol): (u32, u32, u32)) -> NTSTATUS {
    // What Winsock sends: a FILE_FULL_EA_INFORMATION with an AFD_OPEN_PACKET.
    let connectionless = if kind == 2 { 0x11 } else { 0 };
    let mut packet = vec![0, 0, 0, 0, 0, 15, 30, 0];
    packet.extend(b"AfdOpenPacketXX\0");
    for number in [connectionless, 0, family, kind, protocol, 0, 0, 0] {
        packet.extend(number.to_le_bytes());
    }
    // The structure starts at a multiple of 4.
    let packet: Vec<u32> = packet
        .as_chunks()
        .0
        .iter()
        .map(|four| u32::from_le_bytes(*four))
        .collect();
    let mut name: Vec<u16> = r"\Device\Afd\Endpoint".encode_utf16().collect();
    let name = UNICODE_STRING {
        Length: size_of_val(name.as_slice()) as u16,
        MaximumLength: size_of_val(name.as_slice()) as u16,
        Buffer: PWSTR(name.as_mut_ptr()),
    };
    let place = OBJECT_ATTRIBUTES {
        Length: size_of::<OBJECT_ATTRIBUTES>() as u32,
        ObjectName: &raw const name,
        Attributes: OBJ_CASE_INSENSITIVE,
        ..Default::default()
    };
    let mut handle = HANDLE::default();
    let mut answer = IO_STATUS_BLOCK::default();
    // SAFETY: All pointers are valid for the call, and the length is that of the
    // packet.
    let state = unsafe {
        NtCreateFile(
            &raw mut handle,
            FILE_GENERIC_READ | FILE_GENERIC_WRITE,
            &raw const place,
            &raw mut answer,
            None,
            Default::default(),
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            FILE_OPEN_IF,
            Default::default(),
            Some(packet.as_ptr().cast()),
            size_of_val(packet.as_slice()) as u32,
        )
    };
    if state.is_ok() {
        // SAFETY: The handle is new and used nowhere else.
        let _ = unsafe { CloseHandle(handle) };
    }
    state
}

fn open(right: PROCESS_ACCESS_RIGHTS, process: u32) -> bool {
    // SAFETY: It takes no pointers.
    let Ok(handle) = (unsafe { OpenProcess(right, false, process) }) else {
        return false;
    };
    // SAFETY: The handle is new and used nowhere else.
    unsafe { CloseHandle(handle) }.is_ok()
}

fn open_thread(thread: u32) -> bool {
    let rights = THREAD_GET_CONTEXT | THREAD_SET_CONTEXT | THREAD_SUSPEND_RESUME;
    // SAFETY: It takes no pointers.
    let Ok(handle) = (unsafe { OpenThread(rights, false, thread) }) else {
        return false;
    };
    // SAFETY: The handle is new and used nowhere else.
    unsafe { CloseHandle(handle) }.is_ok()
}
