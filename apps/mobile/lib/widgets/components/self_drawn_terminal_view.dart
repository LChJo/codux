import 'dart:async';
import 'dart:collection';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:codux_protocol_ffi/codux_protocol_ffi.dart';
import 'package:flutter/material.dart';
import 'package:flutter/physics.dart';
import 'package:flutter/services.dart';

import '../../services/remote_terminal_output_controller.dart';
import '../../services/terminal_editing_controller.dart';
import '../../theme/app_theme.dart';
import '../../theme/terminal_theme.dart';
import 'terminal_builtin_glyphs.dart';
import 'terminal_image_store.dart';

/// Fallback for glyphs the primary font lacks. The bundled monochrome
/// `TerminalSymbols` (a Noto Sans Symbols 2 subset) comes first so terminal
/// markers -- `⏺` record, `⏵⏵` arrows, the `✽✶✷` spinner -- resolve to one
/// consistent text font instead of the colour-emoji font (wrong look) or a
/// patchwork of system fonts (the spinner flickering between sizes). It only
/// holds symbol blocks, so ASCII/CJK still fall through to the fonts after it.
/// Emoji stays last.
/// `Symbols Nerd Font Mono` (bundled, same asset as desktop) covers the
/// private-use-area icons (starship, eza, ...) no system font has.
final List<String> _terminalGlyphFallback = Platform.isIOS
    ? const [
        'TerminalSymbols',
        'Symbols Nerd Font Mono',
        'Menlo',
        'PingFang SC',
        'AppleColorEmoji',
      ]
    : const [
        'TerminalSymbols',
        'Symbols Nerd Font Mono',
        'monospace',
        'sans-serif',
        'Noto Sans Symbols 2',
        'Noto Color Emoji',
      ];

/// Self-drawn terminal that renders the shared Rust core's cell grid directly.
/// The Rust `HeadlessTerminalScreen` is the single source of truth — the same
/// snapshot the GPUI desktop draws from — so there is no second VT parser, no
/// ANSI replay, and no scrollback reconstruction to drift.
class SelfDrawnTerminalView extends StatefulWidget {
  const SelfDrawnTerminalView({
    super.key,
    required this.sessionId,
    required this.controller,
    required this.repaintSignal,
    required this.fontSize,
    this.onResize,
    this.onInput,
    this.onSendKey,
    this.onCursorMetrics,
    this.onSelectionChanged,
    this.onRequestKeyboard,
    this.keyboardRequested = false,
    this.keyboardRequestSerial = 0,
    this.inputController,
  });

  final String? sessionId;
  final RemoteTerminalOutputController controller;

  /// Fires whenever terminal output for the active session changes; the view
  /// re-reads the snapshot (gated by render generation) and repaints.
  final Listenable repaintSignal;
  final double fontSize;
  final void Function(int cols, int rows)? onResize;

  /// Raw typed text (batched by the host send path, same as the native view).
  final ValueChanged<String>? onInput;

  /// Pre-encoded key bytes (enter, backspace, ...), sent immediately.
  final ValueChanged<String>? onSendKey;
  final ValueChanged<TerminalCursorMetrics?>? onCursorMetrics;

  /// Selected text (null when the selection is cleared), for the copy action.
  final ValueChanged<String?>? onSelectionChanged;

  /// Called when the user taps the terminal body, to bring up the keyboard.
  final VoidCallback? onRequestKeyboard;

  final bool keyboardRequested;
  final int keyboardRequestSerial;
  final TerminalEditingController? inputController;

  @override
  State<SelfDrawnTerminalView> createState() => _SelfDrawnTerminalViewState();
}

