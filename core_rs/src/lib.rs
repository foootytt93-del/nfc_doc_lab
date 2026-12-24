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
    let opt_chk = b[42] as char;
    let comp_chk = b[43] as char;
    if check_digit(doc) != Some(doc_chk) { return -3; }
    if check_digit(birth) != Some(birth_chk) { return -4; }
    if check_digit(exp) != Some(exp_chk) { return -5; }
    if check_digit(opt) != Some(opt_chk) { return -7; }
    let comp = format!("{doc}{doc_chk}{birth}{birth_chk}{exp}{exp_chk}{opt}{opt_chk}");
    if check_digit(&comp) != Some(comp_chk) { return -6; }
    0
}

pub fn validate_td1_line3(line3: &str) -> i32 {
    let s = line3.trim().to_ascii_uppercase();
    if s.len() != 30 {
        return -2;
    }
    let b = s.as_bytes();
    let doc = &s[0..9];
    let doc_chk = b[9] as char;
    let birth = &s[5..11]; // placeholder, TD1 line 2 actually
    let _ = (doc, birth);
    // TD1 line 3: positions 0..14 are personal number, 15..29 are optional data
    // Control digits: pos 14 (personal number check), pos 29 (composite)
    let pn = &s[0..14];
    let pn_chk = b[14] as char;
    if check_digit(pn) != Some(pn_chk) { return -3; }
    let opt = &s[15..29];
    let comp = format!("{pn}{pn_chk}{opt}");
    let comp_chk = b[29] as char;
    if check_digit(&comp) != Some(comp_chk) { return -6; }
    0
}

pub fn validate_td2_line2(line2: &str) -> i32 {
    let s = line2.trim().to_ascii_uppercase();
    if s.len() != 36 {
        return -2;
    }
    let b = s.as_bytes();
    let doc = &s[0..9];
    let doc_chk = b[9] as char;
    let birth = &s[13..19];
    let birth_chk = b[19] as char;
    let exp = &s[21..27];
    let exp_chk = b[27] as char;
    let opt = &s[28..35];
    let comp_chk = b[35] as char;
    if check_digit(doc) != Some(doc_chk) { return -3; }
    if check_digit(birth) != Some(birth_chk) { return -4; }
    if check_digit(exp) != Some(exp_chk) { return -5; }
    let comp = format!("{doc}{doc_chk}{birth}{birth_chk}{exp}{exp_chk}{opt}");
    if check_digit(&comp) != Some(comp_chk) { return -6; }
    0
}

fn mrz_date_to_iso(yymmdd: &str, is_expiry: bool) -> String {
    if yymmdd.len() != 6 || !yymmdd.bytes().all(|b| b.is_ascii_digit()) {
        return "????-??-??".to_string();
    }
    let yy: i32 = yymmdd[0..2].parse().unwrap_or(0);
    let mm = &yymmdd[2..4];
    let dd = &yymmdd[4..6];
    let now_yy = 24;
    let century = if is_expiry {
        if yy >= 70 { 1900 } else { 2000 }
    } else {
        if yy > now_yy { 1900 } else { 2000 }
    };
    format!("{:04}-{}-{}", century + yy, mm, dd)
}

fn mrz_name_to_display(raw: &str) -> String {
    let cleaned = raw.replace('<', " ").trim().to_string();
    let parts: Vec<&str> = cleaned.split_whitespace().collect();
    if parts.len() < 2 {
        return parts.join(" ");
    }
    let surname = parts[0];
    let given = parts[1..].join(" ");
    format!("{given} {surname}")
}

pub fn parse_td3_fields(line2: &str) -> String {
    let s = line2.trim().to_ascii_uppercase();
    if s.len() != 44 {
        return "{}".to_string();
    }
    let doc_number = &s[0..9];
    let nationality = &s[10..13];
    let birth = mrz_date_to_iso(&s[13..19], false);
    let sex = &s[20..21];
    let expiry = mrz_date_to_iso(&s[21..27], true);
    let personal = &s[28..42];
    format!(
        "{{\"doc\":\"{}\",\"nationality\":\"{}\",\"birth\":\"{}\",\"sex\":\"{}\",\"expiry\":\"{}\",\"personal\":\"{}\"}}",
        doc_number,
        nationality,
        birth,
        sex,
        expiry,
        personal.replace('<', " ")
    )
}

#[no_mangle]
pub extern "C" fn mrz_core_validate_td3_c(ptr: *const c_char) -> i32 {
    if ptr.is_null() { return -1; }
    let Ok(s) = unsafe { CStr::from_ptr(ptr) }.to_str() else { return -1; };
    validate_td3_line2(s)
}

#[no_mangle]
pub extern "C" fn mrz_core_validate_td1_c(ptr: *const c_char) -> i32 {
    if ptr.is_null() { return -1; }
    let Ok(s) = unsafe { CStr::from_ptr(ptr) }.to_str() else { return -1; };
    validate_td1_line3(s)
}

#[no_mangle]
pub extern "C" fn mrz_core_validate_td2_c(ptr: *const c_char) -> i32 {
    if ptr.is_null() { return -1; }
    let Ok(s) = unsafe { CStr::from_ptr(ptr) }.to_str() else { return -1; };
    validate_td2_line2(s)
}

#[cfg(feature = "jni")]
mod android_jni {
    use super::{parse_td3_fields, validate_td1_line3, validate_td2_line2, validate_td3_line2};
    use jni::objects::{JClass, JString};
    use jni::sys::{jint, jstring};
    use jni::JNIEnv;

    #[no_mangle]
    pub extern "system" fn Java_com_example_nfcdoclab_MainActivity_checkTd3Native(
        mut env: JNIEnv,
        _thiz: JClass,
        line2: JString,
    ) -> jint {
        let Ok(jstr) = env.get_string(&line2) else { return -1; };
        let Ok(rust_str) = jstr.to_str() else { return -1; };
        validate_td3_line2(rust_str)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_example_nfcdoclab_MainActivity_checkTd1Native(
        mut env: JNIEnv,
        _thiz: JClass,
        line3: JString,
    ) -> jint {
        let Ok(jstr) = env.get_string(&line3) else { return -1; };
        let Ok(rust_str) = jstr.to_str() else { return -1; };
        validate_td1_line3(rust_str)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_example_nfcdoclab_MainActivity_checkTd2Native(
        mut env: JNIEnv,
        _thiz: JClass,
        line2: JString,
    ) -> jint {
        let Ok(jstr) = env.get_string(&line2) else { return -1; };
        let Ok(rust_str) = jstr.to_str() else { return -1; };
        validate_td2_line2(rust_str)
    }

    #[no_mangle]
    pub extern "system" fn Java_com_example_nfcdoclab_MainActivity_parseTd3Native<'local>(
        mut env: JNIEnv<'local>,
        _thiz: JClass,
        line2: JString,
    ) -> jstring {
        let result = (|| -> Option<String> {
            let jstr = env.get_string(&line2).ok()?;
            let rust_str = jstr.to_str().ok()?;
            Some(parse_td3_fields(rust_str))
        })()
        .unwrap_or_else(|| "{}".to_string());
        env.new_string(result)
            .map(|s| s.into_raw())
            .unwrap_or(std::ptr::null_mut())
    }
}
