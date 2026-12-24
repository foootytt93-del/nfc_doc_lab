package com.example.nfcdoclab

import android.content.Context
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.nfc.NfcAdapter
import android.os.Bundle
import android.view.Gravity
import android.view.View
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.ScrollView
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity

class MainActivity : AppCompatActivity() {

    private external fun checkTd3Native(line2: String): Int
    private external fun checkTd1Native(line3: String): Int
    private external fun checkTd2Native(line2: String): Int
    private external fun parseTd3Native(line2: String): String

    private var nativeLoaded = false
    private var activeSection = "passport"

    private lateinit var passportPanel: LinearLayout
    private lateinit var rpPanel: LinearLayout
    private lateinit var dlPanel: LinearLayout
    private lateinit var statusBanner: TextView

    private val prefs by lazy {
        getSharedPreferences("nfc_doc_lab_vault", Context.MODE_PRIVATE)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        nativeLoaded = try {
            System.loadLibrary("mrz_core")
            true
        } catch (_: Throwable) {
            false
        }

        val nfcAvailable = NfcAdapter.getDefaultAdapter(this) != null

        val root = ScrollView(this).apply {
            setBackgroundColor(Color.parseColor("#0F172A"))
            isFillViewport = true
        }

        val container = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(16), dp(20), dp(16), dp(28))
        }
        root.addView(container)

        container.addView(TextView(this).apply {
            text = "NFC Doc Lab"
            textSize = 24f
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(Color.parseColor("#F8FAFC"))
        })

        statusBanner = TextView(this).apply {
            textSize = 13f
            setPadding(dp(12), dp(10), dp(12), dp(10))
            setTextColor(Color.parseColor("#E2E8F0"))
            background = cardBg("#1E293B", if (nativeLoaded) "#22C55E" else "#EF4444", 10f)
            text = buildStatusText(nativeLoaded, nfcAvailable)
            val lp = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(10); bottomMargin = dp(14) }
            layoutParams = lp
        }
        container.addView(statusBanner)

        val navRow = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER
            val lp = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply { bottomMargin = dp(14) }
            layoutParams = lp
        }

        val btnPassport = navButton("Паспорт", "#38BDF8") { showSection("passport") }
        val btnRp = navButton("ВНЖ", "#A78BFA") { showSection("rp") }
        val btnDl = navButton("Водительское", "#F59E0B") { showSection("dl") }

        navRow.addView(btnPassport)
        navRow.addView(spacer(dp(8)))
        navRow.addView(btnRp)
        navRow.addView(spacer(dp(8)))
        navRow.addView(btnDl)
        container.addView(navRow)

        passportPanel = buildPassportPanel()
        container.addView(passportPanel)

        rpPanel = buildDocumentPanel(
            title = "Вид на жительство (ВНЖ)",
            accent = "#A78BFA",
            prefix = "rp",
            numberHint = "Номер ВНЖ / карты",
            extraHint = "Страна / орган выдачи",
            expiryHint = "Действителен до (ГГГГ-ММ-ДД)"
        )
        container.addView(rpPanel)

        dlPanel = buildDocumentPanel(
            title = "Водительское удостоверение",
            accent = "#F59E0B",
            prefix = "dl",
            numberHint = "Номер удостоверения",
            extraHint = "Категории (например: B, BE)",
            expiryHint = "Срок действия (ГГГГ-ММ-ДД)"
        )
        container.addView(dlPanel)

        showSection(activeSection)
        setContentView(root)
    }

    private fun buildPassportPanel(): LinearLayout {
        val box = panelContainer("#38BDF8")
        box.addView(sectionTitle("Паспорт (TD3 / MRZ)", "#38BDF8"))

        val mrzInput = EditText(this).apply {
            hint = "Строка 2 MRZ (44 символа)"
            setText(prefs.getString("passport_mrz", "") ?: "")
            styleInput("#334155")
        }
        box.addView(mrzInput)

        val notesInput = EditText(this).apply {
            hint = "Заметка (страна, срок, комментарий)"
            setText(prefs.getString("passport_notes", "") ?: "")
            styleInput("#334155")
        }
        box.addView(notesInput)

        val resultText = TextView(this).apply {
            text = "Статус проверки: ожидание"
            textSize = 13f
            setTextColor(Color.parseColor("#CBD5E1"))
            val lp = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(10); bottomMargin = dp(10) }
            layoutParams = lp
        }
        box.addView(resultText)

        val parsedText = TextView(this).apply {
            text = ""
            textSize = 13f
            setTextColor(Color.parseColor("#E2E8F0"))
            val lp = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply { bottomMargin = dp(10) }
            layoutParams = lp
        }
        box.addView(parsedText)

        val checkBtn = actionButton("Проверить TD3 и сохранить", "#0284C7") {
            val line2 = mrzInput.text.toString().trim().uppercase()
            prefs.edit()
                .putString("passport_mrz", line2)
                .putString("passport_notes", notesInput.text.toString().trim())
                .apply()

            if (!nativeLoaded) {
                resultText.setTextColor(Color.parseColor("#F87171"))
                resultText.text = "Ошибка: libmrz_core.so не загружен"
                return@actionButton
            }

            val code = try {
                checkTd3Native(line2)
            } catch (e: Throwable) {
                resultText.setTextColor(Color.parseColor("#F87171"))
                resultText.text = "JNI ошибка: ${e.message}"
                return@actionButton
            }

            if (code == 0) {
                resultText.setTextColor(Color.parseColor("#4ADE80"))
                resultText.text = "Проверка пройдена (код 0) • сохранено"
                try {
                    val json = parseTd3Native(line2)
                    parsedText.text = "Разбор: $json"
                } catch (_: Throwable) {
                    parsedText.text = ""
                }
            } else {
                resultText.setTextColor(Color.parseColor("#FBBF24"))
                resultText.text = "Проверка вернула код $code • сохранено"
                parsedText.text = ""
            }
        }
        box.addView(checkBtn)

        return box
    }

    private fun buildDocumentPanel(
        title: String,
        accent: String,
        prefix: String,
        numberHint: String,
        extraHint: String,
        expiryHint: String
    ): LinearLayout {
        val box = panelContainer(accent)
        box.addView(sectionTitle(title, accent))

        val numberInput = EditText(this).apply {
            hint = numberHint
            setText(prefs.getString("${prefix}_number", "") ?: "")
            styleInput("#334155")
        }
        val extraInput = EditText(this).apply {
            hint = extraHint
            setText(prefs.getString("${prefix}_extra", "") ?: "")
            styleInput("#334155")
        }
        val expiryInput = EditText(this).apply {
            hint = expiryHint
            setText(prefs.getString("${prefix}_expiry", "") ?: "")
            styleInput("#334155")
        }
        val statusLabel = TextView(this).apply {
            val savedNum = prefs.getString("${prefix}_number", "") ?: ""
            text = if (savedNum.isBlank()) "Запись не сохранена" else "Сохранено: $savedNum"
            textSize = 13f
            setTextColor(Color.parseColor("#CBD5E1"))
            val lp = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply { topMargin = dp(10); bottomMargin = dp(10) }
            layoutParams = lp
        }

        val saveBtn = actionButton("Сохранить раздел", accent) {
            val num = numberInput.text.toString().trim()
            prefs.edit()
                .putString("${prefix}_number", num)
                .putString("${prefix}_extra", extraInput.text.toString().trim())
                .putString("${prefix}_expiry", expiryInput.text.toString().trim())
                .apply()
            statusLabel.setTextColor(Color.parseColor("#4ADE80"))
            statusLabel.text = if (num.isBlank()) "Очищено" else "Сохранено: $num"
        }

        box.addView(numberInput)
        box.addView(extraInput)
        box.addView(expiryInput)
        box.addView(statusLabel)
        box.addView(saveBtn)
        return box
    }

    private fun showSection(section: String) {
        activeSection = section
        passportPanel.visibility = if (section == "passport") View.VISIBLE else View.GONE
        rpPanel.visibility = if (section == "rp") View.VISIBLE else View.GONE
        dlPanel.visibility = if (section == "dl") View.VISIBLE else View.GONE
    }

    private fun buildStatusText(nativeOk: Boolean, nfcOk: Boolean): String {
        val core = if (nativeOk) "libmrz_core.so: OK" else "libmrz_core.so: не загружен"
        val nfc = if (nfcOk) "NFC: доступен" else "NFC: нет адаптера"
        return "$core  •  $nfc"
    }

    private fun navButton(label: String, accent: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 13f
            setTextColor(Color.parseColor("#0F172A"))
            setTypeface(typeface, Typeface.BOLD)
            background = GradientDrawable().apply {
                setColor(Color.parseColor(accent))
                cornerRadius = dp(10).toFloat()
            }
            layoutParams = LinearLayout.LayoutParams(0, dp(46), 1f)
            setOnClickListener { onClick() }
        }

    private fun actionButton(label: String, colorHex: String, onClick: () -> Unit): Button =
        Button(this).apply {
            text = label
            textSize = 14f
            setTextColor(Color.parseColor("#0F172A"))
            setTypeface(typeface, Typeface.BOLD)
            background = GradientDrawable().apply {
                setColor(Color.parseColor(colorHex))
                cornerRadius = dp(10).toFloat()
            }
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                dp(48)
            )
            setOnClickListener { onClick() }
        }

    private fun sectionTitle(title: String, accent: String): TextView =
        TextView(this).apply {
            text = title
            textSize = 17f
            setTypeface(typeface, Typeface.BOLD)
            setTextColor(Color.parseColor(accent))
            val lp = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            ).apply { bottomMargin = dp(10) }
            layoutParams = lp
        }

    private fun panelContainer(strokeHex: String): LinearLayout =
        LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setPadding(dp(14), dp(14), dp(14), dp(14))
            background = cardBg("#1E293B", strokeHex, 14f)
            layoutParams = LinearLayout.LayoutParams(
                LinearLayout.LayoutParams.MATCH_PARENT,
                LinearLayout.LayoutParams.WRAP_CONTENT
            )
        }

    private fun EditText.styleInput(bgHex: String) {
        setTextColor(Color.parseColor("#F8FAFC"))
        setHintTextColor(Color.parseColor("#94A3B8"))
        textSize = 14f
        setPadding(dp(12), dp(11), dp(12), dp(11))
        background = GradientDrawable().apply {
            setColor(Color.parseColor(bgHex))
            cornerRadius = dp(8).toFloat()
        }
        val lp = LinearLayout.LayoutParams(
            LinearLayout.LayoutParams.MATCH_PARENT,
            LinearLayout.LayoutParams.WRAP_CONTENT
        ).apply { bottomMargin = dp(8) }
        layoutParams = lp
    }

    private fun cardBg(fillHex: String, strokeHex: String, radiusDp: Float): GradientDrawable =
        GradientDrawable().apply {
            setColor(Color.parseColor(fillHex))
            setStroke(dp(1), Color.parseColor(strokeHex))
            cornerRadius = dp(radiusDp.toInt()).toFloat()
        }

    private fun spacer(widthPx: Int): View = View(this).apply {
        layoutParams = LinearLayout.LayoutParams(widthPx, 1)
    }

    private fun dp(value: Int): Int = (value * resources.displayMetrics.density).toInt()
}