class _SelfDrawnTerminalViewState extends State<SelfDrawnTerminalView>
    with SingleTickerProviderStateMixin {
  static const double _lineHeightMultiplier = 1.3;
  static final String _fontFamily = Platform.isIOS ? 'Menlo' : 'monospace';

  // Per-run paragraph cache, keyed by (text, color, style). Rendering whole
  // line runs keeps one shared baseline for text and symbols in the same row.
  final Map<String, ui.Paragraph> _glyphCache = {};

  late TerminalEditingController _editing;
  final FocusNode _focusNode = FocusNode();

  TerminalScreenSnapshot? _snapshot;
  // Decoded images for the placements in `_snapshot`; bytes arrive once per
  // image and decode asynchronously.
  final TerminalImageStore _images = TerminalImageStore();
  int _appliedGen = -1;
  double _cellWidth = 0;
  double _cellHeight = 0;
  // Target text baseline within a cell (from the top). Every run is drawn so its
  // own baseline lands here, which keeps fallback-font glyphs (CJK, symbols)
  // aligned with the primary monospace text instead of sitting lower.
  double _glyphBaseline = 0;
  int _cols = 0;
  int _rows = 0;
  // When the host grid is taller than the phone's viewport, the view shows the
  // bottom window by default; this is how far (in pixels) the user has dragged
  // that window UP to reveal the rows clipped above. 0 = pinned to the bottom
  // (the live prompt / input box). Reset on session switch.
  double _bottomWindowPan = 0;
  TerminalCursorMetrics? _lastCursorMetrics;

  // Momentum (fling) scrolling: a friction simulation drives scroll-pixel
  // deltas after the finger lifts, decelerating to a stop.
  late final AnimationController _fling = AnimationController.unbounded(
    vsync: this,
  );
  double _flingLast = 0;

  // Text selection. Endpoints are anchored to the scrollback as "lines from
  // the bottom" (lfb) + column. On continuous history growth, both endpoints
  // and cached row keys move by the same number of new lines.
  // `_selCells` accumulates the cells the user scrolls over
  // during a selection so a multi-screen selection can still be copied.
  final GlobalKey _termKey = GlobalKey();
  ({int lfb, int col})? _selAnchor;
  ({int lfb, int col})? _selFocus;
  final Map<int, Map<int, TerminalScreenCell>> _selCells = {};
  Timer? _autoScrollTimer;
  int _autoScrollDir = 0;
  Offset? _lastSelectLocal;
  bool _lastSelectMovesAnchor = false;

  // Cursor focus/blink: a focused terminal shows a solid blinking block; an
  // unfocused one shows a hollow outline (mirrors desktop terminal behavior).
  Timer? _blinkTimer;
  bool _cursorBlinkOn = true;

  @override
  void initState() {
    super.initState();
    _measureCell();
    _attachEditing();
    _focusNode.addListener(_onFocusChange);
    _fling.addListener(_onFlingTick);
    widget.repaintSignal.addListener(_onSignal);
    WidgetsBinding.instance.addPostFrameCallback((_) {
      _refresh(force: true);
      _applyKeyboard();
    });
  }

  @override
  void didUpdateWidget(covariant SelfDrawnTerminalView oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.inputController != widget.inputController) {
      _editing.removeListener(_onEditingReset);
      if (oldWidget.inputController == null) _editing.dispose();
      _attachEditing();
    }
    if (widget.repaintSignal != oldWidget.repaintSignal) {
      oldWidget.repaintSignal.removeListener(_onSignal);
      widget.repaintSignal.addListener(_onSignal);
    }
    if (widget.fontSize != oldWidget.fontSize) {
      _glyphCache.clear();
      _measureCell();
      _cols = 0;
      _rows = 0;
      _scheduleRefresh();
    }
    if (widget.sessionId != oldWidget.sessionId ||
        widget.controller != oldWidget.controller) {
      if (widget.inputController == null) _editing.bind(widget.sessionId);
      _appliedGen = -1;
      _bottomWindowPan = 0;
      _lastCursorMetrics = null;
      final hadSelection = _selAnchor != null;
      _resetSelection();
      if (hadSelection) {
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (mounted && _selAnchor == null) {
            widget.onSelectionChanged?.call(null);
          }
        });
      }
      final sessionId = widget.sessionId;
      if (sessionId == null) {
        _snapshot = null;
      } else {
        // Adopt our column width for the new session's screen but keep its
        // host-driven row count: the host owns the row count for remote viewers
        // (it stays taller than the phone's viewport), and clamping it here is
        // what clipped a TUI's bottom-anchored input box. Read the snapshot
        // synchronously so the first frame paints at the right size -- no stale
        // content and no resize-reflow flashing through.
        var snapshot = widget.controller.screenSnapshot(sessionId);
        final screenRows = snapshot?.rows ?? _rows;
        if (_cols > 0 && screenRows > 0) {
          widget.controller.resizeScreen(
            sessionId,
            cols: _cols,
            rows: screenRows,
          );
          snapshot = widget.controller.screenSnapshot(sessionId);
        }
        _snapshot = snapshot;
        _adoptImages(snapshot, sessionId);
        _appliedGen = widget.controller.renderGeneration(sessionId);
        // Sync the host PTY to this session's viewport after the frame (so a
        // repaint/TUI app paints at the mobile row count, not the host's old
        // size). Deduped by the viewport controller if already in sync.
        WidgetsBinding.instance.addPostFrameCallback((_) {
          if (!mounted || widget.sessionId != sessionId) return;
          if (_cols > 0 && _rows > 0) widget.onResize?.call(_cols, _rows);
          _refresh(force: true);
        });
      }
    }
    if (widget.keyboardRequestSerial != oldWidget.keyboardRequestSerial ||
        widget.keyboardRequested != oldWidget.keyboardRequested) {
      _applyKeyboard();
    }
  }

  /// Start/stop the blink loop on focus change and repaint so the cursor flips
  /// between solid (focused) and hollow (unfocused).
  void _onFocusChange() {
    if (_focusNode.hasFocus) {
      _startBlink();
    } else {
      _stopBlink();
    }
    if (mounted) setState(() {});
  }

  void _startBlink() {
    _blinkTimer?.cancel();
    _cursorBlinkOn = true;
    _blinkTimer = Timer.periodic(const Duration(milliseconds: 530), (_) {
      if (!mounted) return;
      setState(() => _cursorBlinkOn = !_cursorBlinkOn);
    });
  }

  void _stopBlink() {
    _blinkTimer?.cancel();
    _blinkTimer = null;
    _cursorBlinkOn = true;
  }

  @override
  void dispose() {
    widget.repaintSignal.removeListener(_onSignal);
    _editing.removeListener(_onEditingReset);
    if (widget.inputController == null) _editing.dispose();
    _focusNode.removeListener(_onFocusChange);
    _focusNode.dispose();
    _fling.dispose();
    _autoScrollTimer?.cancel();
    _blinkTimer?.cancel();
    _images.dispose();
    super.dispose();
  }

  bool _signalRefreshScheduled = false;

  // Coalesce repaint signals to at most one snapshot read per frame. A burst of
  // live-output frames -- a high-latency relay flushing its backlog, or the
  // baseline replay during a project / relay<->direct switch -- used to drive a
  // full FFI snapshot decode + setState for EVERY message, starving the frame
  // budget and stalling scroll and the whole UI. Reading once per frame collapses
  // the burst into a single decode without losing the latest state.
  void _onSignal() {
    if (_signalRefreshScheduled) return;
    _signalRefreshScheduled = true;
    WidgetsBinding.instance.scheduleFrameCallback((_) {
      _signalRefreshScheduled = false;
      if (mounted) _refresh();
    });
  }

  /// Refresh after the current frame. Used from `didUpdateWidget` so the
  /// snapshot read and its `onCursorMetrics` callback never call `setState`
  /// on an ancestor while the tree is still building.
  void _scheduleRefresh({bool force = true}) {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (mounted) _refresh(force: force);
    });
  }

  void _applyKeyboard() {
    if (!mounted) return;
    if (widget.keyboardRequested) {
      _showKeyboard();
    } else if (_focusNode.hasFocus) {
      _focusNode.unfocus();
    }
  }

  /// Show the soft keyboard. When the field is already focused (e.g. the
  /// keyboard was dismissed by the system or after a selection) `requestFocus`
  /// is a no-op and the IME would not reappear, so re-open it explicitly.
  void _showKeyboard() {
    if (_focusNode.hasFocus) {
      SystemChannels.textInput.invokeMethod('TextInput.show');
    } else {
      _focusNode.requestFocus();
    }
  }

  void _measureCell() {
    // Mirror the desktop (GPUI) terminal exactly: glyphs use the font's natural
    // line metrics, and the tight ascent+descent band is centered within the
    // cell height. Desktop computes `padding_top = (line_height - ascent -
    // descent) / 2` and draws the baseline at `padding_top + ascent`; drawing
    // the natural paragraph at `_glyphTop` reproduces that, since a natural
    // paragraph's box top sits `ascent` above the baseline.
    final paragraph =
        (ui.ParagraphBuilder(
          ui.ParagraphStyle(fontFamily: _fontFamily, fontSize: widget.fontSize),
        )..addText('M')).build()..layout(
          const ui.ParagraphConstraints(width: double.infinity),
        );
    _cellWidth = paragraph.maxIntrinsicWidth;
    _cellHeight = widget.fontSize * _lineHeightMultiplier;
    final lines = paragraph.computeLineMetrics();
    if (lines.isNotEmpty) {
      final m = lines.first;
      // Center the primary font's ascent+descent band, then the baseline sits
      // `ascent` below the band's top.
      _glyphBaseline = (_cellHeight + m.ascent - m.descent) / 2;
    } else {
      _glyphBaseline = (_cellHeight + widget.fontSize) / 2;
    }
  }

  // ---- input ---------------------------------------------------------------

  void _attachEditing() {
    _editing =
        widget.inputController ??
        TerminalEditingController(
          onText: (text) => widget.onInput?.call(text),
          onKeyBytes: (bytes) => widget.onSendKey?.call(bytes),
          inputMode: () =>
              _snapshot?.inputMode ?? const TerminalScreenInputMode(),
        );
    if (widget.inputController == null) _editing.bind(widget.sessionId);
    _editing.addListener(_onEditingReset);
  }

  void _onEditingReset() {
    if (mounted) setState(() {});
  }

  // ---- snapshot / grid -----------------------------------------------------

  /// Feed the snapshot's image blobs to the decoder and, once per missing
  /// image, ask the host router to send the bytes again.
  void _adoptImages(TerminalScreenSnapshot? snapshot, String? sessionId) {
    _images.ingest(snapshot);
    if (sessionId == null) return;
    if (_images.takeResendRequests().isEmpty) return;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted || widget.sessionId != sessionId) return;
      widget.controller.requestImages(sessionId);
      _refresh(force: true);
    });
  }

  void _refresh({bool force = false}) {
    final sessionId = widget.sessionId;
    if (sessionId == null) {
      if (_snapshot != null) setState(() => _snapshot = null);
      return;
    }
    final gen = widget.controller.renderGeneration(sessionId);
    if (!force && gen == _appliedGen) return;
    final snapshot = widget.controller.screenSnapshot(sessionId);
    _appliedGen = gen;
    _adoptImages(snapshot, sessionId);
    final previousText = _selectedText();
    final hadSelection = _selAnchor != null;
    if (mounted) {
      setState(() {
        _reconcileSelection(snapshot);
        _snapshot = snapshot;
        _captureSelectionCells();
      });
    }
    if (hadSelection &&
        (_selAnchor == null || _selectedText() != previousText)) {
      _emitSelection();
    }
    _emitCursorMetrics();
  }

  /// A local render identity, not the viewport offset, establishes whether
  /// the same row coordinates survived. A proven rebuild preserves only the
  /// previous primary scrollback prefix, not its live viewport.
  void _reconcileSelection(TerminalScreenSnapshot? next) {
    final previous = _snapshot;
    if (_selAnchor == null || _selFocus == null) return;
    if (previous == null ||
        next == null ||
        previous.selectionEpoch == null ||
        previous.selectionRebuild == null ||
        next.selectionRebuild == null ||
        previous.selectionEpoch != next.selectionEpoch ||
        previous.cols != next.cols ||
        previous.rows != next.rows ||
        previous.inputMode.alternateScreen != next.inputMode.alternateScreen ||
        next.totalLines < previous.totalLines) {
      _resetSelection();
      return;
    }
    if (previous.selectionRebuild != next.selectionRebuild) {
      // The proof checks old retained history, not rows in the live viewport.
      if (_selAnchor!.lfb < previous.rows || _selFocus!.lfb < previous.rows) {
        _resetSelection();
        return;
      }
      _selCells.removeWhere((lfb, _) => lfb < previous.rows);
    }
    final delta = next.totalLines - previous.totalLines;
    if (delta == 0) return;
    _selAnchor = (lfb: _selAnchor!.lfb + delta, col: _selAnchor!.col);
    _selFocus = (lfb: _selFocus!.lfb + delta, col: _selFocus!.col);
    final shifted = {
      for (final entry in _selCells.entries) entry.key + delta: entry.value,
    };
    _selCells
      ..clear()
      ..addAll(shifted);
  }

  void _emitCursorMetrics() {
    final callback = widget.onCursorMetrics;
    final snapshot = _snapshot;
    if (callback == null || snapshot == null || _cellHeight <= 0) return;
    // Report the cursor's VISIBLE row (after the bottom-window lift), not its
    // raw host-grid row -- otherwise the keyboard-lift math would treat a row
    // near the host's tall bottom as far lower than where it actually paints.
    final start = _bottomWindowStartRows();
    final visibleRow = start > 0
        ? (snapshot.cursor.row - start).clamp(0, snapshot.rows)
        : snapshot.cursor.row;
    final metrics = TerminalCursorMetrics(
      row: visibleRow,
      col: snapshot.cursor.col,
      lineHeight: _cellHeight,
    );
    if (metrics == _lastCursorMetrics) return;
    _lastCursorMetrics = metrics;
    callback(metrics);
  }

  void _syncGrid(BoxConstraints constraints) {
    final sessionId = widget.sessionId;
    if (sessionId == null || _cellWidth <= 0 || _cellHeight <= 0) return;
    final cols = (constraints.maxWidth / _cellWidth).floor().clamp(1, 1000);
    final rows = (constraints.maxHeight / _cellHeight).floor().clamp(1, 1000);
    if (cols == _cols && rows == _rows) return;
    _cols = cols;
    _rows = rows;
    // The local cell screen keeps the HOST's row count (its current snapshot
    // rows); only the column width follows the phone. The host owns rows for
    // remote viewers, so clamping them to the phone's shorter viewport here is
    // what clipped a TUI's bottom-anchored input box. The measured rows are
    // still sent as the resize REQUEST (the host adopts our cols, keeps rows).
    final screenRows = _snapshot?.rows ?? rows;
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted || widget.sessionId != sessionId) return;
      widget.controller.resizeScreen(sessionId, cols: cols, rows: screenRows);
      widget.onResize?.call(cols, rows);
      _refresh(force: true);
    });
  }

  // ---- scroll --------------------------------------------------------------

  double _wheelAccum = 0;

  void _scrollBy(double pixels) {
    final sessionId = widget.sessionId;
    if (sessionId == null || _cellHeight <= 0 || pixels == 0) return;
    final mode = _snapshot?.inputMode;
    final snap = _snapshot;
    // Drag the bottom-window first when the host grid overflows the viewport:
    // reveal the rows clipped above the live bottom before handing the gesture
    // to scrollback / the app. Scroll up (pixels>0) pans toward the top; scroll
    // down pans back toward the bottom, but only once scrollback is exhausted
    // (displayOffset==0) so history scrolls before the window re-pins.
    if (snap != null && _cellHeight > 0) {
      final maxPan = _bottomWindowStartRows() * _cellHeight;
      if (maxPan > 0 && (pixels > 0 || snap.displayOffset == 0)) {
        final next = (_bottomWindowPan + pixels).clamp(0.0, maxPan);
        final consumed = next - _bottomWindowPan;
        if (consumed != 0) {
          setState(() => _bottomWindowPan = next);
          pixels -= consumed;
          if (pixels == 0) return;
        }
      }
    }
    // Forward the gesture to the app only when it owns scrolling:
    //  - mouse tracking on  -> send wheel events (Claude Code, vim, ...);
    //  - alternate screen + alternate-scroll -> translate to arrow keys
    //    (pagers like less). NOTE: the alternate-scroll mode bit is often set
    //    even on the normal screen, so it must be gated by alternateScreen --
    //    otherwise scrolling at a shell prompt sends arrows and cycles command
    //    history instead of scrolling the scrollback.
    if (mode != null) {
      if (mode.mouseTracking) {
        _forwardScroll(pixels, mode, useWheel: true);
        return;
      }
      if (mode.alternateScreen && mode.alternateScroll) {
        _forwardScroll(pixels, mode, useWheel: false);
        return;
      }
    }
    widget.controller.scrollScreenPixels(
      sessionId,
      pixels: pixels,
      cellHeight: _cellHeight,
    );
    _refresh(force: true);
  }

  void _forwardScroll(
    double pixels,
    TerminalScreenInputMode mode, {
    required bool useWheel,
  }) {
    final snapshot = _snapshot;
    if (snapshot == null) return;
    _wheelAccum += pixels;
    // One tick per cell-height of drag; dragging down (positive) reveals older
    // content, i.e. a wheel-up / up-arrow.
    while (_wheelAccum.abs() >= _cellHeight) {
      final up = _wheelAccum > 0;
      _wheelAccum += up ? -_cellHeight : _cellHeight;
      final bytes = useWheel
          ? terminalMouseInput(
              action: 'press',
              button: up ? 'wheelUp' : 'wheelDown',
              row: (snapshot.rows / 2).floor(),
              col: (snapshot.cols / 2).floor(),
              mouseMotion: mode.mouseMotion,
              mouseDrag: mode.mouseDrag,
              sgrMouse: mode.sgrMouse,
              utf8Mouse: mode.utf8Mouse,
            )
          : terminalKeyInput(
              key: up ? 'up' : 'down',
              applicationCursor: mode.applicationCursor,
            );
      if (bytes.isNotEmpty) widget.onSendKey?.call(bytes);
    }
  }

  void _onDragStart(DragStartDetails details) {
    _fling.stop();
    _wheelAccum = 0;
  }

  void _onDragUpdate(DragUpdateDetails details) => _scrollBy(details.delta.dy);

  void _onDragEnd(DragEndDetails details) {
    final velocity = details.velocity.pixelsPerSecond.dy;
    if (_cellHeight <= 0 || velocity.abs() < 80) {
      _settleScroll();
      return;
    }
    // Decelerating momentum scroll: the friction sim's position is the running
    // scroll offset in pixels; each tick we feed the delta to the core.
    _flingLast = 0;
    _fling.value = 0;
    _fling
        .animateWith(FrictionSimulation(0.135, 0, velocity))
        .whenCompleteOrCancel(_settleScroll);
  }

  void _onFlingTick() {
    final value = _fling.value;
    _scrollBy(value - _flingLast);
    _flingLast = value;
  }

  void _settleScroll() {
    final sessionId = widget.sessionId;
    if (sessionId == null) return;
    widget.controller.settleScreenPixelScroll(sessionId);
    _refresh(force: true);
  }

  // ---- selection -----------------------------------------------------------

  double _scrollShift() {
    final snapshot = _snapshot;
    if (snapshot == null) return 0;
    return snapshot.scrollPixelOffset -
        snapshot.marginRows * _cellHeight +
        _bottomWindowShift();
  }

  // The host keeps a taller grid than the phone's viewport for remote viewers,
  // so a snapshot can have more rows than fit on screen. Lift the grid by the
  // overflow so its BOTTOM rows -- the live prompt / TUI input box / cursor --
  // sit at the viewport bottom instead of being clipped below it. Returns <= 0
  // (an upward shift); 0 when the grid fits (no clamping, draw from the top).
  double _bottomWindowShift() {
    if (_cellHeight <= 0) return 0;
    final maxPan = _bottomWindowStartRows() * _cellHeight;
    if (maxPan <= 0) return 0;
    // Pinned to the content bottom (pan 0) lifts by the full overflow; dragging
    // up (pan -> maxPan) reduces the lift toward 0, revealing the clipped top.
    final pan = _bottomWindowPan.clamp(0.0, maxPan);
    return -(maxPan - pan);
  }

  // Rows clipped above the visible window. The grid can be taller than the
  // viewport AND its content can sit anywhere in it: a TUI fills to the bottom
  // (input box on the last rows), but a fresh shell prints a few lines at the
  // top with the rest blank. Anchor the window to the bottom of the CONTENT
  // (the last non-blank row, or the cursor) rather than the bottom of the grid
  // -- otherwise a short screen shows its empty bottom and hides the content off
  // the top. Returns 0 when the content already fits the viewport.
  int _bottomWindowStartRows() {
    final snapshot = _snapshot;
    if (snapshot == null || _rows <= 0) return 0;
    var lastRow = snapshot.cursor.visible ? snapshot.cursor.row : 0;
    for (final cell in snapshot.cells) {
      if (cell.row > lastRow) lastRow = cell.row;
    }
    final start = lastRow - _rows + 1;
    return start > 0 ? start : 0;
  }

  /// Lines-from-bottom of a viewport row (row 0 = top). Stable under scrolling.
  int _rowToLfb(int viewportRow) {
    final snapshot = _snapshot;
    if (snapshot == null) return viewportRow;
    return snapshot.displayOffset + (snapshot.rows - 1 - viewportRow);
  }

  /// Inverse of [_rowToLfb] for the current snapshot (may be off-screen).
  int _lfbToRow(int lfb) {
    final snapshot = _snapshot;
    if (snapshot == null) return lfb;
    return snapshot.displayOffset + snapshot.rows - 1 - lfb;
  }

  ({int lfb, int col}) _cellAt(Offset local) {
    final shift = _scrollShift();
    final rows = _snapshot?.rows ?? 1;
    final col = _cellWidth > 0 ? (local.dx / _cellWidth).floor() : 0;
    var row = _cellHeight > 0 ? ((local.dy - shift) / _cellHeight).floor() : 0;
    row = row.clamp(0, rows - 1);
    return (lfb: _rowToLfb(row), col: col < 0 ? 0 : col);
  }

  /// Record the currently-visible cells (keyed by their scrollback line) so a
  /// selection that scrolls across more than one screen can still be copied.
  void _captureSelectionCells() {
    if (_selAnchor == null) return;
    final snapshot = _snapshot;
    if (snapshot == null) return;
    for (var row = 0; row < snapshot.rows; row++) {
      _selCells.remove(_rowToLfb(row));
    }
    for (final cell in snapshot.cells) {
      if (cell.row < 0 || cell.row >= snapshot.rows) continue;
      (_selCells[_rowToLfb(cell.row)] ??= {})[cell.col] = cell;
    }
  }

  void _onLongPressStart(LongPressStartDetails details) {
    _fling.stop();
    _selCells.clear();
    final cell = _cellAt(details.localPosition);
    setState(() {
      _selAnchor = cell;
      _selFocus = cell;
    });
    _captureSelectionCells();
  }

  void _onLongPressMove(LongPressMoveUpdateDetails details) {
    if (_selAnchor == null) return;
    _extendSelection(details.localPosition, moveAnchor: false);
  }

  void _onLongPressEnd(LongPressEndDetails details) {
    _stopAutoScroll();
    _emitSelection();
  }

  void _extendSelection(Offset local, {required bool moveAnchor}) {
    final cell = _cellAt(local);
    setState(() {
      if (moveAnchor) {
        _selAnchor = cell;
      } else {
        _selFocus = cell;
      }
    });
    _lastSelectLocal = local;
    _lastSelectMovesAnchor = moveAnchor;
    _captureSelectionCells();
    _maybeAutoScroll(local);
  }

  void _maybeAutoScroll(Offset local) {
    final height =
        _termKey.currentContext?.size?.height ?? context.size?.height;
    const zone = 48.0;
    var dir = 0;
    if (local.dy < zone) {
      dir = -1;
    } else if (height != null && local.dy > height - zone) {
      dir = 1;
    }
    if (dir == 0) {
      _stopAutoScroll();
      return;
    }
    if (_autoScrollTimer != null && _autoScrollDir == dir) return;
    _autoScrollDir = dir;
    _autoScrollTimer?.cancel();
    _autoScrollTimer = Timer.periodic(
      const Duration(milliseconds: 40),
      (_) => _autoScrollTick(),
    );
  }

  void _autoScrollTick() {
    if (_selAnchor == null || _cellHeight <= 0) {
      _stopAutoScroll();
      return;
    }
    // Dragging toward the top scrolls into history (positive pixels); toward
    // the bottom scrolls back toward the live tail.
    _scrollBy(_autoScrollDir < 0 ? _cellHeight : -_cellHeight);
    if (_selAnchor == null) return;
    final local = _lastSelectLocal;
    if (local == null) return;
    final cell = _cellAt(local);
    setState(() {
      if (_lastSelectMovesAnchor) {
        _selAnchor = cell;
      } else {
        _selFocus = cell;
      }
    });
    _captureSelectionCells();
  }

  void _stopAutoScroll() {
    _autoScrollTimer?.cancel();
    _autoScrollTimer = null;
    _autoScrollDir = 0;
  }

  void _onHandlePanStart(bool isStart) {
    _fling.stop();
    final range = _normalizedSelection();
    if (range == null) return;
    final (start, end) = range;
    setState(() {
      // The dragged handle becomes the moving focus; the other end is fixed.
      _selAnchor = isStart ? end : start;
      _selFocus = isStart ? start : end;
    });
  }

  void _onHandlePanUpdate(DragUpdateDetails details) {
    final box = _termKey.currentContext?.findRenderObject() as RenderBox?;
    if (box == null) return;
    _extendSelection(
      box.globalToLocal(details.globalPosition),
      moveAnchor: false,
    );
  }

  void _onHandlePanEnd(DragEndDetails details) {
    _stopAutoScroll();
    _emitSelection();
  }

  void _emitSelection() {
    final text = _selectedText();
    widget.onSelectionChanged?.call(text.isEmpty ? null : text);
  }

  void _resetSelection() {
    _stopAutoScroll();
    _selAnchor = null;
    _selFocus = null;
    _selCells.clear();
  }

  void _clearSelection() {
    if (_selAnchor == null && _selFocus == null) return;
    setState(_resetSelection);
    widget.onSelectionChanged?.call(null);
  }

  /// Normalize anchor/focus into (start, end) in reading order. Larger lfb is
  /// higher up the scrollback, so the start endpoint has the larger lfb.
  (({int lfb, int col}), ({int lfb, int col}))? _normalizedSelection() {
    final a = _selAnchor;
    final b = _selFocus;
    if (a == null || b == null) return null;
    final aFirst = a.lfb > b.lfb || (a.lfb == b.lfb && a.col <= b.col);
    return aFirst ? (a, b) : (b, a);
  }

  String _selectedText() {
    final range = _normalizedSelection();
    if (range == null) return '';
    final (start, end) = range;
    final cols = _snapshot?.cols ?? 0;
    final buffer = StringBuffer();
    for (var lfb = start.lfb; lfb >= end.lfb; lfb--) {
      final lo = lfb == start.lfb ? start.col : 0;
      final hi = lfb == end.lfb ? end.col : cols - 1;
      final cells = _selCells[lfb] ?? const {};
      final line = StringBuffer();
      var col = lo;
      while (col <= hi) {
        final cell = cells[col];
        if (cell != null && !cell.hidden && cell.text.isNotEmpty) {
          line.write(cell.text);
          col += cell.width < 1 ? 1 : cell.width;
        } else {
          line.write(' ');
          col += 1;
        }
      }
      buffer.write(line.toString().replaceAll(RegExp(r'[ \t]+$'), ''));
      if (lfb > end.lfb) buffer.write('\n');
    }
    return buffer.toString();
  }

  /// Pixel position (in the painter's coordinate space) of a selection corner.
  Offset _selectionCorner(({int lfb, int col}) endpoint, {required bool end}) {
    final shift = _scrollShift();
    final row = _lfbToRow(endpoint.lfb);
    final x = (endpoint.col + (end ? 1 : 0)) * _cellWidth;
    final y = (row + (end ? 1 : 0)) * _cellHeight + shift;
    return Offset(x, y);
  }

  Widget? _buildHandle({required bool isStart}) {
    final range = _normalizedSelection();
    if (range == null || _cellWidth <= 0 || _cellHeight <= 0) return null;
    final endpoint = isStart ? range.$1 : range.$2;
    final row = _lfbToRow(endpoint.lfb);
    final rows = _snapshot?.rows ?? 0;
    if (row < 0 || row >= rows) return null; // endpoint scrolled off-screen
    final corner = _selectionCorner(endpoint, end: !isStart);
    const target = 24.0;
    return Positioned(
      left: corner.dx - target / 2,
      top: isStart ? corner.dy - target : corner.dy,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onPanStart: (_) => _onHandlePanStart(isStart),
        onPanUpdate: _onHandlePanUpdate,
        onPanEnd: _onHandlePanEnd,
        child: SizedBox(
          width: target,
          height: target,
          child: Center(
            child: Container(
              width: 14,
              height: 14,
              decoration: const BoxDecoration(
                color: Color(0xFF409CFF),
                shape: BoxShape.circle,
              ),
            ),
          ),
        ),
      ),
    );
  }

  /// Intercept the terminal control keys that the focused IME field would
  /// otherwise eat (arrows move the caret, tab traverses focus, esc/function
  /// keys have no text effect) and the Ctrl+letter control bytes. Printable
  /// characters and CJK composition are deliberately left to the EditableText /
  /// IME path (`_handleInputChange`), so the IME composes candidates instead of
  /// the raw pinyin letters leaking into the terminal, and nothing double-sends.
  /// This fires as an ancestor of the hidden input, before the app-level text
  /// editing shortcuts, so a connected hardware keyboard works once the terminal
  /// is focused (a tap raises the IME / focuses the field).
  KeyEventResult _handleHardwareKey(FocusNode node, KeyEvent event) {
    if (event is! KeyDownEvent && event is! KeyRepeatEvent) {
      return KeyEventResult.ignored;
    }
    // While the IME is composing (CJK candidate bar open) let it own every key.
    final composing = _editing.field.value.composing;
    if (composing.isValid && !composing.isCollapsed) {
      return KeyEventResult.ignored;
    }
    final keyboard = HardwareKeyboard.instance;
    final ctrl = keyboard.isControlPressed;
    final alt = keyboard.isAltPressed;
    final shift = keyboard.isShiftPressed;
    // Ctrl+letter → control byte (Ctrl+C = 0x03, …), portable and host-safe;
    // kitty-mode apps get the CSI-u encoding from the shared encoder instead.
    final ch = event.character;
    if (ctrl && !alt && ch != null && ch.length == 1) {
      final upper = ch.toUpperCase().codeUnitAt(0);
      if (upper >= 0x41 && upper <= 0x5A) {
        _editing.sendKey(
          TerminalKeyIntent(ch.toLowerCase(), shift: shift, control: true),
        );
        return KeyEventResult.handled;
      }
    }
    final named = _hardwareKeyName(event.logicalKey);
    if (named != null) {
      _editing.sendKey(
        TerminalKeyIntent(named, shift: shift, alt: alt, control: ctrl),
      );
      return KeyEventResult.handled;
    }
    // Printable text → fall through to the IME field (composition-safe).
    return KeyEventResult.ignored;
  }

  /// Control keys the terminal needs that the IME field has no text effect for
  /// (or would mishandle).
  ///
  /// Enter IS handled here: many keyboards (hardware, and soft IMEs like Sogou)
  /// deliver Return as a KEY EVENT that the system consumes -- it never reaches
  /// the hidden field as committed `\n` text, so the field's newline->Enter path
  /// alone misses it (the symptom: Return does nothing). Intercepting here also
  /// returns `handled`, which preempts the field's newline insertion, so the two
  /// paths never double-send. (textInputAction.newline still covers the rarer
  /// IME that delivers Return purely as a text commit with no key event.)
  ///
  /// Backspace stays excluded: the field maps an emptied input to Backspace and
  /// it works, so intercepting it here would double-send.
  String? _hardwareKeyName(LogicalKeyboardKey key) {
    if (key == LogicalKeyboardKey.enter ||
        key == LogicalKeyboardKey.numpadEnter) {
      return 'enter';
    }
    if (key == LogicalKeyboardKey.tab) return 'tab';
    if (key == LogicalKeyboardKey.escape) return 'esc';
    if (key == LogicalKeyboardKey.arrowUp) return 'up';
    if (key == LogicalKeyboardKey.arrowDown) return 'down';
    if (key == LogicalKeyboardKey.arrowLeft) return 'left';
    if (key == LogicalKeyboardKey.arrowRight) return 'right';
    if (key == LogicalKeyboardKey.home) return 'home';
    if (key == LogicalKeyboardKey.end) return 'end';
    if (key == LogicalKeyboardKey.delete) return 'delete';
    if (key == LogicalKeyboardKey.pageUp) return 'pageup';
    if (key == LogicalKeyboardKey.pageDown) return 'pagedown';
    return null;
  }

  @override
  Widget build(BuildContext context) {
    final startHandle = _buildHandle(isStart: true);
    final endHandle = _buildHandle(isStart: false);
    return Focus(
      // Ancestor key handler: intercepts terminal control keys bubbling up from
      // the focused hidden input before the app-level text editing shortcuts.
      // Not itself focusable, so it never steals focus from the IME field.
      canRequestFocus: false,
      skipTraversal: true,
      onKeyEvent: _handleHardwareKey,
      child: Stack(
        key: _termKey,
        fit: StackFit.expand,
        children: [
          // Hidden input anchor for the soft keyboard / IME. It fills the area
          // but is fully transparent and focused programmatically; the gesture
          // layer above is opaque, so it intercepts all pointers and the anchor
          // never shows a caret or selection of its own. EditableText (vs
          // TextField) needs no Material ancestor.
          EditableText(
            key: ValueKey((_editing, _editing.connectionEpoch)),
            controller: _editing.field,
            focusNode: _focusNode,
            style: const TextStyle(
              fontSize: 1,
              height: 1,
              color: Color(0x00000000),
            ),
            cursorColor: const Color(0x00000000),
            backgroundCursorColor: const Color(0x00000000),
            // A plain text field with suggestions enabled summons the user's full
            // IME (incl. CJK composition / candidate bar) rather than MIUI's
            // basic/secure keyboard. Autocorrect stays off for terminal input.
            keyboardType: TextInputType.text,
            // Enter must INSERT a newline (which _sendText maps to the Enter key)
            // -- not fire the editor's default "done" action, which completes
            // editing and drops terminal focus. This governs both the soft IME's
            // return key and a connected hardware keyboard's Enter.
            textInputAction: TextInputAction.newline,
            maxLines: null,
            autocorrect: false,
            smartQuotesType: SmartQuotesType.disabled,
            smartDashesType: SmartDashesType.disabled,
            enableSuggestions: true,
            showCursor: false,
            rendererIgnoresPointer: true,
          ),
          GestureDetector(
            behavior: HitTestBehavior.opaque,
            // Tapping clears any selection and raises the soft keyboard by
            // focusing the hidden input. A connected hardware keyboard is then
            // routed through the same field (Android keeps the soft IME hidden
            // while it's attached), so CJK composition works and control keys
            // are intercepted by the ancestor key handler.
            onTap: () {
              _clearSelection();
              _showKeyboard();
              widget.onRequestKeyboard?.call();
            },
            onVerticalDragStart: _onDragStart,
            onVerticalDragUpdate: _onDragUpdate,
            onVerticalDragEnd: _onDragEnd,
            onLongPressStart: _onLongPressStart,
            onLongPressMoveUpdate: _onLongPressMove,
            onLongPressEnd: _onLongPressEnd,
            child: LayoutBuilder(
              builder: (context, constraints) {
                _syncGrid(constraints);
                final selection = _normalizedSelection();
                final selStart = selection == null
                    ? null
                    : (row: _lfbToRow(selection.$1.lfb), col: selection.$1.col);
                final selEnd = selection == null
                    ? null
                    : (row: _lfbToRow(selection.$2.lfb), col: selection.$2.col);
                return ColoredBox(
                  color: AppColors.terminalBg,
                  child: CustomPaint(
                    size: Size(constraints.maxWidth, constraints.maxHeight),
                    painter: _TerminalGridPainter(
                      snapshot: _snapshot,
                      cellWidth: _cellWidth,
                      cellHeight: _cellHeight,
                      glyphBaseline: _glyphBaseline,
                      fontSize: widget.fontSize,
                      fontFamily: _fontFamily,
                      glyphCache: _glyphCache,
                      imageStore: _images,
                      selectionStart: selStart,
                      selectionEnd: selEnd,
                      focused: _focusNode.hasFocus,
                      cursorBlinkOn: _cursorBlinkOn,
                      bottomShift: _bottomWindowShift(),
                    ),
                  ),
                );
              },
            ),
          ),
          ?startHandle,
          ?endHandle,
        ],
      ),
    );
  }
}

