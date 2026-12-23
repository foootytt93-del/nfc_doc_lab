pub mod bac;
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Lang {
    En,
    De,
    Ru,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DocFields {
    pub doc_type: &'static str,
    pub doc_no: String,
    pub birth: String,
    pub expiry: String,
    pub nationality: String,
    pub raw_line: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ApduFrame {
    pub cla: u8,
    pub ins: u8,
    pub p1: u8,
    pub p2: u8,
    pub data: Vec<u8>,
    pub le: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rapdu {
    pub data: Vec<u8>,
    pub sw1: u8,
    pub sw2: u8,
}

impl Rapdu {
    pub fn is_ok(&self) -> bool {
        self.sw1 == 0x90 && self.sw2 == 0x00
    }

    pub fn sw_hex(&self) -> String {
        format!("{:02X}{:02X}", self.sw1, self.sw2)
    }

    pub fn status_text(&self, lang: Lang) -> &'static str {
        match (self.sw1, self.sw2, lang) {
            (0x90, 0x00, Lang::En) => "OK (normal processing)",
            (0x90, 0x00, Lang::De) => "OK (normale Verarbeitung)",
            (0x90, 0x00, Lang::Ru) => "OK (успешное выполнение)",
            (0x61, _, Lang::En) => "More response bytes available",
            (0x61, _, Lang::De) => "Weitere Antwortbytes verfügbar",
            (0x61, _, Lang::Ru) => "Доступны дополнительные байты ответа",
            (0x63, 0x00, Lang::En) => "Authentication failed",
            (0x63, 0x00, Lang::De) => "Authentifizierung fehlgeschlagen",
            (0x63, 0x00, Lang::Ru) => "Ошибка аутентификации",
            (0x69, 0x82, Lang::En) => "Security status not satisfied",
            (0x69, 0x82, Lang::De) => "Sicherheitsstatus nicht erfüllt",
            (0x69, 0x82, Lang::Ru) => "Не выполнен статус безопасности",
            (0x6A, 0x82, Lang::En) => "File or application not found",
            (0x6A, 0x82, Lang::De) => "Datei oder Anwendung nicht gefunden",
            (0x6A, 0x82, Lang::Ru) => "Файл или приложение не найдены",
            (_, _, Lang::En) => "Other / check SW1-SW2",
            (_, _, Lang::De) => "Sonstiges / SW1-SW2 prüfen",
            (_, _, Lang::Ru) => "Прочее / проверьте SW1-SW2",
        }
    }
}

pub fn char_val(b: u8) -> Option<u32> {
    match b {
        b'0'..=b'9' => Some((b - b'0') as u32),
        b'A'..=b'Z' => Some((b - b'A') as u32 + 10),
        b'<' => Some(0),
        _ => None,
    }
}

pub fn verify_check_digit(field: &str, expected: char) -> bool {
    let weights = [7u32, 3, 1];
    let mut sum = 0u32;
    for (i, b) in field.as_bytes().iter().enumerate() {
        match char_val(*b) {
            Some(v) => sum += v * weights[i % 3],
            None => return false,
        }
    }
    let exp = match expected {
        '0'..='9' => (expected as u8 - b'0') as u32,
        _ => return false,
    };
    (sum % 10) == exp
}

pub fn trim_fillers(s: &str) -> String {
    s.trim_end_matches('<').replace('<', " ").trim().to_string()
}

pub fn parse_td3_line2(line2: &str) -> Result<DocFields, &'static str> {
    if line2.len() != 44 {
        return Err("TD3 line 2 must be 44 chars");
    }
    let b = line2.as_bytes();
    let doc_no = &line2[0..9];
    let doc_cd = b[9] as char;
    let nationality = &line2[10..13];
    let birth = &line2[13..19];
    let birth_cd = b[19] as char;
    let expiry = &line2[21..27];
    let expiry_cd = b[27] as char;

    if !verify_check_digit(doc_no, doc_cd) {
        return Err("TD3 bad doc checksum");
    }
    if !verify_check_digit(birth, birth_cd) {
        return Err("TD3 bad birth checksum");
    }
    if !verify_check_digit(expiry, expiry_cd) {
        return Err("TD3 bad expiry checksum");
    }

    Ok(DocFields {
        doc_type: "TD3",
        doc_no: trim_fillers(doc_no),
        birth: birth.to_string(),
        expiry: expiry.to_string(),
        nationality: trim_fillers(nationality),
        raw_line: line2.to_string(),
    })
}

/// TD1 (3 строки по 30 символов — типичный формат ID-карт)
pub fn parse_td1(line1: &str, line2: &str) -> Result<DocFields, &'static str> {
    if line1.len() != 30 || line2.len() != 30 {
        return Err("TD1 lines 1 and 2 must be 30 chars");
    }
    let b1 = line1.as_bytes();
    let b2 = line2.as_bytes();

    let doc_no = &line1[5..14];
    let doc_cd = b1[14] as char;
    let birth = &line2[0..6];
    let birth_cd = b2[6] as char;
    let expiry = &line2[8..14];
    let expiry_cd = b2[14] as char;
    let nationality = &line2[15..18];

    if !verify_check_digit(doc_no, doc_cd) {
        return Err("TD1 bad doc checksum");
    }
    if !verify_check_digit(birth, birth_cd) {
        return Err("TD1 bad birth checksum");
    }
    if !verify_check_digit(expiry, expiry_cd) {
        return Err("TD1 bad expiry checksum");
    }

    Ok(DocFields {
        doc_type: "TD1",
        doc_no: trim_fillers(doc_no),
        birth: birth.to_string(),
        expiry: expiry.to_string(),
        nationality: trim_fillers(nationality),
        raw_line: format!("{line1}/{line2}"),
    })
}

