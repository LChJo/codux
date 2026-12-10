import 'dart:convert';

import 'package:codux_protocol_ffi/codux_protocol_ffi.dart';

import '../models/remote_models.dart';

enum RemoteTerminalBufferPhase { idle, requesting, receiving, rendering }

enum RemoteTerminalOutputEffectKind {
  loading,
  ack,
  markBufferReceived,
  sessionUpdated,
  requestBaselineResync,
  historyRecoveryFailed,
}

class RemoteTerminalOutputEffect {
  const RemoteTerminalOutputEffect._({
    required this.kind,
    this.sessionId,
    this.outputSeq,
    this.bufferLength,
    this.progress,
    this.phase,
    this.loading = false,
    this.baselineScreenKeyframe,
    this.error,
    this.degraded = false,
    this.screenOnly = false,
  });

  factory RemoteTerminalOutputEffect.fromJson(Map<String, dynamic> json) {
    return RemoteTerminalOutputEffect._(
      kind: _kindFromName('${json['kind'] ?? ''}'),
      sessionId: json['sessionId'] as String?,
      outputSeq: _intOrNull(json['outputSeq']),
      bufferLength: _intOrNull(json['bufferLength']),
      progress: _doubleOrNull(json['progress']),
      phase: _phaseFromName(json['phase'] as String?),
      loading: json['loading'] == true,
      baselineScreenKeyframe: json['baselineScreenKeyframe'] as bool?,
      error: json['error'] as String?,
      degraded: json['degraded'] == true,
      screenOnly: json['screenOnly'] == true,
    );
  }

  final RemoteTerminalOutputEffectKind kind;
  final String? sessionId;
  final int? outputSeq;
  final int? bufferLength;
  final double? progress;
  final RemoteTerminalBufferPhase? phase;
  final bool loading;
  final bool? baselineScreenKeyframe;
  final String? error;

  /// The host refused to prove this baseline. The session keeps an empty
  /// screen plus live output instead of going permanently blank.
  final bool degraded;

  /// The host could not prove the retained history but sent its exact current
  /// screen, which is already installed. Only the history is missing.
  final bool screenOnly;
}

/// Consumer-side terminal output controller. The orchestration state machine
/// and the per-session remote PTY state live in the shared Rust core
/// (`RemoteTerminalOutputRouter`); this is a thin Dart facade over it so the
/// rest of the app keeps the same API.
class RemoteTerminalOutputController {
  RemoteTerminalOutputController({
    int maxBufferChars = 200000,
    // The raw wire cache and the parsed screen history have separate budgets.
    // Repeated TUI repaints must not turn the wire-cache cap into a history
    // limit. Keep this ceiling above the host baseline transfer window.
    int maxCachedChars = 262144,
  }) : _router = RemoteOutputRouter(
         maxBufferChars: maxBufferChars,
         maxCachedChars: maxCachedChars,
       );

  final RemoteOutputRouter _router;

  String? cachedOutput(String sessionId) => _router.content(sessionId);

  // ---- self-drawn terminal render path -------------------------------------
  // The cell grid is owned by the shared Rust core; the self-drawn Flutter
  // terminal reads these instead of feeding ANSI to a native emulator.

  /// Decoded cell-grid snapshot for [sessionId], or null if none yet.
  TerminalScreenSnapshot? screenSnapshot(String sessionId) =>
      _router.screenSnapshot(sessionId);

  /// Monotonic render generation; bumps whenever the screen could change, so
  /// the renderer can skip re-decoding a snapshot that has not mutated.
  int renderGeneration(String sessionId) => _router.renderGeneration(sessionId);

  /// Ask the host router to re-send every image blob for [sessionId]; used
  /// when the viewer dropped its decoded image cache.
  void requestImages(String sessionId) => _router.requestImages(sessionId);

  void resizeScreen(String sessionId, {required int cols, required int rows}) =>
      _router.resizeScreen(sessionId, cols: cols, rows: rows);

  void scrollScreenPixels(
    String sessionId, {
    required double pixels,
    required double cellHeight,
  }) => _router.scrollScreenPixels(
    sessionId,
    pixels: pixels,
    cellHeight: cellHeight,
  );

  void settleScreenPixelScroll(String sessionId) =>
      _router.settleScreenPixelScroll(sessionId);

