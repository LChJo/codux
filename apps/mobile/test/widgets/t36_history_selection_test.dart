import 'dart:convert';
import 'dart:io';
import 'dart:ui' as ui;

import 'package:codux_flutter/models/remote_models.dart';
import 'package:codux_flutter/services/remote_terminal_output_controller.dart';
import 'package:codux_flutter/widgets/components/self_drawn_terminal_view.dart';
import 'package:flutter/foundation.dart' show debugPrintSynchronously;
import 'package:flutter/material.dart';
import 'package:flutter_test/flutter_test.dart';

const session = 't36-real-host-63d47';

List<RemoteTerminalOutputEffect> feed(
  RemoteTerminalOutputController controller,
  String name,
) => [
  for (final entry
      in jsonDecode(
            File(
              'test/fixtures/t36_selection/$name-envelopes.json',
            ).readAsStringSync(),
          )
          as List)
    ...controller.accept(
      RelayEnvelope.fromJson(Map<String, dynamic>.from(entry as Map)),
      activeSessionId: session,
    ),
];

void begin(RemoteTerminalOutputController controller, String request) {
  controller.bindSession(session, requireBaseline: true);
  controller.startBufferRequest(
    session,
    request,
    requireBaseline: true,
    replaceActive: true,
  );
}

class _View {
  final controller = RemoteTerminalOutputController();
  final signal = ValueNotifier<int>(0);
  String? selected;
  late double width;

  Widget build(String? id) => MaterialApp(
    home: Scaffold(
      body: Align(
        alignment: Alignment.topLeft,
        child: SizedBox(
          width: width,
          height: 24.5 * 18.2,
          child: SelfDrawnTerminalView(
            sessionId: id,
            controller: controller,
            repaintSignal: signal,
            fontSize: 14,
            onSelectionChanged: (text) => selected = text,
          ),
        ),
      ),
    ),
  );

  Future<void> mount(WidgetTester tester) async {
    addTearDown(controller.dispose);
    addTearDown(signal.dispose);
    begin(controller, 'seed-request');
    expect(
      feed(controller, 'seed').where(
        (e) => e.kind == RemoteTerminalOutputEffectKind.markBufferReceived,
      ),
      hasLength(1),
    );
    controller.scrollScreenPixels(session, pixels: 120, cellHeight: 10);
    controller.settleScreenPixelScroll(session);
    final paragraph =
        (ui.ParagraphBuilder(
            ui.ParagraphStyle(fontFamily: 'monospace', fontSize: 14),
          )..addText('M')).build()
          ..layout(const ui.ParagraphConstraints(width: double.infinity));
    width = paragraph.maxIntrinsicWidth * 80.5;
    await tester.binding.setSurfaceSize(Size(width + 20, 600));
    addTearDown(() => tester.binding.setSurfaceSize(null));
    await tester.pumpWidget(build(session));
    await tester.pump();
    await tester.pump();
    expect(controller.screenSnapshot(session)!.displayOffset, 12);
  }

  Future<TestGesture> select(WidgetTester tester) async {
    final origin = tester.getTopLeft(find.byType(SelfDrawnTerminalView));
    final gesture = await tester.startGesture(origin + const Offset(6, 80));
    await tester.pump(const Duration(milliseconds: 600));
    await gesture.moveBy(const Offset(180, 0));
    await tester.pump();
    return gesture;
  }

  Future<void> refresh(WidgetTester tester) async {
    signal.value++;
    await tester.pump();
  }

  // Observe the actual highlight passed to the terminal painter, not a
  // separately calculated selection coordinate.
  ({int row, int col})? highlight(WidgetTester tester, {bool end = false}) {
    final painter = tester
        .widgetList<CustomPaint>(
          find.descendant(
            of: find.byType(SelfDrawnTerminalView),
            matching: find.byType(CustomPaint),
          ),
        )
        .map((paint) => paint.painter)
        .firstWhere(
          (painter) => painter.runtimeType.toString() == '_TerminalGridPainter',
        );
    final dynamic grid = painter;
    return end ? grid.selectionEnd : grid.selectionStart;
  }

  void expectRow(WidgetTester tester, int row) {
    expect(highlight(tester)?.row, row);
    expect(highlight(tester, end: true)?.row, row);
  }

