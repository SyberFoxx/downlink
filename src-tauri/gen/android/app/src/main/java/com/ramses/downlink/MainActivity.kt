package com.ramses.downlink

import android.Manifest
import android.app.AlertDialog
import android.content.Context
import android.content.Intent
import android.content.pm.PackageManager
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.os.PowerManager
import android.provider.Settings
import androidx.activity.enableEdgeToEdge
import androidx.activity.result.contract.ActivityResultContracts
import androidx.core.app.ActivityCompat
import androidx.core.content.ContextCompat

class MainActivity : TauriActivity() {
  /**
   * Destino de la copia que se está pidiendo ahora mismo.
   *
   * El mismo selector sirve para la imagen de fondo y para el `cookies.txt`, y la
   * respuesta llega por el mismo sitio, así que hay que recordar qué se pidió
   * para copiar el archivo a la carpeta correcta.
   */
  private var pendingPick: PickRequest? = null

  private data class PickRequest(val folder: String, val mimes: Array<String>)

  /**
   * Selector de archivos con copia a la carpeta privada.
   *
   * Android no devuelve una ruta de archivo sino un `content://`, y el motor de
   * descarga (y la lectura del fondo) necesitan una ruta real. Además, el permiso
   * de lectura sobre el URI es temporal: guardarlo tal cual haría que el archivo
   * se perdiera al reabrir la app. Por eso se copia y se devuelve la ruta.
   */
  private val filePicker = registerForActivityResult(
    ActivityResultContracts.OpenDocument(),
  ) { uri -> deliverPickedFile(uri) }

  /** Selector de carpeta (SAF) para copiar ahí las descargas terminadas. */
  private val treePicker = registerForActivityResult(
    ActivityResultContracts.OpenDocumentTree(),
  ) { uri -> deliverPickedTree(uri) }

  override fun onCreate(savedInstanceState: Bundle?) {
    enableEdgeToEdge()
    super.onCreate(savedInstanceState)
    requestNotificationPermission()
    deliverNativeLibraryDir()
    deliverSharedText(intent)
    // Después del permiso de notificaciones, para no pisar su diálogo.
    window.decorView.postDelayed({ maybeAskBatteryExemption() }, 2500)
  }

