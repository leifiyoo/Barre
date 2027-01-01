//! Limits for a message that comes from the worker.
//!
//! A worker that was taken over can send anything that fits into the frame. One
//! byte is enough for an empty block, which takes 60 times that in memory, and a
//! few thousand bytes nest blocks until the stack overflows.

use std::cell::Cell;
use std::fmt;
use std::marker::PhantomData;

use serde::de::{Deserialize, Deserializer, Error, SeqAccess, Visitor};

/// The parser stays far below this, with addresses, blocks and runs of text
/// counted together.
const MOST_PARTS: usize = 200_000;
/// `to_blocks` stays below this.
const DEEPEST: usize = 32;

thread_local! {
    static PARTS: Cell<usize> = const { Cell::new(0) };
    static DEPTH: Cell<usize> = const { Cell::new(0) };
}

/// Call this before each message.
pub fn start() {
    PARTS.set(0);
}

/// Counts one level until it is dropped.
pub struct Level(());

pub fn go_deeper<E: Error>() -> Result<Level, E> {
    DEPTH.set(DEPTH.get() + 1);
    let level = Level(());
    if DEPTH.get() > DEEPEST {
        return Err(E::custom("blocks are nested too deep"));
    }
    Ok(level)
}

impl Drop for Level {
    fn drop(&mut self) {
        DEPTH.set(DEPTH.get().saturating_sub(1));
    }
}

/// Counts itself before it is read.
struct Part<T>(T);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Part<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        PARTS.set(PARTS.get() + 1);
        if PARTS.get() > MOST_PARTS {
            return Err(D::Error::custom("the message has too many parts"));
        }
        T::deserialize(deserializer).map(Self)
    }
}

struct Few<T>(Vec<T>);

impl<'de, T: Deserialize<'de>> Deserialize<'de> for Few<T> {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let parts = Vec::<Part<T>>::deserialize(deserializer)?;
        Ok(Self(parts.into_iter().map(|part| part.0).collect()))
    }
}

pub fn few<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    Few::deserialize(deserializer).map(|few| few.0)
}

pub fn few_lists<'de, D, T>(deserializer: D) -> Result<Vec<Vec<T>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let lists: Vec<Few<T>> = few(deserializer)?;
    Ok(lists.into_iter().map(|list| list.0).collect())
}

pub fn few_tables<'de, D, T>(deserializer: D) -> Result<Vec<Vec<Vec<T>>>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    let rows: Vec<Few<Few<T>>> = few(deserializer)?;
    let cells = |row: Few<Few<T>>| row.0.into_iter().map(|cell| cell.0).collect();
    Ok(rows.into_iter().map(cells).collect())
}

/// Rejects an overlong list before reserving space for untrusted entries.
/// Readers that don't know the length up front are bounded as well.
pub fn at_most<'de, D, T, const MAX: usize>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: Deserializer<'de>,
    T: Deserialize<'de>,
{
    struct Entries<T, const MAX: usize>(PhantomData<T>);

    impl<'de, T: Deserialize<'de>, const MAX: usize> Visitor<'de> for Entries<T, MAX> {
        type Value = Vec<T>;

        fn expecting(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
            write!(out, "at most {MAX} entries")
        }

        fn visit_seq<A: SeqAccess<'de>>(self, mut entries: A) -> Result<Self::Value, A::Error> {
            if entries.size_hint().is_some_and(|size| size > MAX) {
                return Err(A::Error::custom("the list is too long"));
            }
            // An announced length is not evidence that the entries exist.
            let mut list = Vec::new();
            while let Some(entry) = entries.next_element()? {
                if list.len() == MAX {
                    return Err(A::Error::custom("the list is too long"));
                }
                list.push(entry);
            }
            Ok(list)
        }
    }

    deserializer.deserialize_seq(Entries::<T, MAX>(PhantomData))
}
