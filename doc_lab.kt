enum class Lang { EN, DE, RU }

data class Strings(
    val title: String,
    val mrzOk: String,
    val mrzFail: String,
    val apduSelect: String
)

fun stringsFor(lang: Lang): Strings = when (lang) {
    Lang.DE -> Strings(
        "NFC Dokument-Labor",
        "MRZ-Prüfung erfolgreich",
        "MRZ-Prüfung fehlgeschlagen",
        "Sende APDU SELECT (MF)"
    )
    Lang.RU -> Strings(
        "Лаборатория NFC-документов",
        "Проверка MRZ пройдена",
        "Проверка MRZ не пройдена",
        "Отправка APDU SELECT (MF)"
    )
    Lang.EN -> Strings(
        "NFC Document Lab",
        "MRZ check passed",
        "MRZ check failed",
        "Sending APDU SELECT (MF)"
    )
}

fun mrzVal(c: Char): Int = when (c) {
    in '0'..'9' -> c - '0'
    in 'A'..'Z' -> c - 'A' + 10
    '<', ' ' -> 0
    else -> -1
}

fun checkDigit(field: String, expected: Char): Boolean {
    val weights = intArrayOf(7, 3, 1)
    var sum = 0
    for (i in field.indices) {
        val v = mrzVal(field[i])
        if (v < 0) return false
        sum += v * weights[i % 3]
    }
    val exp = mrzVal(expected)
    return exp in 0..9 && (sum % 10) == exp
}

data class TlvNode(val tag: String, val len: Int, val valueHex: String)

fun parseTlv(hex: String): List<TlvNode> {
    val clean = hex.replace("\\s+".toRegex(), "").uppercase()
    val bytes = clean.chunked(2).map { it.toInt(16) }
    val out = mutableListOf<TlvNode>()
    var i = 0
    while (i + 1 < bytes.size) {
        val tag = String.format("%02X", bytes[i++])
        val len = bytes[i++]
        if (i + len > bytes.size) break
        val valHex = (i until i + len).joinToString("") { String.format("%02X", bytes[it]) }
        out.add(TlvNode(tag, len, valHex))
        i += len
    }
    return out
}

fun main() {
    val docNum = "L898902C"
    val docCheck = '3'
    val birth = "690806"
    val birthCheck = '1'
    val expiry = "940623"
    val expiryCheck = '6'
    val ok = checkDigit(docNum, docCheck) && checkDigit(birth, birthCheck) && checkDigit(expiry, expiryCheck)

    val sampleTlv = "61094F04A00000025001"
    val nodes = parseTlv(sampleTlv)

    for (lang in listOf(Lang.EN, Lang.DE, Lang.RU)) {
        val s = stringsFor(lang)
        println("=== ${s.title} ($lang) ===")
        println(if (ok) s.mrzOk else s.mrzFail)
        println("${s.apduSelect}: 00A4040007A0000002471001")
        nodes.forEach { println("  TAG=${it.tag} LEN=${it.len} VAL=${it.valueHex}") }
    }
}