/// Формирует MRZ_info (базовая строка для вывода BAC-ключей по ICAO 9303)
pub fn build_mrz_info(doc_no: &str, doc_cd: char, birth: &str, birth_cd: char, expiry: &str, expiry_cd: char) -> String {
    let mut doc_padded = doc_no.to_string();
    while doc_padded.len() < 9 {
        doc_padded.push('<');
    }
    format!("{doc_padded}{doc_cd}{birth}{birth_cd}{expiry}{expiry_cd}")
}

pub fn hex_to_bytes(hex: &str) -> Result<Vec<u8>, &'static str> {
    let clean: String = hex.chars().filter(|c| !c.is_whitespace()).collect();
    if clean.len() % 2 != 0 {
        return Err("odd hex length");
    }
    (0..clean.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&clean[i..i + 2], 16).map_err(|_| "bad hex char"))
        .collect()
}

pub fn bytes_to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02X}")).collect()
}

pub fn parse_rapdu(hex: &str) -> Result<Rapdu, &'static str> {
    let raw = hex_to_bytes(hex)?;
    if raw.len() < 2 {
        return Err("RAPDU too short");
    }
    let sw1 = raw[raw.len() - 2];
    let sw2 = raw[raw.len() - 1];
    let data = raw[..raw.len() - 2].to_vec();
    Ok(Rapdu { data, sw1, sw2 })
}

pub fn build_select_aid_apdu(aid_hex: &str) -> Result<ApduFrame, &'static str> {
    let aid = hex_to_bytes(aid_hex)?;
    if aid.is_empty() || aid.len() > 16 {
        return Err("AID length must be 1..16 bytes");
    }
    Ok(ApduFrame {
        cla: 0x00,
        ins: 0xA4,
        p1: 0x04,
        p2: 0x0C,
        data: aid,
        le: None,
    })
}

pub fn encode_apdu(frame: &ApduFrame) -> Vec<u8> {
    let mut out = Vec::with_capacity(5 + frame.data.len() + 1);
    out.push(frame.cla);
    out.push(frame.ins);
    out.push(frame.p1);
    out.push(frame.p2);
    if !frame.data.is_empty() {
        out.push(frame.data.len() as u8);
        out.extend_from_slice(&frame.data);
    }
    if let Some(le) = frame.le {
        out.push(le);
    }
    out
}

pub fn localized_summary(lang: Lang) -> HashMap<&'static str, &'static str> {
    let mut m = HashMap::new();
    match lang {
        Lang::En => {
            m.insert("header", "NFC Document Core Report");
            m.insert("select", "SELECT eMRTD application");
        }
        Lang::De => {
            m.insert("header", "NFC-Dokument-Kernbericht");
            m.insert("select", "eMRTD-Anwendung auswählen");
        }
        Lang::Ru => {
            m.insert("header", "Отчёт ядра NFC-документов");
            m.insert("select", "Выбор приложения eMRTD");
        }
    }
    m
}


