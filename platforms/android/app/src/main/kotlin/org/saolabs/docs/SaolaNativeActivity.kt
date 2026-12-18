package org.saolabs.docs

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import org.saolabs.docs.generated.SaolaGenerated
import dev.saola.saolanative.SaolaApp
import dev.saola.saolanative.SaolaRoot
import dev.saola.saolanative.SaolaTheme

class SaolaNativeActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        SaolaApp.init(applicationContext)
        SaolaGenerated.boot()
        setContent {
            SaolaTheme {
                SaolaRoot(initial = SaolaGenerated.initial) { route ->
                    SaolaGenerated.Screen(route)
                }
            }
        }
    }
}