class _TerminalGridPainter extends CustomPainter {
  _TerminalGridPainter({
    required this.snapshot,
    required this.cellWidth,
    required this.cellHeight,
    required this.glyphBaseline,
    required this.fontSize,
    required this.fontFamily,
    required this.glyphCache,
    this.imageStore,
    this.selectionStart,
    this.selectionEnd,
    this.focused = true,
    this.cursorBlinkOn = true,
    this.bottomShift = 0,
  }) : super(repaint: imageStore?.revision);

  final TerminalScreenSnapshot? snapshot;
  final double cellWidth;
  final double cellHeight;
  final double glyphBaseline;
  final double fontSize;
  final String fontFamily;
  final Map<String, ui.Paragraph> glyphCache;
  final TerminalImageStore? imageStore;
  final ({int row, int col})? selectionStart;
  final ({int row, int col})? selectionEnd;
  final bool focused;
  final bool cursorBlinkOn;

  /// Upward (<= 0) pixel shift so the grid's bottom rows stay visible when the
  /// host grid is taller than the phone's viewport. See `_bottomWindowShift`.
  final double bottomShift;

  @override
  void paint(Canvas canvas, Size size) {
    final snapshot = this.snapshot;
    if (snapshot == null || cellWidth <= 0 || cellHeight <= 0) return;

    canvas.save();
    canvas.clipRect(Offset.zero & size);
    // Smooth scrolling: shift the grid by the sub-row pixel offset, and lift
    // any pre-rendered overscan rows (host-served scroll) above the viewport.
    canvas.translate(
      0,
      snapshot.scrollPixelOffset -
          snapshot.marginRows * cellHeight +
          bottomShift,
    );

    final bgPaint = Paint();
    final rows = SplayTreeMap<int, List<TerminalScreenCell>>();
    for (final cell in snapshot.cells) {
      if (cell.row < 0) continue;
      rows.putIfAbsent(cell.row, () => <TerminalScreenCell>[]).add(cell);
      final colors = TerminalTheme.resolveCellColors(
        fg: cell.fg,
        bg: cell.bg,
        inverse: cell.inverse,
        bold: cell.bold,
        dim: cell.dim,
      );
      final span = cell.width < 1 ? 1 : cell.width;
      final x = cell.col * cellWidth;
      final y = cell.row * cellHeight;

      if (colors.drawBackground) {
        bgPaint.color = colors.bg;
        canvas.drawRect(
          Rect.fromLTWH(x, y, cellWidth * span, cellHeight),
          bgPaint,
        );
      }
    }

    _paintImages(canvas, snapshot, belowText: true);

    for (final entry in rows.entries) {
      entry.value.sort((left, right) => left.col.compareTo(right.col));
      _paintBuiltinGraphics(canvas, entry.value);
      for (final run in _rowRuns(entry.value)) {
        final paragraph = _paragraph(
          run.text,
          run.color,
          bold: run.bold,
          italic: run.italic,
          underline: run.underline,
          underlineColor: run.underlineColor,
          strikeout: run.strikeout,
        );
        // Anchor each run to its grid column. A run never spans wider than its
        // cells (monospace advance == cellWidth), but a wide glyph (CJK) drawn
        // by a fallback font is often narrower than its 2-cell span; centering
        // it keeps the next column — and the cursor — at the right place instead
        // of leaving a gap that grows per character.
        final spanWidth = run.widthCols * cellWidth;
        final glyphWidth = paragraph.maxIntrinsicWidth;
        final dx =
            run.startCol * cellWidth +
            (glyphWidth < spanWidth ? (spanWidth - glyphWidth) / 2 : 0);
        canvas.drawParagraph(
          paragraph,
          Offset(
            dx,
            entry.key * cellHeight +
                glyphBaseline -
                _paragraphAscent(paragraph),
          ),
        );
      }
    }

    _paintImages(canvas, snapshot, belowText: false);
    _paintSelection(canvas, snapshot);
    _paintCursor(canvas, snapshot);
    canvas.restore();
  }

