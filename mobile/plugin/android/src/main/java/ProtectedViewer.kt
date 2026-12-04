// Protected PDFs on Android (#183): Rupert tries the passwords it has and
// shows the document itself, with Android's own PDF renderer: another app
// would ask for the password every time. Reading only: nothing is saved, and
// there's no sharing or printing here (a document with the library's password
// is sent from the computer).
//
// Android opens PDFs with a password from Android 15 on (`PdfRenderer` with
// `LoadParams`), and on Android 12 to 14 when the phone's system updates
// brought `PdfRendererPreV` (SDK extension 13). Elsewhere `pdfPassword` says
// "not locked", and the document goes to another app as before.

package io.github.micki_b.rupert.phone

import android.annotation.SuppressLint
import android.app.Activity
import android.content.Intent
import android.content.res.Configuration
import android.graphics.Bitmap
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.ColorDrawable
import android.graphics.drawable.GradientDrawable
import android.graphics.pdf.LoadParams
import android.graphics.pdf.PdfRenderer
import android.graphics.pdf.PdfRendererPreV
import android.graphics.pdf.RenderParams
import android.os.Build
import android.os.Bundle
import android.os.Handler
import android.os.Looper
import android.os.ParcelFileDescriptor
import android.os.ext.SdkExtensions
import android.text.TextUtils
import android.util.TypedValue
import android.view.GestureDetector
import android.view.Gravity
import android.view.MotionEvent
import android.view.ScaleGestureDetector
import android.view.View
import android.view.ViewGroup
import android.widget.AbsListView
import android.widget.BaseAdapter
import android.widget.FrameLayout
import android.widget.HorizontalScrollView
import android.widget.ImageView
import android.widget.LinearLayout
import android.widget.ListView
import android.widget.TextView
import androidx.activity.ComponentActivity
import androidx.activity.enableEdgeToEdge
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import app.tauri.annotation.InvokeArg
import app.tauri.plugin.Invoke
import app.tauri.plugin.JSObject
import java.io.File
import java.util.concurrent.Executors
import kotlin.math.min
import kotlin.math.roundToInt

@InvokeArg
class PdfPasswordArgs {
  lateinit var path: String
  var passwords: Array<String> = arrayOf()
}

@InvokeArg
class ProtectedArgs {
  lateinit var path: String
  lateinit var password: String
  var close: String = "Close"
}

// MARK: - Opening

/** A PDF opened with Android's renderer, whichever this phone has. */
internal interface Pages : AutoCloseable {
  val count: Int
  /** Page `index` drawn `width` pixels wide, on white. */
  fun render(index: Int, width: Int): Bitmap
}

private object ProtectedPdfs {
  /** Whether this phone's renderer takes a password. */
  val supported: Boolean
    get() = Build.VERSION.SDK_INT >= 35 ||
      (Build.VERSION.SDK_INT >= 31 && SdkExtensions.getExtensionVersion(Build.VERSION_CODES.S) >= 13)

  /** Opens `file`; `password` null for none. Throws `SecurityException`
   * when it needs another password. */
  @SuppressLint("NewApi")
  fun open(file: File, password: String?): Pages {
    val fd = ParcelFileDescriptor.open(file, ParcelFileDescriptor.MODE_READ_ONLY)
    try {
      val params = LoadParams.Builder().apply { if (password != null) setPassword(password) }.build()
      return if (Build.VERSION.SDK_INT >= 35) {
        val r = PdfRenderer(fd, params)
        object : Pages {
          override val count = r.pageCount
          override fun render(index: Int, width: Int): Bitmap = r.openPage(index).use { page ->
            draw(width, page.width, page.height) { page.render(it, null, null, PdfRenderer.Page.RENDER_MODE_FOR_DISPLAY) }
          }
          override fun close() = r.close()
        }
      } else {
        val r = PdfRendererPreV(fd, params)
        object : Pages {
          override val count = r.pageCount
          override fun render(index: Int, width: Int): Bitmap = r.openPage(index).use { page ->
            draw(width, page.width, page.height) { page.render(it, null, null, RenderParams.Builder(RenderParams.RENDER_MODE_FOR_DISPLAY).build()) }
          }
          override fun close() = r.close()
        }
      }
    } catch (e: Throwable) {
      fd.close()
      throw e
    }
  }

