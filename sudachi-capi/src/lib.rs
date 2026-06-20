use std::cell::RefCell;
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};
use std::panic::AssertUnwindSafe;
use std::path::PathBuf;
use std::ptr;
use std::sync::Arc;

use sudachi::analysis::stateless_tokenizer::StatelessTokenizer;
use sudachi::analysis::{Mode, Tokenize};
use sudachi::config::Config;
use sudachi::dic::dictionary::JapaneseDictionary;

pub struct SudachiTokenizer {
    tokenizer: StatelessTokenizer<Arc<JapaneseDictionary>>,
}

thread_local! {
    static LAST_ERROR: RefCell<Option<CString>> = const { RefCell::new(None) };
}

fn set_last_error(message: impl Into<String>) {
    let message = message.into().replace('\0', "\\0");
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = CString::new(message).ok();
    });
}

fn clear_last_error() {
    LAST_ERROR.with(|slot| {
        *slot.borrow_mut() = None;
    });
}

unsafe fn required_str<'a>(ptr: *const c_char, name: &str) -> Result<&'a str, String> {
    if ptr.is_null() {
        return Err(format!("{name} must not be null"));
    }
    CStr::from_ptr(ptr)
        .to_str()
        .map_err(|e| format!("{name} must be valid UTF-8: {e}"))
}

fn parse_mode(mode: c_int) -> Result<Mode, String> {
    match mode {
        0 => Ok(Mode::A),
        1 => Ok(Mode::B),
        2 => Ok(Mode::C),
        _ => Err(format!("invalid mode {mode}; expected 0(A), 1(B), or 2(C)")),
    }
}

#[no_mangle]
pub unsafe extern "C" fn sudachi_tokenizer_new(
    dictionary_path: *const c_char,
) -> *mut SudachiTokenizer {
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| -> Result<_, String> {
        let dictionary_path = required_str(dictionary_path, "dictionary_path")?;
        let config = Config::new(None, None, Some(PathBuf::from(dictionary_path)))
            .map_err(|e| format!("failed to load config: {e}"))?;
        let dictionary = JapaneseDictionary::from_cfg(&config)
            .map_err(|e| format!("failed to load dictionary: {e}"))?;
        let tokenizer = StatelessTokenizer::new(Arc::new(dictionary));

        Ok(Box::into_raw(Box::new(SudachiTokenizer { tokenizer })))
    }));

    match result {
        Ok(Ok(tokenizer)) => {
            clear_last_error();
            tokenizer
        }
        Ok(Err(e)) => {
            set_last_error(e);
            ptr::null_mut()
        }
        Err(_) => {
            set_last_error("panic while creating Sudachi tokenizer");
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn sudachi_tokenizer_free(tokenizer: *mut SudachiTokenizer) {
    if !tokenizer.is_null() {
        drop(Box::from_raw(tokenizer));
    }
}

#[no_mangle]
pub unsafe extern "C" fn sudachi_tokenize_to_string(
    tokenizer: *mut SudachiTokenizer,
    input: *const c_char,
    mode: c_int,
) -> *mut c_char {
    let result = std::panic::catch_unwind(AssertUnwindSafe(|| -> Result<_, String> {
        if tokenizer.is_null() {
            return Err("tokenizer must not be null".to_owned());
        }

        let input = required_str(input, "input")?;
        let mode = parse_mode(mode)?;
        let morphemes = (*tokenizer)
            .tokenizer
            .tokenize(input, mode, false)
            .map_err(|e| format!("tokenization failed: {e}"))?;

        let mut output = String::new();
        for morpheme in morphemes.iter() {
            output.push_str(&morpheme.surface());
            output.push('\t');
            output.push_str(morpheme.reading_form());
            output.push('\t');
            output.push_str(&morpheme.part_of_speech().join(","));
            output.push('\n');
        }
        output.push_str("EOS\n");

        CString::new(output)
            .map(CString::into_raw)
            .map_err(|e| format!("result contained an unexpected NUL byte: {e}"))
    }));

    match result {
        Ok(Ok(output)) => {
            clear_last_error();
            output
        }
        Ok(Err(e)) => {
            set_last_error(e);
            ptr::null_mut()
        }
        Err(_) => {
            set_last_error("panic while tokenizing text");
            ptr::null_mut()
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn sudachi_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(CString::from_raw(value));
    }
}

#[no_mangle]
pub extern "C" fn sudachi_last_error() -> *const c_char {
    LAST_ERROR.with(|slot| match slot.borrow().as_ref() {
        Some(error) => error.as_ptr(),
        None => ptr::null(),
    })
}