  /// Nominal cell size the shared engine uses to turn image pixels into a cell
  /// span; must match `TERMINAL_CELL_WIDTH_PX` / `TERMINAL_CELL_HEIGHT_PX` in
  /// `codux-terminal-core`.
  static const double _nominalCellWidth = 10;
  static const double _nominalCellHeight = 20;

  void _paintImages(
    Canvas canvas,
    TerminalScreenSnapshot snapshot, {
    required bool belowText,
  }) {
    final store = imageStore;
    if (store == null || snapshot.images.isEmpty) return;
    final ordered = <(int, TerminalScreenImagePlacement)>[
      for (var index = 0; index < snapshot.images.length; index++)
        (index, snapshot.images[index]),
    ]..sort((left, right) {
        final byZ = left.$2.zIndex.compareTo(right.$2.zIndex);
        return byZ != 0 ? byZ : left.$1.compareTo(right.$1);
      });

    for (final (_, image) in ordered) {
      if (belowText ? image.zIndex >= 0 : image.zIndex < 0) continue;
      final box = Rect.fromLTWH(
        image.col * cellWidth,
        image.row * cellHeight,
        image.cols * cellWidth,
        image.rows * cellHeight,
      );
      final decoded = store.imageFor(image.id);
      if (decoded == null) {
        // Bytes not delivered, still decoding, or undecodable: a placeholder
        // keeps the layout honest without failing the frame.
        canvas.drawRect(box, Paint()..color = const Color(0x22FFFFFF));
        canvas.drawRect(
          box.deflate(0.5),
          Paint()
            ..style = PaintingStyle.stroke
            ..strokeWidth = 1
            ..color = const Color(0x55FFFFFF),
        );
        continue;
      }
      // Source rectangle in image pixels; a zero width or height means the
      // whole image, and the rectangle is clamped to what was decoded.
      final sourceX = image.sourceX.clamp(0, decoded.width - 1);
      final sourceY = image.sourceY.clamp(0, decoded.height - 1);
      final source = Rect.fromLTWH(
        sourceX.toDouble(),
        sourceY.toDouble(),
        (image.sourceWidth > 0 ? image.sourceWidth : decoded.width)
            .clamp(1, decoded.width - sourceX)
            .toDouble(),
        (image.sourceHeight > 0 ? image.sourceHeight : decoded.height)
            .clamp(1, decoded.height - sourceY)
            .toDouble(),
      );
      final unitX = cellWidth / _nominalCellWidth;
      final unitY = cellHeight / _nominalCellHeight;
      final Rect destination;
      if (image.fit == 'scale') {
        // Kitty `c`/`r`: the source rectangle fills the cell box.
        destination = Rect.fromLTWH(
          box.left + image.offsetX * unitX,
          box.top + image.offsetY * unitY,
          box.width,
          box.height,
        );
      } else if (image.fit == 'pixel') {
        destination = Rect.fromLTWH(
          box.left + image.offsetX * unitX,
          box.top + image.offsetY * unitY,
          source.width * unitX,
          source.height * unitY,
        );
      } else {
        final scale = [
          box.width / decoded.width,
          box.height / decoded.height,
          1.0,
        ].reduce((left, right) => left < right ? left : right);
        final width = decoded.width * scale;
        final height = decoded.height * scale;
        destination = Rect.fromLTWH(
          box.left + (box.width - width) / 2,
          box.top + (box.height - height) / 2,
          width,
          height,
        );
      }
      canvas.save();
      canvas.clipRect(box);
      canvas.drawImageRect(
        decoded,
        source,
        destination,
        Paint()..filterQuality = FilterQuality.medium,
      );
      canvas.restore();
    }
  }

