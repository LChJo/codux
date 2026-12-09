import 'package:codux_flutter/widgets/components/terminal_image_store.dart';
import 'package:codux_protocol_ffi/codux_protocol_ffi.dart';
import 'package:flutter_test/flutter_test.dart';

const _placement = TerminalScreenImagePlacement(
  id: 7,
  row: 0,
  col: 0,
  rows: 1,
  cols: 1,
  fit: 'pixel',
);

TerminalScreenSnapshot _snapshot({
  List<TerminalScreenImagePlacement> images = const [],
  List<TerminalScreenImageBlob> blobs = const [],
}) {
  return TerminalScreenSnapshot(
    data: '',
    cols: 20,
    rows: 6,
    totalLines: 6,
    displayOffset: 0,
    scrollPixelOffset: 0,
    applicationCursor: false,
    cells: const [],
    cursor: TerminalScreenCursor.fromJson(const {}),
    images: images,
    imageBlobs: blobs,
  );
}

void main() {
  test('a placement without bytes asks for a resend once', () {
    final store = TerminalImageStore();
    addTearDown(store.dispose);

    store.ingest(_snapshot(images: const [_placement]));
    expect(store.takeResendRequests(), {7});
    // Asking again must not loop while the bytes are still missing.
    store.ingest(_snapshot(images: const [_placement]));
    expect(store.takeResendRequests(), isEmpty);
    expect(store.imageFor(7), isNull);
  });

  test('undecodable bytes stay a placeholder and never resend-loop', () async {
    final store = TerminalImageStore();
    addTearDown(store.dispose);

    store.ingest(
      _snapshot(
        images: const [_placement],
        blobs: const [
          TerminalScreenImageBlob(
            id: 7,
            format: 'rgba',
            pixelWidth: 1,
            pixelHeight: 1,
            data: 'not base64 at all !!',
          ),
        ],
      ),
    );
    await Future<void>.delayed(Duration.zero);

    expect(store.imageFor(7), isNull);
    expect(store.takeResendRequests(), isEmpty);
  });

  test('raw rgba bytes decode into a paintable image', () async {
    final store = TerminalImageStore();
    addTearDown(store.dispose);

    // 1x1 opaque red, RGBA.
    store.ingest(
      _snapshot(
        images: const [_placement],
        blobs: const [
          TerminalScreenImageBlob(
            id: 7,
            format: 'rgba',
            pixelWidth: 1,
            pixelHeight: 1,
            data: '/wAA/w==',
          ),
        ],
      ),
    );
    await Future<void>.delayed(const Duration(milliseconds: 50));

    expect(store.imageFor(7), isNotNull);
    expect(store.takeResendRequests(), isEmpty);
  });

  test('images the screen no longer holds are forgotten', () async {
    final store = TerminalImageStore();
    addTearDown(store.dispose);

    store.ingest(
      _snapshot(
        images: const [_placement],
        blobs: const [
          TerminalScreenImageBlob(
            id: 7,
            format: 'rgba',
            pixelWidth: 1,
            pixelHeight: 1,
            data: '/wAA/w==',
          ),
        ],
      ),
    );
    await Future<void>.delayed(const Duration(milliseconds: 50));
    expect(store.imageFor(7), isNotNull);

    store.ingest(_snapshot());
    expect(store.imageFor(7), isNull);
  });
}