  /**
   * Pide POST_NOTIFICATIONS en Android 13+.
   *
   * El aviso de «Descarga completada» que manda Rust pasa por el plugin de
   * notificaciones, pero el sistema lo descarta si la app no tiene el permiso.
   * Se pide al arrancar porque la descarga puede terminar con la app en segundo
   * plano, que es justo cuando el aviso importa; Android deja de preguntar
   * después de dos negativas.
   */
  private fun requestNotificationPermission() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) return
    val granted = ContextCompat.checkSelfPermission(
      this,
      Manifest.permission.POST_NOTIFICATIONS,
    ) == PackageManager.PERMISSION_GRANTED
    if (granted) return
    ActivityCompat.requestPermissions(
      this,
      arrayOf(Manifest.permission.POST_NOTIFICATIONS),
      NOTIFICATION_PERMISSION_REQUEST,
    )
  }

  /**
   * Pide una sola vez excluir Downlink de la optimización de batería.
   *
   * Sin esto, Doze puede congelar el proceso en mitad de una descarga larga con
   * la pantalla apagada. Se guarda que ya se preguntó para no insistir en cada
   * arranque; si el usuario dice que no, se respeta.
   */
  private fun maybeAskBatteryExemption() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.M) return
    val power = getSystemService(PowerManager::class.java) ?: return
    if (power.isIgnoringBatteryOptimizations(packageName)) return

    val prefs = getSharedPreferences("downlink", Context.MODE_PRIVATE)
    if (prefs.getBoolean("battery_exemption_asked", false)) return
    prefs.edit().putBoolean("battery_exemption_asked", true).apply()

    AlertDialog.Builder(this)
      .setTitle("Descargas largas")
      .setMessage(
        "Android puede cortar las descargas en segundo plano para ahorrar batería. " +
          "Si excluís Downlink de la optimización, una descarga sigue aunque apagues la pantalla.",
      )
      .setPositiveButton("Permitir") { _, _ ->
        try {
          startActivity(
            Intent(
              Settings.ACTION_REQUEST_IGNORE_BATTERY_OPTIMIZATIONS,
              Uri.parse("package:$packageName"),
            ),
          )
        } catch (_: Exception) {
          // Si el sistema no ofrece el diálogo, se sigue sin la exclusión.
        }
      }
      .setNegativeButton("Ahora no", null)
      .show()
  }

  private companion object {
    const val NOTIFICATION_PERMISSION_REQUEST = 1001
  }

  override fun onNewIntent(intent: Intent) {
    super.onNewIntent(intent)
    deliverSharedText(intent)
  }

  /**
   * Entrega a Rust la carpeta donde Android ha extraído las bibliotecas nativas
   * (`lib/arm64-v8a/`). Ahí viajan los motores (ffmpeg, CPython, quickjs) y es el
   * único directorio desde el que Android deja *ejecutar* algo a una app normal.
   *
   * La ruta la calcula Android y cambia con cada instalación, así que Rust no
   * puede adivinarla: se la tiene que decir esta actividad, y cuanto antes mejor,
   * porque la primera descarga no puede llegar antes que esta llamada.
   */
  private fun deliverNativeLibraryDir() {
    val dir = applicationInfo.nativeLibraryDir ?: return
    if (dir.isEmpty()) return
    pushNativeLibraryDir(dir)
  }

  /**
   * Entrega a Rust el texto que ha compartido otra app. Android lo manda en
   * `EXTRA_TEXT`, muchas veces con el título del vídeo delante; quedarse con el
   * enlace es cosa de la interfaz.
   *
   * `onCreate` cubre el arranque en frío (lo normal al compartir) y `onNewIntent`
   * el caso de que Downlink ya estuviera abierto.
   */
  private fun deliverSharedText(intent: Intent?) {
    val text = when (intent?.action) {
      Intent.ACTION_SEND ->
        intent.getStringExtra(Intent.EXTRA_TEXT)
          ?: intent.clipData?.getItemAt(0)?.coerceToText(this)?.toString()
      // Varios enlaces: llegan como lista en `EXTRA_TEXT` o por `ClipData`.
      Intent.ACTION_SEND_MULTIPLE ->
        intent.getStringArrayListExtra(Intent.EXTRA_TEXT)?.joinToString("\n")
          ?: intent.getStringArrayExtra(Intent.EXTRA_TEXT)?.joinToString("\n")
          ?: intent.getStringExtra(Intent.EXTRA_TEXT)
          ?: intent.clipData?.let { clip ->
            (0 until clip.itemCount)
              .mapNotNull { clip.getItemAt(it).coerceToText(this)?.toString() }
              .joinToString("\n")
          }
      // Abrir un enlace «con Downlink» desde el navegador.
      Intent.ACTION_VIEW -> intent.dataString
      else -> null
    }
    if (text.isNullOrBlank()) return
    pushSharedText(text)
  }

  /**
   * Publica en la galería el archivo que acaba de descargar Rust.
   *
   * La llama Rust por JNI cuando una descarga termina. Devuelve el `content://`
   * de `MediaStore` o `null` si no se pudo; en ese caso el archivo privado sigue
   * donde estaba y la interfaz avisa de que hay que buscarlo a mano.
   */
  @Suppress("unused")
  fun publishToMediaStore(path: String, mimeType: String): String? =
    MediaStoreBridge.publish(this, path, mimeType)

  /**
   * Abre un archivo descargado (ruta real o `content://`). Devuelve el URI que
   * se abrió, o `null` si no hay ninguna app que pueda abrirlo.
   *
   * Devuelve una cadena y no un `boolean` porque Rust llama a este método con un
   * único puente JNI compartido que espera `String`; así los dos métodos —abrir y
   * publicar— usan la misma firma y el código de Rust no se duplica.
   */
  @Suppress("unused")
  fun openDownloaded(pathOrUri: String): String? =
    if (MediaStoreBridge.open(this, pathOrUri)) pathOrUri else null

  /**
   * Abre el selector de imágenes del sistema. Lo llama Rust cuando el usuario
   * pulsa «Elegir imagen» en Apariencia.
   *
   * No devuelve nada: el resultado llega después, por
   * [pushPickedWallpaper]. La interfaz de Rust espera ese dato con un tiempo
   * máximo, así que no puede devolverse aquí.
   */
  @Suppress("unused")
  fun pickWallpaper() {
    // `image/*` sin tipos concretos: cada teléfono expone sus propios MIME y
    // enumerarlos dejaría fuera formatos válidos.
    pickInto("wallpapers", arrayOf("image/*"))
  }

  /**
   * Abre el selector de archivos para el `cookies.txt`. Lo llama Rust.
   *
   * Se aceptan todos los tipos MIME, porque algunos gestores de archivos no marcan
   * el `.txt` como `text/plain` y entonces no dejarían elegirlo.
   */
  @Suppress("unused")
  fun pickCookiesFile() {
    pickInto("cookies", arrayOf("text/plain", "*/*"))
  }

  /**
   * Abre el selector de carpeta del sistema (SAF). Lo llama Rust desde Ajustes.
   *
   * El resultado llega por [pushPickedTree] con permiso persistente, así que la
   * copia funciona también en arranques posteriores.
   */
  @Suppress("unused")
  fun pickDownloadTree() {
    treePicker.launch(null)
  }

  private fun deliverPickedTree(uri: android.net.Uri?) {
    if (uri == null) {
      pushPickedTree("")
      return
    }
    try {
      contentResolver.takePersistableUriPermission(
        uri,
        Intent.FLAG_GRANT_READ_URI_PERMISSION or Intent.FLAG_GRANT_WRITE_URI_PERMISSION,
      )
    } catch (_: SecurityException) {
      // Si el proveedor no permite permiso persistente, igual sirve esta sesión.
    }
    pushPickedTree(uri.toString())
  }

  /**
   * Copia el archivo a la carpeta elegida con SAF y devuelve su `content://`.
   *
   * Sustituye a `MediaStore` cuando el usuario eligió una carpeta: así el archivo
   * aparece donde él quiere (Descargas, una SD, Drive…) y no solo en la galería.
   */
  @Suppress("unused")
  fun publishToTree(treeUri: String, path: String, mimeType: String): String? {
    return try {
      val tree = android.net.Uri.parse(treeUri)
      val parent = android.provider.DocumentsContract.buildDocumentUriUsingTree(
        tree,
        android.provider.DocumentsContract.getTreeDocumentId(tree),
      )
      val name = java.io.File(path).name
      val destino = android.provider.DocumentsContract
        .createDocument(contentResolver, parent, mimeType, name)
        ?: return null
      java.io.File(path).inputStream().use { input ->
        val salida = contentResolver.openOutputStream(destino) ?: return null
        salida.use { output -> input.copyTo(output) }
      }
      // La copia privada ya no hace falta: el archivo vive en la carpeta elegida.
      java.io.File(path).delete()
      destino.toString()
    } catch (_: Exception) {
      null
    }
  }

  private fun pickInto(folder: String, mimes: Array<String>) {
    pendingPick = PickRequest(folder, mimes)
    filePicker.launch(mimes)
  }

  /** Copia el archivo elegido y entrega su ruta a Rust (o cadena vacía si no hay). */
  private fun deliverPickedFile(uri: android.net.Uri?) {
    val request = pendingPick
    pendingPick = null
    if (uri == null || request == null) {
      notifyBothPickersEmpty()
      return
    }
    val path = MediaStoreBridge.copyToPrivateStorage(this, uri, request.folder)
    val value = path ?: ""
    // Los dos usos comparten el mismo selector, así que se avisa a los dos; Rust
    // solo está esperando uno y el otro recibe el valor y lo descarta.
    pushPickedWallpaper(value)
    pushPickedCookies(value)
  }

  private fun notifyBothPickersEmpty() {
    pushPickedWallpaper("")
    pushPickedCookies("")
  }

  /**
   * Arranca el servicio en primer plano para que la descarga no muera al salir
   * de la app. Lo llama Rust cuando empieza la primera descarga.
   */
  @Suppress("unused")
  fun startDownloadService(text: String) {
    DownloadService.start(this, text)
  }

  /**
   * Refresca la notificación de descarga. `percent` va de 0 a 100, o -1 si no se
   * conoce (barra indeterminada).
   */
  @Suppress("unused")
  fun updateDownloadService(text: String, percent: Int) {
    DownloadService.update(this, text, percent)
  }

  /** Retira la notificación cuando ya no queda ninguna descarga. */
  @Suppress("unused")
  fun stopDownloadService() {
    DownloadService.stop(this)
  }

  private external fun pushSharedText(text: String)
  private external fun pushNativeLibraryDir(dir: String)
  private external fun pushPickedWallpaper(path: String)
  private external fun pushPickedCookies(path: String)
  private external fun pushPickedTree(uri: String)
}