  private fun draw(width: Int, pageW: Int, pageH: Int, paint: (Bitmap) -> Unit): Bitmap {
    val w = width.coerceAtLeast(1)
    val h = (w.toLong() * pageH / pageW.coerceAtLeast(1)).toInt().coerceAtLeast(1)
    val bitmap = Bitmap.createBitmap(w, h, Bitmap.Config.ARGB_8888)
    bitmap.eraseColor(Color.WHITE)
    paint(bitmap)
    return bitmap
  }

  /** Whether `file` needs a password, and which of `passwords` opens it. */
  fun which(file: File, passwords: Array<String>): Pair<Boolean, Int?> {
    if (!supported) return false to null
    try {
      open(file, null).close()
      return false to null
    } catch (e: SecurityException) {
      // Locked: try the ones we have.
    } catch (e: Exception) {
      return false to null // can't be read at all: left to another app
    }
    val index = passwords.indexOfFirst { password ->
      try {
        open(file, password).close()
        true
      } catch (e: Exception) {
        false
      }
    }
    return true to index.takeIf { it >= 0 }
  }
}

// MARK: - Commands (called from RupertPlugin)

private val background = Executors.newSingleThreadExecutor()

/** Whether a (downloaded) PDF needs a password, and which of those given opens it. */
internal fun pdfPassword(invoke: Invoke) {
  val args = invoke.parseArgs(PdfPasswordArgs::class.java)
  background.execute {
    val (locked, index) = ProtectedPdfs.which(File(args.path), args.passwords)
    val result = JSObject().put("locked", locked)
    if (index != null) result.put("index", index)
    invoke.resolve(result)
  }
}

/** Shows a (downloaded) protected PDF, opened with its password. */
internal fun previewProtected(activity: Activity, invoke: Invoke) {
  val args = invoke.parseArgs(ProtectedArgs::class.java)
  val file = File(args.path)
  background.execute {
    val pages = try {
      ProtectedPdfs.open(file, args.password)
    } catch (e: Exception) {
      invoke.reject("The PDF couldn't be opened.")
      return@execute
    }
    // Handed over in memory: the password stays out of the intent, which
    // Android may keep.
    ProtectedViewerActivity.handOver(pages, file.name, args.close)
    activity.runOnUiThread {
      activity.startActivity(Intent(activity, ProtectedViewerActivity::class.java))
      invoke.resolve()
    }
  }
}

// MARK: - Viewer

/** The pages one under another, as wide as the screen; pinch or double-tap
 * to zoom in, and the page number shows while scrolling. */
class ProtectedViewerActivity : ComponentActivity() {
  companion object {
    private var waiting: Triple<Pages, String, String>? = null

    internal fun handOver(pages: Pages, title: String, close: String) {
      synchronized(this) {
        waiting?.first?.close()
        waiting = Triple(pages, title, close)
      }
    }

    private fun take(): Triple<Pages, String, String>? = synchronized(this) { waiting.also { waiting = null } }

    private const val MAX_ZOOM = 2.5f
    /** Pictures of pages stay below this many pixels wide: memory. */
    private const val MAX_PIXELS = 2600
  }

  private var pages: Pages? = null
  private val renderer = Executors.newSingleThreadExecutor()
  private val main = Handler(Looper.getMainLooper())
  private lateinit var list: ListView
  private lateinit var across: HorizontalScrollView
  private lateinit var place: TextView
  private var zoom = 1f
  private var viewWidth = 0
  private val hidePlace = Runnable { place.animate().alpha(0f).setDuration(300).start() }