  void _paintBuiltinGraphics(Canvas canvas, List<TerminalScreenCell> cells) {
    for (final cell in cells) {
      if (cell.hidden || cell.text.isEmpty) continue;
      final graphic = terminalBuiltinGraphicForText(cell.text);
      if (graphic == null) continue;
      final colors = TerminalTheme.resolveCellColors(
        fg: cell.fg,
        bg: cell.bg,
        inverse: cell.inverse,
        bold: cell.bold,
        dim: cell.dim,
      );
      final span = cell.width < 1 ? 1 : cell.width;
      paintTerminalBuiltinGraphic(
        canvas,
        Rect.fromLTWH(
          cell.col * cellWidth,
          cell.row * cellHeight,
          cellWidth * span,
          cellHeight,
        ),
        colors.fg,
        graphic,
      );
    }
  }

  void _paintSelection(Canvas canvas, TerminalScreenSnapshot snapshot) {
    final start = selectionStart;
    final end = selectionEnd;
    if (start == null || end == null) return;
    // Translucent tint over selected cells; text stays readable underneath.
    final paint = Paint()..color = const Color(0x55409CFF);
    final lastRow = snapshot.rows - 1;
    for (var row = start.row; row <= end.row; row++) {
      if (row < 0 || row > lastRow) continue;
      final lo = row == start.row ? start.col : 0;
      final hi = row == end.row ? end.col : snapshot.cols - 1;
      if (hi < lo) continue;
      final x = lo * cellWidth;
      final width = (hi - lo + 1) * cellWidth;
      canvas.drawRect(
        Rect.fromLTWH(x, row * cellHeight, width, cellHeight),
        paint,
      );
    }
  }