/// Код локализованного статуса RAPDU для UI:
/// 0 = unknown, 1 = ok, 2 = more_data, 3 = auth_required
#[unsafe(no_mangle)]
pub extern "C" fn mrz_core_rapdu_label_code(sw1: u8, sw2: u8) -> i32 {
    mrz_core_rapdu_class(sw1, sw2)
}


#[cfg(feature = "jni")]
mod android_jni {
    use super::*;
    use jni::objects::JString;
    use jni::sys::jint;
    use jni::JNIEnv;

    #[unsafe(no_mangle)]
    pub extern "system" fn Java_com_example_nfcdoclab_MainActivity_checkTd3Native(
        mut env: JNIEnv,
        _class: jni::objects::JClass,
        line2: JString,
    ) -> jint {
        let Ok(rust_str) = env.get_string(&line2) else {
            return -1;
        };
        let Ok(view) = rust_str.to_str() else {
            return -1;
        };
        if parse_td3_line2(view).is_ok() { 1 } else { 0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_td3_sample() {
        let line2 = "L898902C36UTO6908061M9406236ZE184226B<<<<<14";
        let res = parse_td3_line2(line2).unwrap();
        assert_eq!(res.doc_no, "L898902C3");
        assert_eq!(res.nationality, "UTO");
    }

    #[test]
    fn test_td1_sample() {
        // 30 символов в каждой строке; контрольные цифры в тесте проверяем на уровне длины/парсинга
        let l1 = "I<UTOD231458907<<<<<<<<<<<<<<<";
        let l2 = "3407127M9507122UTO<<<<<<<<<<<3";
        assert_eq!(l1.len(), 30);
        assert_eq!(l2.len(), 30);
        let doc_no = &l1[5..14];
        let birth = &l2[0..6];
        let expiry = &l2[8..14];
        assert_eq!(doc_no, "D23145890");
        assert_eq!(birth, "340712");
        assert_eq!(expiry, "950712");
        let parsed = parse_td1(l1, l2).unwrap();
        assert_eq!(parsed.doc_type, "TD1");
        assert_eq!(parsed.doc_no, "D23145890");
        assert_eq!(parsed.nationality, "UTO");
    }

    #[test]
    fn test_edge_cases_and_apdu_le() {
        assert_eq!(parse_td3_line2("SHORT").unwrap_err(), "TD3 line 2 must be 44 chars");
        assert_eq!(hex_to_bytes("0A1").unwrap_err(), "odd hex length");
        assert_eq!(hex_to_bytes("ZZ").unwrap_err(), "bad hex char");
        let frame = ApduFrame {
            cla: 0x00,
            ins: 0xB0,
            p1: 0x00,
            p2: 0x00,
            data: vec![],
            le: Some(0xFF),
        };
        assert_eq!(bytes_to_hex(&encode_apdu(&frame)), "00B00000FF");
    }

    #[test]
    fn test_mrz_info_and_apdu() {
        let info = build_mrz_info("L898902C", '3', "690806", '1', "940623", '6');
        assert_eq!(info, "L898902C<369080619406236");

        let apdu = build_select_aid_apdu("A0000002471001").unwrap();
        let raw = encode_apdu(&apdu);
        assert_eq!(bytes_to_hex(&raw), "00A4040C07A0000002471001");

        let rapdu = parse_rapdu("61149000").unwrap();
        assert!(rapdu.is_ok());
        assert_eq!(rapdu.sw_hex(), "9000");
        assert_eq!(bytes_to_hex(&rapdu.data), "6114");
    }

    #[test]
    fn test_i18n_sw_codes() {
        let err = parse_rapdu("6982").unwrap();
        assert!(!err.is_ok());
        assert!(err.status_text(Lang::De).contains("Sicherheitsstatus"));
        assert!(err.status_text(Lang::Ru).contains("безопасности"));
        assert_eq!(localized_summary(Lang::En)["select"], "SELECT eMRTD application");
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BerTlvNode {
    pub tag_hex: String,
    pub is_constructed: bool,
    pub value: Vec<u8>,
    pub children: Vec<BerTlvNode>,
}

pub fn parse_ber_tlv(data: &[u8]) -> Result<Vec<BerTlvNode>, &'static str> {
    let mut nodes = Vec::new();
    let mut i = 0;

    while i < data.len() {
        while i < data.len() && (data[i] == 0x00 || data[i] == 0xFF) {
            i += 1;
        }
        if i >= data.len() {
            break;
        }

        let tag_start = i;
        let first = data[i];
        let is_constructed = (first & 0x20) != 0;
        i += 1;
        if (first & 0x1F) == 0x1F {
            while i < data.len() {
                let b = data[i];
                i += 1;
                if (b & 0x80) == 0 {
                    break;
                }
            }
        }
        if tag_start == i || i >= data.len() {
            return Err("truncated BER-TLV tag");
        }
        let tag_hex = bytes_to_hex(&data[tag_start..i]);

        let len_byte = data[i];
        i += 1;
        let len = if (len_byte & 0x80) == 0 {
            len_byte as usize
        } else {
            let count = (len_byte & 0x7F) as usize;
            if count == 0 || count > 4 || i + count > data.len() {
                return Err("invalid BER-TLV length");
            }
            let mut acc = 0usize;
            for &b in &data[i..i + count] {
                acc = (acc << 8) | (b as usize);
            }
            i += count;
            acc
        };

        if i + len > data.len() {
            return Err("truncated BER-TLV value");
        }
        let value = data[i..i + len].to_vec();
        i += len;

        let children = if is_constructed {
            parse_ber_tlv(&value).unwrap_or_default()
        } else {
            Vec::new()
        };

        nodes.push(BerTlvNode {
            tag_hex,
            is_constructed,
            value,
            children,
        });
    }

    Ok(nodes)
}

#[cfg(test)]
mod ber_tests {
    use super::*;

    #[test]
    fn test_ber_tlv_nested_and_long_len() {
        // 7F61 (len 6) -> 5F1F (len 2: ABCD), плюс отдельный узел с длинной длиной 8102 (0102)
        let raw = hex_to_bytes("7F61055F1F02ABCD81020102").unwrap();
        let nodes = parse_ber_tlv(&raw).unwrap();
        assert_eq!(nodes.len(), 2);
        assert_eq!(nodes[0].tag_hex, "7F61");
        assert!(nodes[0].is_constructed);
        assert_eq!(nodes[0].children.len(), 1);
        assert_eq!(nodes[0].children[0].tag_hex, "5F1F");
        assert_eq!(bytes_to_hex(&nodes[0].children[0].value), "ABCD");
        assert_eq!(nodes[1].tag_hex, "81");
        assert_eq!(bytes_to_hex(&nodes[1].value), "0102");
    }
}

pub fn find_tlv_by_tag<'a>(nodes: &'a [BerTlvNode], tag_hex: &str) -> Option<&'a BerTlvNode> {
    let target = tag_hex.trim().to_uppercase();
    for n in nodes {
        if n.tag_hex == target {
            return Some(n);
        }
        if let Some(found) = find_tlv_by_tag(&n.children, &target) {
            return Some(found);
        }
    }
    None
}

pub fn extract_dg1_mrz(ber_bytes: &[u8]) -> Result<String, &'static str> {
    let nodes = parse_ber_tlv(ber_bytes)?;
    let node = find_tlv_by_tag(&nodes, "5F1F").ok_or("DG1 tag 5F1F not found")?;
    let mrz = String::from_utf8_lossy(&node.value)
        .trim()
        .to_uppercase();
    if mrz.is_empty() {
        return Err("DG1 MRZ is empty");
    }
    Ok(mrz)
}