  void scroll(int rows) {
    controller.scrollScreenPixels(session, pixels: rows * 10.0, cellHeight: 10);
    controller.settleScreenPixelScroll(session);
  }
}

void main() {
  testWidgets('verified recovery preserves selection highlight and copy', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    final gesture = await view.select(tester);
    view.expectRow(tester, 4);
    final before = view.controller.screenSnapshot(session)!;
    begin(view.controller, 't36-request-initial');
    final effects = feed(view.controller, 'baseline');
    expect(
      effects.where(
        (e) => e.kind == RemoteTerminalOutputEffectKind.markBufferReceived,
      ),
      hasLength(1),
    );
    expect(
      effects.where((e) => e.kind == RemoteTerminalOutputEffectKind.ack),
      hasLength(1),
    );
    await view.refresh(tester);
    final after = view.controller.screenSnapshot(session)!;
    debugPrintSynchronously(
      'recovery offset ${before.displayOffset}->${after.displayOffset} '
      'lines ${before.totalLines}->${after.totalLines} '
      'highlight ${view.highlight(tester)}',
    );
    expect(after.displayOffset, 23);
    expect(after.data, before.data);
    // Release the real selection gesture after the install: the callback is
    // the text consumed by Home's copy action, backed by the selection cache.
    await gesture.up();
    await tester.pump();
    debugPrintSynchronously('recovery copy: ${view.selected}');
    expect(view.selected, 'T36-ROW-020');
    view.expectRow(tester, 4);
    expect(tester.takeException(), isNull);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('ordinary scroll and live growth retain the selected history', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    final gesture = await view.select(tester);
    await gesture.up();
    await tester.pump();
    expect(view.selected, 'T36-ROW-020');
    view.scroll(3);
    await view.refresh(tester);
    view.expectRow(tester, 7);
    view.scroll(-3);
    await view.refresh(tester);
    view.expectRow(tester, 4);

    begin(view.controller, 't36-request-initial');
    feed(view.controller, 'baseline');
    await view.refresh(tester);
    feed(view.controller, 'live');
    await view.refresh(tester);
    expect(view.controller.screenSnapshot(session)!.displayOffset, 24);
    view.expectRow(tester, 4);
    expect(view.selected, 'T36-ROW-020');
    debugPrintSynchronously(
      'scroll rows 4->7->4; live offset 24, row 4, copy ${view.selected}',
    );
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets(
    'coalesced baseline and live preserve offscreen cached selection',
    (tester) async {
      final view = _View();
      await view.mount(tester);
      final gesture = await view.select(tester);
      view.scroll(-12);
      await view.refresh(tester);
      view.expectRow(tester, -8);
      begin(view.controller, 't36-request-initial');
      expect(feed(view.controller, 'live'), isEmpty);
      feed(view.controller, 'baseline');
      await view.refresh(tester);
      expect(view.controller.screenSnapshot(session)!.displayOffset, 0);
      view.expectRow(tester, -20);
      await gesture.up();
      await tester.pump();
      expect(view.selected, 'T36-ROW-020');
      debugPrintSynchronously(
        'offscreen cache row -8->-20, copy ${view.selected}',
      );
      await tester.pumpWidget(const SizedBox.shrink());
    },
  );

  for (final cancelled in [false, true]) {
    testWidgets(
      'refusal or cancellation keeps selection (cancelled=$cancelled)',
      (tester) async {
        final view = _View();
        await view.mount(tester);
        final gesture = await view.select(tester);
        final before = view.controller.screenSnapshot(session)!;
        final cache = view.controller.cachedOutput(session);
        begin(
          view.controller,
          cancelled ? 'cancelled-new-request' : 't36-request-resized',
        );
        final effects = feed(
          view.controller,
          cancelled ? 'baseline' : 'resized',
        );
        // A refused baseline is never installed as proven history. The host is
        // still acknowledged so it stops retransmitting the refused window.
        expect(
          effects.where(
            (e) => e.kind == RemoteTerminalOutputEffectKind.markBufferReceived,
          ),
          isEmpty,
        );
        if (!cancelled) {
          expect(
            effects.any(
              (e) =>
                  e.kind ==
                  RemoteTerminalOutputEffectKind.historyRecoveryFailed,
            ),
            isTrue,
          );
        }
        await view.refresh(tester);
        final after = view.controller.screenSnapshot(session)!;
        expect(after.displayOffset, 12);
        expect(after.data, before.data);
        expect(view.controller.cachedOutput(session), cache);
        view.expectRow(tester, 4);
        await gesture.up();
        await tester.pump();
        expect(view.selected, 'T36-ROW-020');
        debugPrintSynchronously(
          'cancelled=$cancelled offset 12, row 4, copy ${view.selected}, effects ${effects.map((e) => e.kind.name).toList()}',
        );
        await tester.pumpWidget(const SizedBox.shrink());
      },
    );
  }

  testWidgets('session switch clears highlight and copy source', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    final gesture = await view.select(tester);
    await gesture.up();
    await tester.pump();
    expect(view.selected, 'T36-ROW-020');
    await tester.pumpWidget(view.build('other-session'));
    await tester.pump();
    expect(view.highlight(tester), isNull);
    expect(view.selected, isNull);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('same-session replacement clears highlight and copy source', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    final gesture = await view.select(tester);
    await gesture.up();
    await tester.pump();
    expect(view.selected, 'T36-ROW-020');
    view.controller.removeSession(session);
    begin(view.controller, 'seed-request');
    feed(view.controller, 'seed');
    view.scroll(12);
    await view.refresh(tester);
    expect(view.highlight(tester), isNull);
    expect(view.selected, isNull);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('live clear followed by growth is not continuous history', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    final gesture = await view.select(tester);
    await gesture.up();
    await tester.pump();
    expect(view.selected, 'T36-ROW-020');
    final data = '\x1bc${List.generate(70, (i) => 'NEW-$i\r\n').join()}';
    view.controller.accept(
      RelayEnvelope(
        type: 'terminal.output',
        sessionId: session,
        payload: {'data': data, 'outputSeq': 1, 'bufferEnd': 699 + data.length},
      ),
      activeSessionId: session,
    );
    await view.refresh(tester);
    expect(
      view.controller.screenSnapshot(session)!.totalLines,
      greaterThan(52),
    );
    expect(view.highlight(tester), isNull);
    expect(view.selected, isNull);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('proven history does not claim the old live viewport', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    view.scroll(-12);
    await view.refresh(tester);
    final gesture = await view.select(tester);
    await gesture.up();
    await tester.pump();
    expect(view.selected, 'T36-ROW-032');
    begin(view.controller, 't36-request-initial');
    expect(
      feed(view.controller, 'baseline').where(
        (e) => e.kind == RemoteTerminalOutputEffectKind.markBufferReceived,
      ),
      hasLength(1),
    );
    await view.refresh(tester);
    expect(view.highlight(tester), isNull);
    expect(view.selected, isNull);
    await tester.pumpWidget(const SizedBox.shrink());
  });

  testWidgets('at the history cap live growth cannot retarget a selection', (
    tester,
  ) async {
    final view = _View();
    await view.mount(tester);
    final data = List.generate(2100, (i) => 'CAP-$i\r\n').join();
    var end = 699 + data.length;
    view.controller.accept(
      RelayEnvelope(
        type: 'terminal.output',
        sessionId: session,
        payload: {'data': data, 'outputSeq': 1, 'bufferEnd': end},
      ),
      activeSessionId: session,
    );
    view.scroll(3000);
    await view.refresh(tester);
    expect(view.controller.screenSnapshot(session)!.totalLines, 2024);
    final gesture = await view.select(tester);
    await gesture.up();
    await tester.pump();
    expect(view.selected, startsWith('CAP-'));
    const next = 'LAST\r\n';
    end += next.length;
    view.controller.accept(
      RelayEnvelope(
        type: 'terminal.output',
        sessionId: session,
        payload: {'data': next, 'outputSeq': 2, 'bufferEnd': end},
      ),
      activeSessionId: session,
    );
    await view.refresh(tester);
    expect(view.controller.screenSnapshot(session)!.totalLines, 2024);
    expect(view.highlight(tester), isNull);
    expect(view.selected, isNull);
    await tester.pumpWidget(const SizedBox.shrink());
  });
}