  void _paintCursor(Canvas canvas, TerminalScreenSnapshot snapshot) {
    final cursor = snapshot.cursor;
    if (!cursor.visible) return;
    if (cursor.row < 0 || cursor.row >= snapshot.rows) return;
    final x = cursor.col * cellWidth;
    final y = cursor.row * cellHeight;
    final paint = Paint()..color = AppColors.terminalText;

    // The cell under the cursor may be double-width (e.g. CJK), so the cursor
    // must span the full glyph, not a single column.
    final cell = _cursorCell(snapshot, cursor.row, cursor.col);
    final span = (cell != null && cell.width > 1) ? cell.width : 1;
    final width = cellWidth * span;

    // Unfocused: always a hollow outline block, never blinking. Focused: the
    // host's shape, blinking (skip the off phase).
    if (!focused) {
      paint
        ..style = PaintingStyle.stroke
        ..strokeWidth = 1;
      canvas.drawRect(
        Rect.fromLTWH(x + 0.5, y + 0.5, width - 1, cellHeight - 1),
        paint,
      );
      return;
    }
    if (!cursorBlinkOn) return;

    switch (cursor.shape) {
      case TerminalScreenCursorShape.beam:
        canvas.drawRect(Rect.fromLTWH(x, y, 2, cellHeight), paint);
      case TerminalScreenCursorShape.underline:
        canvas.drawRect(Rect.fromLTWH(x, y + cellHeight - 2, width, 2), paint);
      case TerminalScreenCursorShape.hollowBlock:
        paint
          ..style = PaintingStyle.stroke
          ..strokeWidth = 1;
        canvas.drawRect(Rect.fromLTWH(x, y, width, cellHeight), paint);
      case TerminalScreenCursorShape.block:
        canvas.drawRect(Rect.fromLTWH(x, y, width, cellHeight), paint);
        if (cell != null && !cell.hidden && cell.text.trim().isNotEmpty) {
          final glyph = _paragraph(
            cell.text,
            AppColors.terminalBg,
            bold: cell.bold,
            italic: cell.italic,
            underline: TerminalScreenUnderline.none,
            strikeout: false,
          );
          canvas.drawParagraph(
            glyph,
            Offset(x, y + glyphBaseline - _paragraphAscent(glyph)),
          );
        }
    }
  }