  bool hasCachedOutput(String sessionId) => _router.hasCachedOutput(sessionId);

  int bufferOffset(String sessionId) => _router.bufferOffset(sessionId);

  /// True when a live output gap was observed for [sessionId] and no baseline
  /// has repaired it yet; such a session must not skip its baseline request.
  bool hasSequenceGap(String sessionId) => _router.hasSequenceGap(sessionId);

  int outputSequence(String sessionId) => _router.outputSequence(sessionId);

  String? activeBufferRequestId(String sessionId) =>
      _router.activeBufferRequestId(sessionId);

  bool hasActiveBufferRequest(String sessionId) =>
      _router.hasActiveBufferRequest(sessionId);

  bool startBufferRequest(
    String sessionId,
    String requestId, {
    bool requireBaseline = false,
    bool resetAssembler = true,
    bool replaceActive = false,
  }) {
    return _router.startBufferRequest(
      sessionId,
      requestId,
      requireBaseline: requireBaseline,
      resetAssembler: resetAssembler,
      replaceActive: replaceActive,
    );
  }

  void bindSession(String sessionId, {required bool requireBaseline}) {
    _router.bindSession(sessionId, requireBaseline: requireBaseline);
  }

  void removeSession(String sessionId) {
    _router.removeSession(sessionId);
  }

  /// Bound live remote pty sessions so worker threads from previously visited
  /// projects do not accumulate. Returns the evicted session ids.
  List<String> evictInactiveSessions(
    String activeSessionId, {
    int maxSessions = 8,
  }) {
    final evicted = _router.evictInactive(
      activeSessionId,
      maxSessions: maxSessions,
    );
    return evicted;
  }

  void resetTransient() {
    _router.resetTransient();
  }

  void resetSessionTransient(String sessionId, {bool resetSequence = false}) {
    _router.resetSessionTransient(sessionId, resetSequence: resetSequence);
  }

  void resetAll() {
    _router.resetAll();
  }

  void dispose() {
    _router.dispose();
  }

  List<RemoteTerminalOutputEffect> accept(
    RelayEnvelope message, {
    required String? activeSessionId,
  }) {
    // Prefer the raw wire JSON when present: the router re-parses the envelope
    // anyway, so re-serializing `toJson()` (which copies a up-to-16 KB payload)
    // on the UI isolate per output frame is pure waste. `rawJson` is only set on
    // the receive path; fall back for any in-app envelope.
    final effects = _router.accept(
      message.rawJson ?? jsonEncode(message.toJson()),
      activeSessionId,
    );
    return effects
        .map(
          (effect) => RemoteTerminalOutputEffect.fromJson(
            Map<String, dynamic>.from(effect as Map),
          ),
        )
        .toList();
  }
}

RemoteTerminalOutputEffectKind _kindFromName(String name) {
  switch (name) {
    case 'loading':
      return RemoteTerminalOutputEffectKind.loading;
    case 'ack':
      return RemoteTerminalOutputEffectKind.ack;
    case 'markBufferReceived':
      return RemoteTerminalOutputEffectKind.markBufferReceived;
    case 'sessionUpdated':
      return RemoteTerminalOutputEffectKind.sessionUpdated;
    case 'historyRecoveryFailed':
      return RemoteTerminalOutputEffectKind.historyRecoveryFailed;
    case 'requestBaselineResync':
      return RemoteTerminalOutputEffectKind.requestBaselineResync;
    default:
      return RemoteTerminalOutputEffectKind.ack;
  }
}

RemoteTerminalBufferPhase? _phaseFromName(String? name) {
  switch (name) {
    case 'idle':
      return RemoteTerminalBufferPhase.idle;
    case 'requesting':
      return RemoteTerminalBufferPhase.requesting;
    case 'receiving':
      return RemoteTerminalBufferPhase.receiving;
    case 'rendering':
      return RemoteTerminalBufferPhase.rendering;
    default:
      return null;
  }
}

int? _intOrNull(Object? value) {
  if (value is int) return value;
  if (value is num) return value.toInt();
  return int.tryParse('${value ?? ''}');
}

double? _doubleOrNull(Object? value) {
  if (value is double) return value;
  if (value is num) return value.toDouble();
  return double.tryParse('${value ?? ''}');
}
