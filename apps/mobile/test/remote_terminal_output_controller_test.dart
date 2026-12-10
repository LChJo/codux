import 'package:codux_flutter/models/remote_models.dart';
import 'package:codux_flutter/services/remote_terminal_output_controller.dart';
import 'package:flutter_test/flutter_test.dart';

const _session = 'session-1';
const _request = 'request-1';
const _activeUpdate = [
  RemoteTerminalOutputEffectKind.loading,
  RemoteTerminalOutputEffectKind.sessionUpdated,
  RemoteTerminalOutputEffectKind.markBufferReceived,
  RemoteTerminalOutputEffectKind.ack,
];
const _ack = [RemoteTerminalOutputEffectKind.ack];

void main() {
  test('truncated baseline rejects the retained terminal window', () {
    final c = _controller();
    _start(c);
    _reject(c, _legacy('abcd', length: 8, truncated: true));
  });

  test('retained tail history with non-zero offset is rejected', () {
    final c = _controller();
    _start(c);
    _reject(c, _legacy('tail', offset: 96, length: 104, truncated: true));
  });

  test(
    'historical offset after rejected retained window is ignored without ack',
    () {
      final c = _controller();
      _start(c);
      _reject(c, _legacy('abcd', length: 8, truncated: true));
      expect(_accept(c, _legacy('gh', offset: 6, length: 8)), isEmpty);
      expect(c.cachedOutput(_session), isNull);
      expect(c.bufferOffset(_session), 0);
      expect(c.hasActiveBufferRequest(_session), isFalse);
    },
  );

  test('historical offset does not restart rejected history restore', () {
    final c = _controller(maxBufferChars: 65536);
    _start(c);
    _reject(c, _legacy('a' * 65536, length: 150000, truncated: true, seq: 951));
    expect(
      _accept(
        c,
        _legacy(
          'b' * 65536,
          offset: 65536,
          length: 150000,
          truncated: true,
          seq: 951,
        ),
      ),
      isEmpty,
    );
    expect(c.cachedOutput(_session), isNull);
    expect(c.bufferOffset(_session), 0);
    expect(c.hasActiveBufferRequest(_session), isFalse);
  });

  test('future baseline offset is ignored without a fresh restore loop', () {
    final c = _controller();
    _start(c);
    _reject(c, _legacy('abcd', length: 12, truncated: true));
    expect(_accept(c, _legacy('future', offset: 8, length: 12)), isEmpty);
    expect(c.cachedOutput(_session), isNull);
    expect(c.hasActiveBufferRequest(_session), isFalse);
  });

  test('live output is held without ack until proven baseline is restored', () {
    final c = _controller();
    _start(c);
    expect(_accept(c, _live('new', 11, end: 7)), isEmpty);
    expect(c.cachedOutput(_session), isNull);
    final result = _accept(
      c,
      provenHistory(_session, _request, 'old-', seq: 10),
    );
    expect(_kinds(result), [
      ..._activeUpdate,
      RemoteTerminalOutputEffectKind.loading,
      RemoteTerminalOutputEffectKind.sessionUpdated,
      RemoteTerminalOutputEffectKind.ack,
    ]);
    expect(c.cachedOutput(_session), 'old-new');
    expect(c.bufferOffset(_session), 7);
  });

  test('held live is discarded when the baseline is truncated', () {
    final c = _controller();
    _start(c);
    expect(_accept(c, _live('new', 11, end: 7)), isEmpty);
    _reject(c, _legacy('old-', length: 8, truncated: true));
    expect(_accept(c, _live('new', 11, end: 7)), isEmpty);
    expect(c.cachedOutput(_session), isNull);
  });

  test('tail baseline does not replay live output it already covers', () {
    final c = _controller();
    _start(c);
    expect(_accept(c, _live('overlap', 11, end: 12)), isEmpty);
    _success(c, provenHistory(_session, _request, '12345overlap', seq: 11));
    expect(c.cachedOutput(_session), '12345overlap');
  });

  test('live sequence gaps render but request a baseline resync', () {
    final c = _controller();
    c.bindSession(_session, requireBaseline: false);
    _accept(c, _live('one', 1));
    expect(c.hasSequenceGap(_session), isFalse);
    expect(_kinds(_accept(c, _live('three', 3))), [
      RemoteTerminalOutputEffectKind.requestBaselineResync,
      RemoteTerminalOutputEffectKind.loading,
      RemoteTerminalOutputEffectKind.sessionUpdated,
      RemoteTerminalOutputEffectKind.ack,
    ]);
    expect(c.cachedOutput(_session), 'onethree');
    expect(c.hasSequenceGap(_session), isTrue);
    expect(
      _kinds(_accept(c, _live('six', 6))),
      isNot(contains(RemoteTerminalOutputEffectKind.requestBaselineResync)),
    );
    _start(c, request: 'request-resync');
    _success(
      c,
      provenHistory(_session, 'request-resync', 'onethreesix', seq: 6),
    );
    expect(c.hasSequenceGap(_session), isFalse);
  });

  test('stale request id baseline cannot replace current terminal state', () {
    final c = _controller();
    _start(c, request: 'request-new');
    expect(_accept(c, provenHistory(_session, 'request-old', 'old')), isEmpty);
    expect(c.cachedOutput(_session), isNull);
    expect(c.activeBufferRequestId(_session), 'request-new');
    _success(c, provenHistory(_session, 'request-new', 'new'));
    expect(c.cachedOutput(_session), 'new');
  });

  test('completed restore request allows a later explicit restore', () {
    final c = _controller();
    _start(c);
    _reject(c, _legacy('old-', length: 8, truncated: true));
    _start(c, request: 'complete');
    _success(c, provenHistory(_session, 'complete', 'old-'));
    expect(c.activeBufferRequestId(_session), isNull);
    _start(c, request: 'request-2');
    expect(c.activeBufferRequestId(_session), 'request-2');
    _success(c, provenHistory(_session, 'request-2', 'next', seq: 11));
    expect(c.cachedOutput(_session), 'next');
  });

  test(
    'empty unproved active baseline ends recovery without clearing replay',
    () {
      final c = _controller();
      _start(c, request: 'request-empty');
      _reject(c, _legacy('', length: 0, request: 'request-empty'));
      expect(c.cachedOutput(_session), isNull);
    },
  );

  test('empty refresh baseline preserves cached content', () {
    final c = _controller();
    _seed(c, 'history', screen: '\u001b[Hscreen');
    _start(c, request: 'refresh-empty');
    _reject(c, _legacy('', length: 0, request: 'refresh-empty'));
    expect(c.cachedOutput(_session), 'history');
  });

  test(
    'full buffer request with non-zero recent history offset preserves cache',
    () {
      final c = _controller();
      c.bindSession(_session, requireBaseline: false);
      _accept(c, _live('stale', 1));
      _start(c);
      _reject(c, _legacy('tail', offset: 96, length: 100));
      expect(c.cachedOutput(_session), 'stale');
    },
  );

  test(
    'tail history window with missing prefix rejects without requesting pages',
    () {
      final c = _controller();
      _start(c);
      _reject(c, _legacy('tail', offset: 96, length: 100, previous: true));
      expect(c.cachedOutput(_session), isNull);
    },
  );

  test(
    'tail history window cannot realign live output after a gap without proof',
    () {
      final c = _controller();
      c.bindSession(_session, requireBaseline: false);
      _accept(c, _live('one', 1));
      expect(
        _kinds(_accept(c, _live('gap', 10))),
        contains(RemoteTerminalOutputEffectKind.requestBaselineResync),
      );
      _start(c);
      _reject(c, _legacy('tail', offset: 96, length: 100, previous: true));
      expect(_accept(c, _live('next', 11, end: 104)), isEmpty);
      expect(c.cachedOutput(_session), 'onegap');
    },
  );

  test(
    'complete tail history window replaces visible history without paging',
    () {
      final c = _controller();
      _start(c);
      _reject(c, _legacy('ready', length: 12));
      _start(c, request: 'complete');
      _success(c, provenHistory(_session, 'complete', 'ready'));
      expect(c.cachedOutput(_session), 'ready');
    },
  );

  test(
    'terminal buffer uses screen baseline for visible screen while retaining raw history',
    () {
      final c = _controller();
      _start(c);
      final result = _success(
        c,
        provenHistory(
          _session,
          _request,
          'raw tail fragment',
          screen: '\u001b[2J\u001b[Hvisible tui',
        ),
      );
      expect(
        result
            .singleWhere(
              (e) =>
                  e.kind == RemoteTerminalOutputEffectKind.markBufferReceived,
            )
            .baselineScreenKeyframe,
        isTrue,
      );
      expect(c.cachedOutput(_session), 'raw tail fragment');
      expect(c.screenSnapshot(_session)!.data, contains('visible tui'));
    },
  );

  test('live output with screen keyframe waits for proven baseline', () {
    final c = _controller();
    _start(c);
    expect(
      _accept(
        c,
        _live(
          'partial live raw',
          11,
          end: 16,
          screen: '\u001b[2J\u001b[Hrestored tui',
        ),
      ),
      isEmpty,
    );
    expect(c.cachedOutput(_session), isNull);
    expect(c.activeBufferRequestId(_session), _request);
    _success(
      c,
      provenHistory(
        _session,
        _request,
        'partial live raw',
        seq: 11,
        screen: '\u001b[2J\u001b[Hrestored tui',
        end: 16,
      ),
    );
    expect(c.cachedOutput(_session), 'partial live raw');
    expect(c.screenSnapshot(_session)!.data, contains('restored tui'));
  });

  test(
    'live screen keyframe cannot complete pending baseline; stale buffer ignored',
    () {
      final c = _controller();
      _start(c);
      expect(
        _accept(
          c,
          _live(
            'partial live raw',
            11,
            end: 16,
            screen: '\u001b[2J\u001b[Hrestored tui',
          ),
        ),
        isEmpty,
      );
      expect(
        _accept(c, provenHistory(_session, 'stale-restore', 'old screen')),
        isEmpty,
      );
      expect(c.cachedOutput(_session), isNull);
      expect(c.activeBufferRequestId(_session), _request);
      _success(
        c,
        provenHistory(_session, _request, 'partial live raw', seq: 11, end: 16),
      );
      expect(c.cachedOutput(_session), 'partial live raw');
    },
  );

  test(
    'tail history window with previous history does not hydrate on ui mount',
    () {
      final c = _controller();
      _start(c);
      _reject(c, _legacy('ready', length: 12, previous: true));
      expect(c.cachedOutput(_session), isNull);
    },
  );

  test('tail history window cannot regress retained history watermark', () {
    final c = _controller();
    _seed(c, 'history-ready', end: 13);
    _start(c, request: 'tail-1');
    _reject(c, provenHistory(_session, 'tail-1', 'now', seq: 11, end: 3));
    expect(c.cachedOutput(_session), 'history-ready');
    expect(c.bufferOffset(_session), 13);
  });

  test('inactive live output updates cache without rendering to ui', () {
    final c = _controller();
    expect(
      _kinds(_accept(c, _live('background', 1, session: 'session-2'))),
      _ack,
    );
    expect(c.cachedOutput('session-2'), 'background');
    expect(c.cachedOutput(_session), isNull);
  });

  test(
    'inactive complete tail history window updates cache without rendering to ui',
    () {
      final c = _controller();
      _start(c, session: 'session-2');
      expect(
        _kinds(_accept(c, provenHistory('session-2', _request, 'background'))),
        _ack,
      );
      expect(c.cachedOutput('session-2'), 'background');
      expect(c.hasActiveBufferRequest('session-2'), isFalse);
    },
  );

  test('many inactive project sessions hydrate cache without ui rendering', () {
    final c = _controller();
    _start(c, session: 'session-b');
    expect(
      _kinds(_accept(c, provenHistory('session-b', _request, 'project-b'))),
      _ack,
    );
    expect(
      _kinds(_accept(c, _live('project-c', 1, session: 'session-c'))),
      _ack,
    );
    expect(c.cachedOutput('session-b'), 'project-b');
    expect(c.cachedOutput('session-c'), 'project-c');
  });

  test(
    'fast project switching keeps proved sessions hydrated and rejects truncated peers',
    () {
      final c = _controller();
      for (final session in ['session-a', 'session-b', 'session-c']) {
        _start(c, session: session);
      }
      _reject(
        c,
        _legacy('a-hist--', length: 12, truncated: true, session: 'session-a'),
        active: 'session-a',
      );
      _reject(
        c,
        _legacy('b-hist--', length: 12, truncated: true, session: 'session-b'),
        active: 'session-a',
      );
      expect(
        _kinds(
          _accept(
            c,
            provenHistory('session-c', _request, 'c-hist-', seq: 30),
            active: 'session-b',
          ),
        ),
        _ack,
      );
      expect(
        _kinds(
          _accept(
            c,
            _live('c-live', 31, end: 13, session: 'session-c'),
            active: 'session-b',
          ),
        ),
        _ack,
      );
      for (final session in ['session-b', 'session-a']) {
        expect(
          _accept(
            c,
            _legacy('done', offset: 8, length: 12, session: session),
            active: 'session-c',
          ),
          isEmpty,
        );
        expect(c.cachedOutput(session), isNull);
        expect(c.bufferOffset(session), 0);
        _start(c, session: session, request: 'retry');
        expect(
          _kinds(
            _accept(
              c,
              provenHistory(session, 'retry', '$session-done'),
              active: 'session-c',
            ),
          ),
          _ack,
        );
        expect(c.cachedOutput(session), '$session-done');
      }
      expect(c.cachedOutput('session-c'), 'c-hist-c-live');
    },
  );

  test(
    'incremental buffer at offset zero cannot append unproved history to cache',
    () {
      final c = _controller();
      _seed(c, 'old');
      expect(
        c.startBufferRequest(_session, 'resume-1', resetAssembler: false),
        isTrue,
      );
      _reject(c, _legacy('new', length: 6, request: 'resume-1', seq: 11));
      expect(c.cachedOutput(_session), 'old');
    },
  );

  test('duplicate baseline is ignored without replaying cached session', () {
    final c = _controller();
    _seed(c, 'cached');
    _reject(
      c,
      _legacy(
        'old-prefix',
        length: 400000,
        truncated: true,
        seq: 697,
        request: null,
      ),
    );
    expect(
      _accept(
        c,
        _legacy(
          'old-prefix',
          length: 400000,
          truncated: true,
          seq: 697,
          request: null,
        ),
      ),
      isEmpty,
    );
    expect(c.cachedOutput(_session), 'cached');
    expect(c.bufferOffset(_session), 6);
  });

  test('same sequence baseline is ignored without duplicating prompt text', () {
    final c = _controller();
    const prompt = '➜  20260611-212631\n';
    _start(c);
    final baseline = provenHistory(_session, _request, prompt, seq: 42);
    _success(c, baseline);
    final generation = c.renderGeneration(_session);
    expect(_accept(c, baseline), isEmpty);
    expect(c.cachedOutput(_session), prompt);
    expect(c.renderGeneration(_session), generation);
  });

  test(
    'duplicate truncated chunked transfer is ignored without assembly or replay',
    () {
      final c = _controller();
      _seed(c, 'cached');
      for (final (index, offset, data) in [(0, 0, 'old-'), (1, 4, 'prefix')]) {
        final chunk =
            _legacy(
              data,
              offset: offset,
              length: 400000,
              truncated: true,
              seq: 697,
              request: null,
            ).withPayload({
              'snapshotId': 'snapshot-1',
              'chunkIndex': index,
              'chunkCount': 2,
              'chunked': true,
            });
        if (index == 0) {
          _reject(c, chunk);
        } else {
          expect(_accept(c, chunk), isEmpty);
        }
      }
      expect(c.cachedOutput(_session), 'cached');
      expect(c.bufferOffset(_session), 6);
    },
  );

  test(
    'complete chunked baseline assembles once and ignores duplicate chunks',
    () {
      final c = _controller();
      _start(c);
      final full = provenHistory(_session, _request, 'old-prefix');
      final first = full.withPayload({
        'data': 'old-',
        'chunked': true,
        'chunkIndex': 0,
        'chunkCount': 2,
        'snapshotId': 'snapshot-complete',
      });
      final secondPayload = Map<String, Object?>.from(full.payload as Map)
        ..remove('screenData')
        ..remove('screenWrappedRows')
        ..addAll({
          'data': 'prefix',
          'offset': 4,
          'chunked': true,
          'chunkIndex': 1,
          'chunkCount': 2,
          'snapshotId': 'snapshot-complete',
        });
      final second = full.copyWith(payload: secondPayload);
      final held = _accept(c, first);
      expect(_kinds(held), [RemoteTerminalOutputEffectKind.loading]);
      expect(held.single.loading, isTrue);
      expect(c.cachedOutput(_session), isNull);
      expect(_kinds(_accept(c, first)), [
        RemoteTerminalOutputEffectKind.loading,
      ]);
      _success(c, second);
      final generation = c.renderGeneration(_session);
      expect(_accept(c, first), isEmpty);
      expect(_accept(c, second), isEmpty);
      expect(c.cachedOutput(_session), 'old-prefix');
      expect(c.renderGeneration(_session), generation);
    },
  );

  test('stale offset from completed restore is ignored', () {
    final c = _controller();
    _start(c, request: 'restore-1');
    _success(c, provenHistory(_session, 'restore-1', 'abcd'));
    expect(
      _accept(c, _legacy('efgh', offset: 4, length: 8, request: 'restore-1')),
      isEmpty,
    );
    expect(c.cachedOutput(_session), 'abcd');
    expect(c.bufferOffset(_session), 4);
  });

  test('a host refusal degrades to live output with the real reason', () {
    final c = _controller();
    _start(c, request: 'bad');
    final refused = RelayEnvelope(
      type: 'terminal.output',
      sessionId: _session,
      payload: {
        'buffer': true,
        'tail': true,
        'requestId': 'bad',
        'data': '',
        'offset': 0,
        'startOffset': 0,
        'bufferLength': 0,
        'bufferEnd': 40,
        'outputSeq': 5,
        'truncated': false,
        'hasPrevious': false,
        'baselineFailed': true,
        'baselineError':
            'Terminal history recovery unavailable: the host VT backend cannot prove retained history origin',
      },
    );
    final effects = _accept(c, refused);
    final failure = effects.firstWhere(
      (effect) =>
          effect.kind == RemoteTerminalOutputEffectKind.historyRecoveryFailed,
    );
    expect(failure.degraded, isTrue);
    expect(
      failure.error,
      'Terminal history recovery unavailable: the host VT backend cannot prove retained history origin',
    );
    // The host already refused; a resync would only re-export its history.
    expect(
      effects.any(
        (effect) =>
            effect.kind == RemoteTerminalOutputEffectKind.requestBaselineResync,
      ),
      isFalse,
    );
    // Live output from the authoritative host keeps rendering.
    expect(_accept(c, _live('late', 6, end: 44)), isNotEmpty);
    expect(c.cachedOutput(_session), contains('late'));
  });

  for (final existing in [false, true]) {
    for (final kind in [
      'missing',
      'false',
      'session',
      'request',
      'instance',
      'geometry',
      'watermark',
      'truncated',
      'previous',
      'keyframe',
    ]) {
      if (!existing && kind == 'instance') continue;
      test('V1 $kind rejects safely (existing=$existing)', () {
        final c = _controller();
        if (existing) _seed(c, 'cached');
        _start(c, request: 'bad');
        final message = provenHistory(_session, 'bad', 'replacement', seq: 11);
        final payload = Map<String, Object?>.from(message.payload as Map);
        final proof = payload['historyProof'] as Map<String, Object?>;
        switch (kind) {
          case 'missing':
            payload.remove('historyProof');
          case 'false':
            proof['primaryOriginComplete'] = false;
          case 'session':
            proof['sessionId'] = 'other';
          case 'request':
            proof['requestId'] = 'other';
          case 'instance':
            proof['sessionInstanceId'] = 'other';
          case 'geometry':
            proof['cols'] = 79;
          case 'watermark':
            proof['bufferEnd'] = 99;
          case 'truncated':
            payload['truncated'] = true;
          case 'previous':
            payload['hasPrevious'] = true;
          case 'keyframe':
            payload.remove('screenData');
        }
        _reject(c, message.copyWith(payload: payload));
        expect(_accept(c, message), isEmpty);
        expect(_accept(c, _live('late', 99, end: 99)), isEmpty);
        expect(c.cachedOutput(_session), existing ? 'cached' : null);
      });
    }
  }
}

