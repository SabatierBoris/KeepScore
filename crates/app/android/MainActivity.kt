package dev.dioxus.main

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.os.Process
import android.system.Os
import android.view.View
import android.view.WindowManager
import android.webkit.JavascriptInterface
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import kotlin.math.roundToInt

typealias BuildConfig = info.sabatier.keepscore.dev.BuildConfig

/** Connects the app to the phone. It holds no rules and saves nothing. */
class MainActivity : WryActivity() {
    // wry listens for KEYCODE_BACK, which predictive back no longer sends.
    override val handleBackNavigation = false

    private var webView: WebView? = null

    private val back = object : OnBackPressedCallback(false) {
        override fun handleOnBackPressed() = sendEvent("phone-back")
    }

    /** What the app can ask for. Rust calls it as `window.phone`, from another thread. */
    private inner class Phone {
        @JavascriptInterface
        fun handleBack(byTheApp: Boolean) = runOnUiThread { back.isEnabled = byTheApp }

        @JavascriptInterface
        fun languages(): String = resources.configuration.locales.toLanguageTags()

        @JavascriptInterface
        fun keepScreenAwake(awake: Boolean) = runOnUiThread {
            val flag = WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON
            if (awake) window.addFlags(flag) else window.clearFlags(flag)
        }
    }

    private fun sendEvent(name: String) {
        webView?.evaluateJavascript("window.dispatchEvent(new Event('$name'))", null)
    }

    // Called before the page loads
    override fun onWebViewCreate(webView: WebView) {
        this.webView = webView
        webView.setBackgroundColor(Color.TRANSPARENT)
        webView.addJavascriptInterface(Phone(), "phone")
        applyConfiguration(resources.configuration)
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // The Rust code starts in super.onCreate, and cannot ask Android by itself
        Os.setenv("KEEPSCORE_DATA", filesDir.path, true)
        super.onCreate(savedInstanceState)
        onBackPressedDispatcher.addCallback(this, back)
        applyConfiguration(resources.configuration)

        ViewCompat.setOnApplyWindowInsetsListener(content()) { view, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime()
            )
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    // The manifest sends every configuration change here instead of recreating the activity.
    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        applyConfiguration(newConfig)
        sendEvent("phone-languages")
    }

    private fun applyConfiguration(config: Configuration) {
        // Also picks light or dark icons for the system bars
        enableEdgeToEdge()
        val night = config.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        // Shows behind the system bars. A test checks that it matches --background in style.css.
        content().setBackgroundColor(if (night) 0xFF121314.toInt() else 0xFFffffff.toInt())
        // Scales every rem in style.css. The text zoom would only scale the text, not the layout.
        webView?.settings?.textZoom = 100
        webView?.settings?.defaultFontSize = (config.fontScale * 16).roundToInt()
    }

    private fun content(): View = findViewById(android.R.id.content)

    override fun onDestroy() {
        // tao then calls process::exit, which crashes (DioxusLabs/dioxus#6303). Everything is
        // already saved, so end the process first.
        if (!isChangingConfigurations) Process.killProcess(Process.myPid())
        super.onDestroy()
    }
}
