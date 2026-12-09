import 'package:codux_protocol_ffi/codux_protocol_ffi.dart';
import 'package:flutter_test/flutter_test.dart';

void main() {
  test('a placement carries the kitty source rectangle and display fit', () {
    final placement = TerminalScreenImagePlacement.fromJson(const {
      'id': 4294967297,
      'row': 2,
      'col': 4,
      'rows': 3,
      'cols': 8,
      'format': 'encoded',
      'pixelWidth': 640,
      'pixelHeight': 480,
      'sourceX': 16,
      'sourceY': 8,
      'sourceWidth': 320,
      'sourceHeight': 240,
      'offsetX': 2,
      'offsetY': 3,
      'zIndex': -1,
      'fit': 'scale',
    });

    expect(placement.id, 4294967297);
    expect((placement.sourceX, placement.sourceY), (16, 8));
    expect((placement.sourceWidth, placement.sourceHeight), (320, 240));
    expect((placement.offsetX, placement.offsetY), (2, 3));
    expect(placement.fit, 'scale');
  });

  test('a placement from a host without the fields stays whole-image', () {
    final placement = TerminalScreenImagePlacement.fromJson(const {
      'id': 7,
      'row': 0,
      'col': 0,
      'rows': 1,
      'cols': 1,
    });

    expect(placement.sourceX, 0);
    expect(placement.sourceY, 0);
    expect(placement.sourceWidth, 0);
    expect(placement.sourceHeight, 0);
    expect(placement.fit, 'contain');
  });
}
