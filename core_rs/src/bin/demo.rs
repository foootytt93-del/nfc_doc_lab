use mrz_core::{
    build_mrz_info, build_select_aid_apdu, bytes_to_hex, encode_apdu, export_session_json,
    extract_dg1_mrz, hex_to_bytes, localized_summary, parse_ber_tlv, parse_rapdu, parse_td3_line2,
    Lang,
};

fn build_tlv_node(tag_hex: &str, value: &[u8]) -> Vec<u8> {
    let mut out = hex_to_bytes(tag_hex).expect("valid tag hex");
    out.push(value.len() as u8);
    out.extend_from_slice(value);
    out
}

fn main() {
    let td3 = parse_td3_line2("L898902C36UTO6908061M9406236ZE184226B<<<<<14").expect("valid TD3");
    let mrz_info = build_mrz_info("L898902C", '3', "690806", '1', "940623", '6');
    let apdu = encode_apdu(&build_select_aid_apdu("A0000002471001").expect("valid AID"));
    let rapdu = parse_rapdu("61094F04A000000250019000").expect("valid RAPDU");

    let dg1_inner = build_tlv_node("5F1F", b"ABC<123");
    let dg1_envelope = build_tlv_node("61", &dg1_inner);
    let dg1_mrz = extract_dg1_mrz(&dg1_envelope).expect("valid DG1");

    let sample_tlv = parse_ber_tlv(&build_tlv_node("7F61", &build_tlv_node("5F1F", b"OK")))
        .expect("valid TLV");

    for lang in [Lang::En, Lang::De, Lang::Ru] {
        let dict = localized_summary(lang);
        println!("=== {} | APDU={} | TLV_ROOT={} ===", dict["header"], bytes_to_hex(&apdu), sample_tlv[0].tag_hex);
        println!("{}", export_session_json(lang, &td3, &mrz_info, &rapdu, &dg1_mrz));
    }
}