  Iterable<_TerminalRowRun> _rowRuns(List<TerminalScreenCell> cells) sync* {
    _TerminalRowRun? current;
    var nextCol = 0;
    for (final cell in cells) {
      final span = cell.width < 1 ? 1 : cell.width;
      if (cell.hidden || cell.text.isEmpty) {
        if (current != null) {
          yield current;
          current = null;
        }
        nextCol = cell.col + span;
        continue;
      }
      if (terminalBuiltinGraphicForText(cell.text) != null) {
        if (current != null) {
          yield current;
          current = null;
        }
        nextCol = cell.col + span;
        continue;
      }
      final colors = TerminalTheme.resolveCellColors(
        fg: cell.fg,
        bg: cell.bg,
        inverse: cell.inverse,
        bold: cell.bold,
        dim: cell.dim,
      );
      // Cells that don't render from the primary monospace font leave the
      // batched run and render on their own, each positioned at its exact grid
      // column. Otherwise a fallback font's advance (proportional, != cell
      // width) drifts the rest of the run -- e.g. the spinner symbol `✽✶✷`
      // before "Scurrying…" sits in the same colour run as the text, so as it
      // cycles glyphs of different widths the whole word jitters left/right.
      // Two cases: wide cells (CJK, width >= 2), and single-width symbols
      // (codepoint >= U+2000, which fall back to the bundled TerminalSymbols).
      final underlineColor = TerminalTheme.resolveUnderlineColor(
        cell.underlineColor,
        colors.fg,
      );
      if (span != 1 || _isFallbackSymbol(cell.text)) {
        if (current != null) {
          yield current;
          current = null;
        }
        yield _TerminalRowRun.start(
          startCol: cell.col,
          text: cell.text,
          widthCols: span,
          color: colors.fg,
          bold: cell.bold,
          italic: cell.italic,
          underline: cell.underline,
          underlineColor: underlineColor,
          strikeout: cell.strikeout,
        );
        nextCol = cell.col + span;
        continue;
      }
      final gap = cell.col - nextCol;
      if (current == null ||
          !current.canAppend(
            cell: cell,
            color: colors.fg,
            underlineColor: underlineColor,
            gap: gap,
          )) {
        if (current != null) yield current;
        current = _TerminalRowRun.start(
          startCol: cell.col,
          text: cell.text,
          widthCols: span,
          color: colors.fg,
          bold: cell.bold,
          italic: cell.italic,
          underline: cell.underline,
          underlineColor: underlineColor,
          strikeout: cell.strikeout,
        );
      } else {
        current.appendGap(gap);
        current.appendCell(cell.text, span);
      }
      nextCol = cell.col + span;
    }
    if (current != null) yield current;
  }