// A complete primary export uses character counts, not UTF-16 code units.
RelayEnvelope provenHistory(
  String session,
  String request,
  String data, {
  int seq = 10,
  int? end,
  String? screen,
  int cols = 80,
  int rows = 24,
}) {
  final length = data.runes.length;
  return RelayEnvelope(
    type: 'terminal.output',
    sessionId: session,
    payload: {
      'buffer': true,
      'tail': true,
      'data': data,
      'requestId': request,
      'offset': 0,
      'startOffset': 0,
      'bufferLength': length,
      'bufferEnd': end ?? length,
      'outputSeq': seq,
      'truncated': false,
      'hasPrevious': false,
      'screenData': screen ?? '\u001b[H$data',
      'screenWrappedRows': List.filled(rows, false),
      'historyProof': <String, Object?>{
        'version': 1,
        'sessionId': session,
        'sessionInstanceId': 'instance-$session',
        'requestId': request,
        'baselineId': 'baseline-$request',
        'cols': cols,
        'rows': rows,
        'marginRows': 0,
        'marginRowsBelow': 0,
        'bufferEnd': end ?? length,
        'bufferLength': length,
        'outputSeq': seq,
        'primaryOriginComplete': true,
        'lineLimitTruncated': false,
        'charLimitTruncated': false,
      },
    },
  );
}