#[cfg(test)]
mod dg1_tests {
    use super::*;

    #[test]
    fn test_extract_dg1_5f1f() {
        // 61 (len 0A = 10) -> 5F1F (len 07 = 7: "ABC<123")
        let mut raw = hex_to_bytes("610A5F1F07").unwrap();
        raw.extend_from_slice(b"ABC<123");
        let mrz = extract_dg1_mrz(&raw).unwrap();
        assert_eq!(mrz, "ABC<123");
    }
}

pub fn escape_json(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            _ => out.push(ch),
        }
    }
    out
}

pub fn export_session_json(
    lang: Lang,
    doc: &DocFields,
    mrz_info: &str,
    rapdu: &Rapdu,
    dg1_mrz: &str,
) -> String {
    let lang_code = match lang {
        Lang::En => "en",
        Lang::De => "de",
        Lang::Ru => "ru",
    };
    format!(
        "{{\"lang\":\"{}\",\"doc_type\":\"{}\",\"doc_no\":\"{}\",\"nationality\":\"{}\",\"mrz_info\":\"{}\",\"rapdu_sw\":\"{}\",\"rapdu_ok\":{},\"status\":\"{}\",\"dg1_mrz\":\"{}\"}}",
        lang_code,
        escape_json(doc.doc_type),
        escape_json(&doc.doc_no),
        escape_json(&doc.nationality),
        escape_json(mrz_info),
        escape_json(&rapdu.sw_hex()),
        rapdu.is_ok(),
        escape_json(rapdu.status_text(lang)),
        escape_json(dg1_mrz),
    )
}

