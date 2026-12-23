use std::ffi::CStr;
use std::os::raw::c_char;

fn char_val(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some((b - b'0') as u32),
        b'A'..=b'Z' => Some((b - b'A' + 10) as u32),
        b'<' => Some(0),
        _ => None,
    }
}

fn check_digit(field: &str) -> Option<char> {
    const W: [u32; 3] = [7, 3, 1];
    let mut sum = 0u32;
    for (i, &b) in field.as_bytes().iter().enumerate() {
        sum += char_val(b)? * W[i % 3];
    }
    Some((b'0' + (sum % 10) as u8) as char)
}

pub fn validate_td3_line2(line2: &str) -> i32 {
    let s = line2.trim().to_ascii_uppercase();
    if s.len() != 44 {
        return -2;
    }
    let b = s.as_bytes();
    let doc = &s[0..9];
    let doc_chk = b[9] as char;
    let birth = &s[13..19];
    let birth_chk = b[19] as char;
    let exp = &s[21..27];
    let exp_chk = b[27] as char;
    let opt = &s[28..42];
    let comp_chk = b[43] as char;

    if check_digit(doc) != Some(doc_chk) {
        return -3;
    }
    if check_digit(birth) != Some(birth_chk) {
        return -4;
    }
    if check_digit(exp) != Some(exp_chk) {
        return -5;
    }
    let comp = format!("{doc}{doc_chk}{birth}{birth_chk}{exp}{exp_chk}{opt}");
    if check_digit(&comp) != Some(comp_chk) {
        return -6;
    }
    0
}

#[no_mangle]
pub extern "C" fn mrz_core_validate_td3_c(ptr: *const c_char) -> i32 {
    if ptr.is_null() {
        return -1;
    }
    let Ok(s) = unsafe { CStr::from_ptr(ptr) }.to_str() else {
        return -1;
    };
    validate_td3_line2(s)
}

#[cfg(feature = "jni")]
mod android_jni {
    use super::validate_td3_line2;
    use jni::objects::{JClass, JString};
    use jni::sys::jint;
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_com_example_nfcdoclab_MainActivity_checkTd3Native(
        mut env: JNIEnv,
        _thiz: JClass,
        line2: JString,
    ) -> jint {
        let Ok(jstr) = env.get_string(&line2) else {
            return -1;
        };
        let Ok(rust_str) = jstr.to_str() else {
            return -1;
        };
        validate_td3_line2(rust_str)
    }
}