  override fun onCreate(savedInstanceState: Bundle?) {
    super.onCreate(savedInstanceState)
    // Recreated after Android ended the app: the pages (and the password)
    // are gone, so back to the list.
    val (opened, title, closeLabel) = take() ?: run {
      finish()
      return
    }
    pages = opened
    enableEdgeToEdge()

    val dark = (resources.configuration.uiMode and Configuration.UI_MODE_NIGHT_MASK) == Configuration.UI_MODE_NIGHT_YES
    val backdrop = if (dark) Color.rgb(28, 28, 30) else Color.rgb(242, 242, 247)
    val ink = if (dark) Color.WHITE else Color.BLACK
    val accent = if (dark) Color.rgb(214, 170, 120) else Color.rgb(120, 78, 40)

    val root = LinearLayout(this).apply {
      orientation = LinearLayout.VERTICAL
      setBackgroundColor(backdrop)
    }

    // MARK: Bar: Close, then the file name
    val bar = LinearLayout(this).apply {
      orientation = LinearLayout.HORIZONTAL
      gravity = Gravity.CENTER_VERTICAL
      setPadding(dp(8), dp(6), dp(16), dp(6))
    }
    bar.addView(TextView(this).apply {
      text = closeLabel
      setTextColor(accent)
      setTextSize(TypedValue.COMPLEX_UNIT_SP, 17f)
      typeface = Typeface.DEFAULT_BOLD
      setPadding(dp(8), dp(8), dp(12), dp(8))
      isClickable = true
      isFocusable = true
      setOnClickListener { finish() }
    })
    bar.addView(TextView(this).apply {
      text = title
      setTextColor(ink)
      setTextSize(TypedValue.COMPLEX_UNIT_SP, 17f)
      isSingleLine = true
      ellipsize = TextUtils.TruncateAt.MIDDLE
    }, LinearLayout.LayoutParams(0, ViewGroup.LayoutParams.WRAP_CONTENT, 1f))
    root.addView(bar)

    // MARK: Pages, zoom
    var pinch: ScaleGestureDetector? = null
    var taps: GestureDetector? = null
    // Sees every touch before the lists do, so a pinch reaches the zoom.
    val stage = object : FrameLayout(this) {
      override fun dispatchTouchEvent(ev: MotionEvent): Boolean {
        pinch?.onTouchEvent(ev)
        taps?.onTouchEvent(ev)
        if (pinch?.isInProgress == true) {
          // The lists don't scroll during a pinch.
          val cancel = MotionEvent.obtain(ev).apply { action = MotionEvent.ACTION_CANCEL }
          super.dispatchTouchEvent(cancel)
          cancel.recycle()
          return true
        }
        return super.dispatchTouchEvent(ev)
      }
    }
    across = object : HorizontalScrollView(this) {
      // Sideways only when zoomed in.
      override fun onInterceptTouchEvent(ev: MotionEvent) = zoom > 1f && super.onInterceptTouchEvent(ev)
      override fun onTouchEvent(ev: MotionEvent) = zoom > 1f && super.onTouchEvent(ev)
    }.apply {
      isFillViewport = true
      isHorizontalScrollBarEnabled = false
    }
    list = ListView(this).apply {
      divider = null
      dividerHeight = 0
      selector = ColorDrawable(Color.TRANSPARENT)
      clipToPadding = false
      adapter = PageAdapter()
      setOnScrollListener(object : AbsListView.OnScrollListener {
        override fun onScrollStateChanged(view: AbsListView, state: Int) {}
        override fun onScroll(view: AbsListView, first: Int, visible: Int, total: Int) = showPlace()
      })
    }
    across.addView(list, FrameLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, ViewGroup.LayoutParams.MATCH_PARENT))
    stage.addView(across)

    place = TextView(this).apply {
      setTextColor(Color.WHITE)
      setTextSize(TypedValue.COMPLEX_UNIT_SP, 13f)
      setPadding(dp(10), dp(4), dp(10), dp(4))
      background = GradientDrawable().apply {
        cornerRadius = dp(12).toFloat()
        setColor(Color.argb(170, 0, 0, 0))
      }
      alpha = 0f
    }
    stage.addView(place, FrameLayout.LayoutParams(
      ViewGroup.LayoutParams.WRAP_CONTENT, ViewGroup.LayoutParams.WRAP_CONTENT,
      Gravity.BOTTOM or Gravity.CENTER_HORIZONTAL,
    ).apply { bottomMargin = dp(24) })
    root.addView(stage, LinearLayout.LayoutParams(ViewGroup.LayoutParams.MATCH_PARENT, 0, 1f))

    ViewCompat.setOnApplyWindowInsetsListener(root) { v, insets ->
      val edges = insets.getInsets(WindowInsetsCompat.Type.systemBars() or WindowInsetsCompat.Type.displayCutout())
      v.setPadding(edges.left, edges.top, edges.right, 0)
      list.setPadding(0, dp(4), 0, dp(4) + edges.bottom)
      insets
    }

