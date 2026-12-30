//! The file being compiled, read again as source.

use super::file_items::FileItems;
use super::give_up::{Eval, GiveUp};
use super::value::Value;
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::SystemTime;
use syn::Block;

/// The items of a file, with the time it was modified.
type DatedItems = (Option<SystemTime>, Rc<FileItems>);

thread_local! {
    /// The items of each source file, read again when it changes (a
    /// rust-analyzer server lives across edits). Keyed Usage.
    static FILE_ITEMS: RefCell<HashMap<PathBuf, DatedItems>> = RefCell::new(HashMap::new());
}

/// The items of the file a program is in, for the time of one check.
///
/// # Assumptions
///
/// Lives within one macro call: parsed tokens are only valid within the call
/// that made them.
#[derive(Default)]
pub struct ProgramFile {
    items: Rc<FileItems>,
    /// Fragment bodies parsed so far, by text. Keyed Usage.
    parsed: RefCell<HashMap<String, Rc<Block>>>,
}

impl ProgramFile {
    /// The file the macro is expanding in, so that `side(LOW)` with
    /// `const LOW: u8 = 0b00;` beside the program is known, and a fragment
    /// call can be followed. Any change to that file expands the macro
    /// again, so its items cannot be stale. Empty when there is no such file.
    pub fn from_call_site() -> Self {
        let path = proc_macro::is_available()
            .then(|| proc_macro::Span::call_site().local_file())
            .flatten();
        ProgramFile {
            items: path.map(cached_items).unwrap_or_default(),
            parsed: RefCell::default(),
        }
    }

    pub fn consts(&self) -> &HashMap<String, Value> {
        &self.items.consts
    }

    /// The parameter names of a fragment and its lowered body.
    pub fn fragment(&self, name: &str) -> Eval<(&[String], Rc<Block>)> {
        let (names, text) = self.items.fragments.get(name).ok_or(GiveUp)?;
        Ok((names, self.parsed_block(text)?))
    }
}

impl ProgramFile {
    fn parsed_block(&self, text: &str) -> Eval<Rc<Block>> {
        let mut parsed = self.parsed.borrow_mut();
        if let Some(block) = parsed.get(text) {
            return Ok(block.clone());
        }
        let block: Block = syn::parse_str(text).map_err(|_| GiveUp)?;
        let block = Rc::new(block);
        parsed.insert(text.to_string(), block.clone());
        Ok(block)
    }
}

fn cached_items(path: PathBuf) -> Rc<FileItems> {
    let metadata = std::fs::metadata(&path);
    let modified = metadata.and_then(|metadata| metadata.modified()).ok();
    FILE_ITEMS.with_borrow_mut(|cache| match cache.get(&path) {
        Some((when, items)) if modified.is_some() && *when == modified => items.clone(),
        _ => {
            let items = Rc::new(read_items(&path));
            cache.insert(path, (modified, items.clone()));
            items
        }
    })
}

/// None when the file cannot be read or parsed: the compiler says why.
fn read_items(path: &Path) -> FileItems {
    let text = std::fs::read_to_string(path).unwrap_or_default();
    syn::parse_file(&text).map_or_else(|_| FileItems::default(), |file| FileItems::from_file(&file))
}
