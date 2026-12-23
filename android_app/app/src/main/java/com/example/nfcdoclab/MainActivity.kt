package com.example.nfcdoclab

import android.app.PendingIntent
import android.content.Intent
import android.nfc.NfcAdapter
import android.nfc.Tag
import android.nfc.tech.IsoDep
import android.os.Bundle
import android.view.ViewGroup
import android.widget.Button
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import java.io.IOException
import java.util.concurrent.Executors

class MainActivity : AppCompatActivity() {

    private var nfcAdapter: NfcAdapter? = null
    private lateinit var logView: TextView
    private var currentLang: String = "en"
    private var nativeReady: Boolean = false
    private external fun checkTd3Native(line2: String): Int
    private val ioExecutor = Executors.newSingleThreadExecutor()

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(32, 48, 32, 48)
        }

        val langBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
        }

        fun addLangBtn(code: String) {
            val btn = Button(this).apply {
                text = code.uppercase()
                setOnClickListener {
                    currentLang = code
                    appendLog(localizedPrompt(code))
                }
            }
            langBar.addView(btn)
        }

        addLangBtn("en")
        addLangBtn("de")
        addLangBtn("ru")

        logView = TextView(this).apply {
            textSize = 13f
            text = getString(R.string.scan_prompt)
        }

        root.addView(langBar)
        root.addView(
            ScrollView(this).apply {
                layoutParams = LinearLayout.LayoutParams(
                    ViewGroup.LayoutParams.MATCH_PARENT,
                    ViewGroup.LayoutParams.MATCH_PARENT
                )
                addView(logView)
            }
        )

        setContentView(root)
        nfcAdapter = NfcAdapter.getDefaultAdapter(this)
        initNativeCore()
        appendLog("native_lib=${if (nativeReady) "loaded" else "stub"}")
        if (nativeReady) {
            val sampleOk = runCatching {
                checkTd3Native("L898902C36UTO6908061M9406236ZE184226B<<<<<14")
            }.getOrElse { -1 }
            appendLog("jni_td3_check=$sampleOk")
        }
    }

    private fun initNativeCore() {
        nativeReady = try {
            System.loadLibrary("mrz_core")
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    override fun onResume() {
        super.onResume()
        val adapter = nfcAdapter ?: return
        val intent = Intent(this, javaClass).addFlags(Intent.FLAG_ACTIVITY_SINGLE_TOP)
        val pending = PendingIntent.getActivity(this, 0, intent, PendingIntent.FLAG_MUTABLE)
        val techs = arrayOf(arrayOf(IsoDep::class.java.name))
        adapter.enableForegroundDispatch(this, pending, null, techs)
    }

    override fun onPause() {
        super.onPause()
        nfcAdapter?.disableForegroundDispatch(this)
    }

    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        if (NfcAdapter.ACTION_TECH_DISCOVERED != intent.action) return
        val tag: Tag? = if (android.os.Build.VERSION.SDK_INT >= 33) {
            intent.getParcelableExtra(NfcAdapter.EXTRA_TAG, Tag::class.java)
        } else {
            @Suppress("DEPRECATION")
            intent.getParcelableExtra(NfcAdapter.EXTRA_TAG)
        }
        val isoDep = IsoDep.get(tag) ?: return
        ioExecutor.execute { runApduSequence(isoDep) }
    }

    override fun onDestroy() {
        ioExecutor.shutdownNow()
        super.onDestroy()
    }

    private fun localizedPrompt(code: String): String = when (code) {
        "de" -> "[DE] Dokument an die NFC-Antenne halten"
        "ru" -> "[RU] Поднесите документ к антенне NFC"
        else -> "[EN] Hold document near NFC antenna"
    }

    private fun toHex(bytes: ByteArray): String =
        bytes.joinToString("") { b -> String.format("%02X", b.toInt() and 0xFF) }

    private fun describeRapdu(resp: ByteArray): String {
        if (resp.size < 2) return "SHORT_RAPDU"
        val sw1 = resp[resp.size - 2].toInt() and 0xFF
        val sw2 = resp[resp.size - 1].toInt() and 0xFF
        val swHex = String.format("%02X%02X", sw1, sw2)
        val text = when {
            sw1 == 0x90 && sw2 == 0x00 -> when (currentLang) {
                "de" -> "OK"
                "ru" -> "Успешно"
                else -> "OK"
            }
            sw1 == 0x61 -> "MORE_DATA(${String.format("%02X", sw2)})"
            sw1 == 0x69 && sw2 == 0x82 -> when (currentLang) {
                "de" -> "Sicherheitsstatus nicht erfüllt (BAC/PACE)"
                "ru" -> "Требуется BAC/PACE"
                else -> "Security status not satisfied"
            }
            else -> "SW=$swHex"
        }
        return "$swHex ($text)"
    }

    private fun transceiveWithChaining(isoDep: IsoDep, capdu: ByteArray): ByteArray {
        var resp = isoDep.transceive(capdu)
        val out = ArrayList<Byte>(resp.size)
        while (resp.size >= 2) {
            val sw1 = resp[resp.size - 2].toInt() and 0xFF
            val sw2 = resp[resp.size - 1].toInt() and 0xFF
            for (i in 0 until resp.size - 2) out.add(resp[i])
            if (sw1 == 0x61) {
                val le = if (sw2 == 0) 0 else sw2
                val getResp = byteArrayOf(0x00, 0xC0.toByte(), 0x00, 0x00, le.toByte())
                resp = isoDep.transceive(getResp)
            } else {
                out.add(resp[resp.size - 2])
                out.add(resp[resp.size - 1])
                break
            }
        }
        return out.toByteArray()
    }

    private fun appendLog(line: String) {
        runOnUiThread { logView.append("\n$line") }
    }

    private fun runApduSequence(isoDep: IsoDep) {
        val selectEmrtd = byteArrayOf(
            0x00, 0xA4.toByte(), 0x04, 0x0C, 0x07,
            0xA0.toByte(), 0x00, 0x00, 0x02, 0x47, 0x10, 0x01
        )
        val selectEfCom = byteArrayOf(0x00, 0xA4.toByte(), 0x02, 0x0C, 0x02, 0x01, 0x1E)
        val selectDg1 = byteArrayOf(0x00, 0xA4.toByte(), 0x02, 0x0C, 0x02, 0x01, 0x01)
        val readHdr = byteArrayOf(0x00, 0xB0.toByte(), 0x00, 0x00, 0x04)

        try {
            isoDep.connect()
            isoDep.timeout = 5000

            val rAid = transceiveWithChaining(isoDep, selectEmrtd)
            appendLog("SELECT eMRTD: ${toHex(rAid)} -> ${describeRapdu(rAid)}")

            val rCom = transceiveWithChaining(isoDep, selectEfCom)
            appendLog("SELECT EF.COM: ${toHex(rCom)} -> ${describeRapdu(rCom)}")

            val rDg1Sel = transceiveWithChaining(isoDep, selectDg1)
            appendLog("SELECT DG1: ${toHex(rDg1Sel)} -> ${describeRapdu(rDg1Sel)}")

            val rHdr = transceiveWithChaining(isoDep, readHdr)
            appendLog("READ DG1 HDR: ${toHex(rHdr)} -> ${describeRapdu(rHdr)}")
        } catch (e: IOException) {
            appendLog("IO error: ${e.message}")
        } finally {
            try {
                isoDep.close()
            } catch (_: IOException) {
            }
            appendLog(getString(R.string.chip_disconnected))
        }
    }
}