  /// The run paragraph's own ascent, so we can land its baseline on the shared
  /// `glyphBaseline`. Fallback fonts (CJK, symbols) have a larger ascent than
  /// the primary monospace; baseline-aligning them stops them sitting low.
  double _paragraphAscent(ui.Paragraph paragraph) {
    final metrics = paragraph.computeLineMetrics();
    return metrics.isNotEmpty ? metrics.first.ascent : fontSize * 0.8;
  }

  TerminalScreenCell? _cursorCell(
    TerminalScreenSnapshot snapshot,
    int row,
    int col,
  ) {
    for (final cell in snapshot.cells) {
      if (cell.row == row && cell.col == col) return cell;
    }
    return null;
  }

  ui.Paragraph _paragraph(
    String text,
    Color color, {
    required bool bold,
    required bool italic,
    required TerminalScreenUnderline underline,
    Color? underlineColor,
    required bool strikeout,
  }) {
    final decorationColor = underline == TerminalScreenUnderline.none
        ? color
        : (underlineColor ?? color);
    final key =
        '$text|${color.toARGB32()}|$bold|$italic|${underline.index}|${decorationColor.toARGB32()}|$strikeout';
    final cached = glyphCache[key];
    if (cached != null) return cached;

    final decorations = <TextDecoration>[
      if (underline != TerminalScreenUnderline.none) TextDecoration.underline,
      if (strikeout) TextDecoration.lineThrough,
    ];
    final builder =
        ui.ParagraphBuilder(
            ui.ParagraphStyle(fontFamily: fontFamily, fontSize: fontSize),
          )
          ..pushStyle(
            ui.TextStyle(
              color: color,
              fontWeight: bold ? FontWeight.w600 : FontWeight.normal,
              fontStyle: italic ? FontStyle.italic : FontStyle.normal,
              fontFamily: fontFamily,
              fontFamilyFallback: _terminalGlyphFallback,
              fontSize: fontSize,
              decoration: decorations.isEmpty
                  ? null
                  : TextDecoration.combine(decorations),
              decorationColor: decorationColor,
              decorationStyle: switch (underline) {
                TerminalScreenUnderline.double => TextDecorationStyle.double,
                TerminalScreenUnderline.curly => TextDecorationStyle.wavy,
                TerminalScreenUnderline.dotted => TextDecorationStyle.dotted,
                TerminalScreenUnderline.dashed => TextDecorationStyle.dashed,
                _ => TextDecorationStyle.solid,
              },
            ),
          )
          ..addText(text);
    final paragraph = builder.build()
      ..layout(const ui.ParagraphConstraints(width: double.infinity));

    if (glyphCache.length > 4096) glyphCache.clear();
    glyphCache[key] = paragraph;
    return paragraph;
  }

  @override
  bool shouldRepaint(covariant _TerminalGridPainter old) {
    return !identical(old.snapshot, snapshot) ||
        old.cellWidth != cellWidth ||
        old.cellHeight != cellHeight ||
        old.selectionStart != selectionStart ||
        old.selectionEnd != selectionEnd ||
        old.focused != focused ||
        old.cursorBlinkOn != cursorBlinkOn ||
        old.bottomShift != bottomShift;
  }
}

/// True when a 1-cell glyph is likely shaped by a fallback (proportional) font
/// rather than the primary monospace -- symbols, arrows, dingbats, box drawing,
/// and punctuation from the General Punctuation block up (codepoint >= U+2000).
/// Such cells render standalone so their advance can't drift their run-mates.
bool _isFallbackSymbol(String text) {
  if (text.isEmpty) return false;
  return text.runes.first >= 0x2000;
}

class _TerminalRowRun {
  _TerminalRowRun.start({
    required this.startCol,
    required String text,
    required this.widthCols,
    required this.color,
    required this.bold,
    required this.italic,
    required this.underline,
    required this.underlineColor,
    required this.strikeout,
  }) : _buffer = StringBuffer(text);

  final int startCol;
  int widthCols;
  final Color color;
  final bool bold;
  final bool italic;
  final TerminalScreenUnderline underline;
  final Color underlineColor;
  final bool strikeout;
  final StringBuffer _buffer;

  String get text => _buffer.toString();

  bool canAppend({
    required TerminalScreenCell cell,
    required Color color,
    required Color underlineColor,
    required int gap,
  }) {
    return gap >= 0 &&
        this.color == color &&
        bold == cell.bold &&
        italic == cell.italic &&
        underline == cell.underline &&
        this.underlineColor == underlineColor &&
        strikeout == cell.strikeout;
  }

  void appendGap(int gap) {
    if (gap <= 0) return;
    _buffer.write(' ' * gap);
    widthCols += gap;
  }

  void appendCell(String text, int span) {
    _buffer.write(text);
    widthCols += span;
  }
}

/// Cursor position and line height reported by the terminal renderer so the
/// page can lift the view above the keyboard to keep the cursor visible.
class TerminalCursorMetrics {
  const TerminalCursorMetrics({
    required this.row,
    required this.col,
    required this.lineHeight,
  });

  final int row;
  final int col;
  final double lineHeight;

  @override
  bool operator ==(Object other) {
    return other is TerminalCursorMetrics &&
        other.row == row &&
        other.col == col &&
        other.lineHeight == lineHeight;
  }

  @override
  int get hashCode => Object.hash(row, col, lineHeight);
}