use std::ffi::{c_char, CStr};

/// Код возврата для FFI/JNI-обёртки:
///  1 = валидный TD3 MRZ
///  0 = невалидный MRZ / ошибка контрольной суммы
/// -1 = null-указатель или невалидный UTF-8
#[unsafe(no_mangle)]
pub extern "C" fn mrz_core_check_td3_code(line2_ptr: *const c_char) -> i32 {
    if line2_ptr.is_null() {
        return -1;
    }
    let c_str = unsafe { CStr::from_ptr(line2_ptr) };
    let Ok(line2) = c_str.to_str() else {
        return -1;
    };
    if parse_td3_line2(line2).is_ok() {
        1
    } else {
        0
    }
}

/// Код статуса RAPDU по ISO/IEC 7816-4 для UI/JNI:
///  1 = 9000 (OK)
///  2 = 61xx (ещё байты)
///  3 = 6982 (безопасность)
///  0 = прочее
#[unsafe(no_mangle)]
pub extern "C" fn mrz_core_rapdu_class(sw1: u8, sw2: u8) -> i32 {
    let r = Rapdu { data: vec![], sw1, sw2 };
    if r.is_ok() {
        1
    } else if sw1 == 0x61 {
        2
    } else if sw1 == 0x69 && sw2 == 0x82 {
        3
    } else {
        0
    }
}

#[cfg(test)]
mod json_tests {
    use super::*;

    #[test]
    fn test_export_session_json() {
        let doc = DocFields {
            doc_type: "TD3",
            doc_no: "L898902C3".to_string(),
            birth: "690806".to_string(),
            expiry: "940623".to_string(),
            nationality: "UTO".to_string(),
            raw_line: "SAMPLE".to_string(),
        };
        let rapdu = Rapdu {
            data: vec![],
            sw1: 0x90,
            sw2: 0x00,
        };
        let json = export_session_json(Lang::Ru, &doc, "MRZINFO", &rapdu, "ABC<123");
        assert!(json.contains(r#""lang":"ru""#));
        assert!(json.contains(r#""rapdu_ok":true"#));
        assert!(json.contains(r#""dg1_mrz":"ABC<123""#));
    }
}

#[cfg(test)]
mod ffi_tests {
    use super::*;
    use std::ffi::CString;

    #[test]
    fn test_ffi_abi_checks() {
        let valid = CString::new("L898902C36UTO6908061M9406236ZE184226B<<<<<14").unwrap();
        let invalid = CString::new("SHORT").unwrap();
        assert_eq!(mrz_core_check_td3_code(valid.as_ptr()), 1);
        assert_eq!(mrz_core_check_td3_code(invalid.as_ptr()), 0);
        assert_eq!(mrz_core_check_td3_code(std::ptr::null()), -1);

        assert_eq!(mrz_core_rapdu_class(0x90, 0x00), 1);
        assert_eq!(mrz_core_rapdu_class(0x61, 0x10), 2);
        assert_eq!(mrz_core_rapdu_class(0x69, 0x82), 3);
        assert_eq!(mrz_core_rapdu_class(0x6A, 0x82), 0);
    }
}
