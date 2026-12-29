// PROTOTYPE. Works around DioxusLabs/dioxus#5155, #6303 and #5885.
package dev.dioxus.main

import android.content.res.Configuration
import android.graphics.Color
import android.os.Bundle
import android.os.Process
import android.util.Log
import android.view.View
import android.view.WindowManager
import android.webkit.WebView
import androidx.activity.OnBackPressedCallback
import androidx.core.view.ViewCompat
import androidx.core.view.WindowCompat
import androidx.core.view.WindowInsetsCompat

typealias BuildConfig = @APP_ID@.BuildConfig

class MainActivity : WryActivity() {
    // wry listens for KEYCODE_BACK, which predictive back no longer sends at target API 36.
    override val handleBackNavigation: Boolean = false
    private var webView: WebView? = null

    override fun onWebViewCreate(webView: WebView) {
        this.webView = webView
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        window.addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON)

        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                val view = webView
                val list = view?.copyBackForwardList()
                Log.i("PROTOTYPE", "back canGoBack=${view?.canGoBack()} index=${list?.currentIndex} size=${list?.size}")
                // Leaving through moveTaskToBack avoids the crash when the activity is destroyed.
                if (view != null && view.canGoBack()) view.goBack() else moveTaskToBack(true)
            }
        })

        colourSystemBars(resources.configuration)
        // Target API 36 always draws edge to edge.
        ViewCompat.setOnApplyWindowInsetsListener(findViewById(android.R.id.content)) { view, insets ->
            val bars = insets.getInsets(
                WindowInsetsCompat.Type.systemBars() or
                    WindowInsetsCompat.Type.displayCutout() or
                    WindowInsetsCompat.Type.ime()
            )
            view.setPadding(bars.left, bars.top, bars.right, bars.bottom)
            WindowInsetsCompat.CONSUMED
        }
    }

    override fun onConfigurationChanged(newConfig: Configuration) {
        super.onConfigurationChanged(newConfig)
        colourSystemBars(newConfig)
    }

    private fun colourSystemBars(config: Configuration) {
        val night = config.uiMode and Configuration.UI_MODE_NIGHT_MASK == Configuration.UI_MODE_NIGHT_YES
        // Same colours as --bg in the CSS
        findViewById<View>(android.R.id.content)
            .setBackgroundColor(if (night) Color.rgb(0x13, 0x13, 0x18) else Color.WHITE)
        WindowCompat.getInsetsController(window, window.decorView).apply {
            isAppearanceLightStatusBars = !night
            isAppearanceLightNavigationBars = !night
        }
    }

    override fun onDestroy() {
        Log.i("PROTOTYPE", "destroy finishing=$isFinishing changing=$isChangingConfigurations")
        // tao calls process::exit once the activity is destroyed, which aborts. Every score is
        // already on disk, so end the process first.
        if (!isChangingConfigurations) Process.killProcess(Process.myPid())
        super.onDestroy()
    }
}