    pinch = ScaleGestureDetector(this, object : ScaleGestureDetector.SimpleOnScaleGestureListener() {
      private var start = 1f
      private var factor = 1f
      override fun onScaleBegin(d: ScaleGestureDetector): Boolean {
        start = zoom
        factor = 1f
        return true
      }
      override fun onScale(d: ScaleGestureDetector): Boolean {
        factor *= d.scaleFactor
        // A preview while pinching; the pages are drawn again at the end.
        val shown = (start * factor).coerceIn(1f, MAX_ZOOM) / zoom
        list.pivotX = d.focusX + across.scrollX
        list.pivotY = d.focusY
        list.scaleX = shown
        list.scaleY = shown
        return true
      }
      override fun onScaleEnd(d: ScaleGestureDetector) {
        list.scaleX = 1f
        list.scaleY = 1f
        setZoom((start * factor).coerceIn(1f, MAX_ZOOM), d.focusX)
      }
    })
    taps = GestureDetector(this, object : GestureDetector.SimpleOnGestureListener() {
      override fun onDoubleTap(e: MotionEvent): Boolean {
        setZoom(if (zoom > 1f) 1f else 2f, e.x)
        return true
      }
    })

    setContentView(root)
    across.addOnLayoutChangeListener { _, left, _, right, _, _, _, _, _ ->
      if (right - left != viewWidth) {
        viewWidth = right - left
        main.post { setZoom(zoom, 0f) }
      }
    }
  }

  /** Draws the pages `level` times as wide as the screen, keeping the page
   * in view and the point under `focusX` where it was. */
  private fun setZoom(level: Float, focusX: Float) {
    if (viewWidth == 0) return
    val before = zoom
    val first = list.firstVisiblePosition
    val top = list.getChildAt(0)?.top ?: 0
    val x = (across.scrollX + focusX) / before
    zoom = level
    list.layoutParams = list.layoutParams.apply { width = (viewWidth * zoom).roundToInt() }
    (list.adapter as BaseAdapter).notifyDataSetChanged()
    list.setSelectionFromTop(first, (top * zoom / before).roundToInt())
    across.post { across.scrollTo((x * zoom - focusX).roundToInt().coerceAtLeast(0), 0) }
  }

  private fun showPlace() {
    val count = pages?.count ?: return
    if (count < 2 || !::place.isInitialized) return
    place.text = "${list.firstVisiblePosition + 1} / $count"
    place.animate().cancel()
    place.alpha = 1f
    main.removeCallbacks(hidePlace)
    main.postDelayed(hidePlace, 1200)
  }

  private fun dp(v: Int) = (v * resources.displayMetrics.density).roundToInt()

  override fun onDestroy() {
    super.onDestroy()
    main.removeCallbacksAndMessages(null)
    renderer.shutdownNow()
    // Closed once a page being drawn is done, never during it.
    val closing = pages ?: return
    pages = null
    Thread { synchronized(closing) { closing.close() } }.start()
  }

  // MARK: Page rows

  /** A row: a white page with a margin, drawn when it scrolls into view. */
  private inner class PageAdapter : BaseAdapter() {
    override fun getCount() = pages?.count ?: 0
    override fun getItem(position: Int) = position
    override fun getItemId(position: Int) = position.toLong()

    override fun getView(position: Int, convertView: View?, parent: ViewGroup): View {
      val row = (convertView as? FrameLayout) ?: FrameLayout(this@ProtectedViewerActivity).apply {
        setPadding(dp(8), dp(4), dp(8), dp(4))
        addView(ImageView(this@ProtectedViewerActivity).apply {
          scaleType = ImageView.ScaleType.FIT_XY
          setBackgroundColor(Color.WHITE)
        })
      }
      val image = row.getChildAt(0) as ImageView
      val width = ((list.layoutParams.width.takeIf { it > 0 } ?: viewWidth) - dp(16)).coerceAtLeast(1)
      val key = position to width
      image.tag = key
      image.setImageBitmap(null)
      // US Letter until the page is drawn.
      image.layoutParams = FrameLayout.LayoutParams(width, (width * 11f / 8.5f).roundToInt())
      val drawn = min(width, MAX_PIXELS)
      renderer.execute {
        val doc = pages ?: return@execute
        if (image.tag != key) return@execute // scrolled past already
        val bitmap = try {
          synchronized(doc) { if (pages == null) null else doc.render(position, drawn) }
        } catch (e: Exception) {
          null
        } ?: return@execute
        main.post {
          if (image.tag == key) {
            image.layoutParams = FrameLayout.LayoutParams(width, (width.toLong() * bitmap.height / bitmap.width).toInt())
            image.setImageBitmap(bitmap)
          }
        }
      }
      return row
    }
  }
}