RemoteTerminalOutputController _controller({int maxBufferChars = 200000}) {
  final c = RemoteTerminalOutputController(maxBufferChars: maxBufferChars);
  addTearDown(c.dispose);
  return c;
}

void _start(
  RemoteTerminalOutputController c, {
  String session = _session,
  String request = _request,
}) {
  expect(c.startBufferRequest(session, request, requireBaseline: true), isTrue);
}

void _seed(
  RemoteTerminalOutputController c,
  String data, {
  String? screen,
  int? end,
}) {
  _start(c, request: 'seed');
  _success(c, provenHistory(_session, 'seed', data, screen: screen, end: end));
  expect(c.cachedOutput(_session), data);
}

List<RemoteTerminalOutputEffect> _accept(
  RemoteTerminalOutputController c,
  RelayEnvelope message, {
  String active = _session,
}) => c.accept(message, activeSessionId: active);

List<RemoteTerminalOutputEffect> _success(
  RemoteTerminalOutputController c,
  RelayEnvelope message,
) {
  final result = _accept(c, message);
  expect(_kinds(result), _activeUpdate);
  expect(c.hasActiveBufferRequest(message.sessionId!), isFalse);
  return result;
}

void _reject(
  RemoteTerminalOutputController c,
  RelayEnvelope message, {
  String active = _session,
}) {
  final session = message.sessionId!;
  final cache = c.cachedOutput(session);
  final screen = c.screenSnapshot(session)?.data;
  final generation = c.renderGeneration(session);
  final offset = c.bufferOffset(session);
  final result = _accept(c, message, active: active);
  expect(_kinds(result), [
    RemoteTerminalOutputEffectKind.historyRecoveryFailed,
  ]);
  expect(result.single.error, isNotNull);
  expect(c.cachedOutput(session), cache);
  expect(c.screenSnapshot(session)?.data, screen);
  expect(c.renderGeneration(session), generation);
  expect(c.bufferOffset(session), offset);
  expect(c.hasActiveBufferRequest(session), isFalse);
  expect(c.hasSequenceGap(session), isTrue);
}

RelayEnvelope _legacy(
  String data, {
  required int length,
  int offset = 0,
  bool truncated = false,
  bool previous = false,
  int seq = 10,
  String? request = _request,
  String session = _session,
}) => RelayEnvelope(
  type: 'terminal.output',
  sessionId: session,
  payload: {
    'buffer': true,
    'tail': true,
    'data': data,
    'offset': offset,
    'bufferLength': length,
    'truncated': truncated,
    'hasPrevious': previous,
    'outputSeq': seq,
    'requestId': ?request,
  },
);

RelayEnvelope _live(
  String data,
  int seq, {
  int? end,
  String? screen,
  String session = _session,
}) => RelayEnvelope(
  type: 'terminal.output',
  sessionId: session,
  payload: {
    'data': data,
    'outputSeq': seq,
    'bufferEnd': ?end,
    'screenData': ?screen,
  },
);

extension _Payload on RelayEnvelope {
  RelayEnvelope withPayload(Map<String, Object?> extra) => copyWith(
    payload: {...Map<String, Object?>.from(payload as Map), ...extra},
  );
}

List<RemoteTerminalOutputEffectKind> _kinds(
  List<RemoteTerminalOutputEffect> effects,
) => effects.map((effect) => effect.kind).toList();
