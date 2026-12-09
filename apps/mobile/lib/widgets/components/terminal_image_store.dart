import 'dart:async';
import 'dart:convert';
import 'dart:ui' as ui;

import 'package:codux_protocol_ffi/codux_protocol_ffi.dart';
import 'package:flutter/foundation.dart';

/// Decoded images for the self-drawn terminal, keyed by the engine image id.
///
/// Bytes arrive once per image in `imageBlobs`; decoding is asynchronous, so a
/// placement whose bytes are missing, oversized or undecodable paints a
/// placeholder instead of failing the frame.
class TerminalImageStore {
  final Map<int, ui.Image> _decoded = <int, ui.Image>{};
  final Map<int, int> _ingested = <int, int>{};
  final Set<int> _pending = <int>{};
  final Set<int> _undecodable = <int>{};
  final Set<int> _requested = <int>{};
  final Set<int> _resendRequested = <int>{};

  /// Bumps whenever a decode finishes, so the painter repaints.
  final ValueNotifier<int> revision = ValueNotifier<int>(0);

  ui.Image? imageFor(int id) => _decoded[id];

  /// Ids whose bytes never arrived; the caller asks the router once per id.
  Set<int> takeResendRequests() {
    if (_resendRequested.isEmpty) return const <int>{};
    final pending = Set<int>.from(_resendRequested);
    _resendRequested.clear();
    return pending;
  }

  void ingest(TerminalScreenSnapshot? snapshot) {
    if (snapshot == null) return;
    for (final blob in snapshot.imageBlobs) {
      final fingerprint = _fingerprint(blob);
      _requested.remove(blob.id);
      if (_ingested[blob.id] == fingerprint) continue;
      _ingested[blob.id] = fingerprint;
      unawaited(_decode(blob));
    }

    // Forget images the screen no longer holds.
    final live = <int>{for (final image in snapshot.images) image.id};
    _decoded.removeWhere((id, image) {
      if (live.contains(id)) return false;
      image.dispose();
      return true;
    });
    _ingested.removeWhere((id, _) => !live.contains(id));
    _undecodable.removeWhere((id) => !live.contains(id));
    _requested.removeWhere((id) => !live.contains(id));
    _resendRequested.removeWhere((id) => !live.contains(id));

    for (final image in snapshot.images) {
      if (_decoded.containsKey(image.id) ||
          _pending.contains(image.id) ||
          _ingested.containsKey(image.id) ||
          _undecodable.contains(image.id) ||
          _requested.contains(image.id)) {
        continue;
      }
      // A placement without bytes: ask once per image, so a host that never
      // sends it (too large, over budget) cannot become a request loop.
      _requested.add(image.id);
      _resendRequested.add(image.id);
    }
  }

  Future<void> _decode(TerminalScreenImageBlob blob) async {
    _pending.add(blob.id);
    try {
      final bytes = base64Decode(blob.data);
      final ui.Image image;
      if (blob.format == 'encoded') {
        final codec = await ui.instantiateImageCodec(bytes);
        image = (await codec.getNextFrame()).image;
      } else {
        final pixels = blob.format == 'rgb'
            ? _expandRgb(bytes, blob.pixelWidth * blob.pixelHeight)
            : bytes;
        final completer = Completer<ui.Image>();
        ui.decodeImageFromPixels(
          pixels,
          blob.pixelWidth,
          blob.pixelHeight,
          ui.PixelFormat.rgba8888,
          completer.complete,
        );
        image = await completer.future;
      }
      _decoded[blob.id]?.dispose();
      _decoded[blob.id] = image;
      revision.value++;
    } catch (_) {
      // Undecodable bytes stay a placeholder; nothing throws into the frame.
      _undecodable.add(blob.id);
    } finally {
      _pending.remove(blob.id);
    }
  }

  static Uint8List _expandRgb(Uint8List rgb, int pixels) {
    final rgba = Uint8List(pixels * 4);
    for (var index = 0; index < pixels; index++) {
      final source = index * 3;
      final target = index * 4;
      rgba[target] = rgb[source];
      rgba[target + 1] = rgb[source + 1];
      rgba[target + 2] = rgb[source + 2];
      rgba[target + 3] = 255;
    }
    return rgba;
  }

  static int _fingerprint(TerminalScreenImageBlob blob) {
    final head = blob.data.length <= 64 ? blob.data : blob.data.substring(0, 64);
    return Object.hash(
      blob.data.length,
      blob.pixelWidth,
      blob.pixelHeight,
      head,
    );
  }

  void dispose() {
    for (final image in _decoded.values) {
      image.dispose();
    }
    _decoded.clear();
    revision.dispose();
  }
}
