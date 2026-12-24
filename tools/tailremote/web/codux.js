// SPDX-License-Identifier: AGPL-3.0-only
// The bootstrap ticket and session cookie are never available to this module.
export function managedViewer({ base, request, notify }) {
  const root = new URL(base);
  const [, prefix, launchId] = root.pathname.split('/');
  if ((root.protocol !== 'http:' && root.protocol !== 'https:') || prefix !== 'codux' || !launchId ||
      root.pathname !== '/codux/' + launchId + '/') throw new Error('Invalid managed origin');
  let driver, session, epoch = 0, controlling = false;
  let pending = null, ended = false, frame = false, reliable = false;
  const work = new Set();
  const captures = new Map();
  const path = (url) => {
    if (typeof url !== 'string' || !url.startsWith('/api/')) throw new TypeError('Expected provider API');
    const target = new URL(url.slice(1), root);
    if (target.origin !== root.origin || !target.pathname.startsWith(root.pathname + 'api/')) {
      throw new TypeError('Invalid provider API');
    }
    return target.href;
  };
  const post = (kind, extra = {}) => notify({ launchId, kind, ...extra });
  const enabled = () => Boolean(!ended && !pending && session?.id && frame && reliable && controlling);
  const guard = (stamp) => enabled() && stamp === epoch;
  const invalid = () => new DOMException('Control ended', 'AbortError');
  function cancel() {
    for (const item of work) item.abort();
    work.clear();
    for (const [id, el] of captures) {
      try { el.releasePointerCapture(id); } catch {}
    }
    captures.clear();
    driver?.clear();
  }
  function stop() {
    if (ended) return;
    ended = true;
    controlling = false;
    cancel();
    driver?.stop();
  }
  function failed() {
    if (ended) return;
    const requestId = pending || '';
    stop();
    post('unconfirmed', { requestId });
  }
  function valid(reply, sessionID, requestId) {
    return reply.type === 'control.state' && reply.launchId === launchId &&
      reply.sessionID === sessionID && reply.requestId === requestId &&
      typeof reply.controlling === 'boolean' && Number.isSafeInteger(reply.epoch) &&
      reply.epoch > 0 && reply.epoch <= 0xffffffff;
  }
  function publish(requestId = '') {
    if (session?.id && frame && reliable && !ended && !pending) {
      post('ready', { requestId, sessionId: session.id, epoch, controlling });
    }
  }
  async function connect(next, channel) {
    if (ended || pending) { failed(); throw invalid(); }
    session = next;
    frame = reliable = controlling = false;
    cancel();
    const response = await request(path('/api/codux/control'), { cache: 'no-store', redirect: 'error' });
    if (session !== next || ended) throw invalid();
    if (!response.ok) throw new Error('Desktop authorization unavailable');
    const state = await response.json();
    if (session !== next || ended) throw invalid();
    if (!valid(state, next.id, '') || state.epoch < epoch) { failed(); throw invalid(); }
    epoch = state.epoch;
    controlling = state.controlling;
    reliable = channel.readyState === 'open';
    channel.addEventListener('open', () => {
      if (session === next) { reliable = true; publish(); }
    }, { once: true });
    channel.addEventListener('close', () => {
      if (session === next && !ended) disconnect(next);
    }, { once: true });
    post('authorized');
    publish();
  }
  function disconnect(prev) {
    if (session !== prev || ended) return;
    if (pending) { failed(); return; }
    session = null;
    frame = reliable = controlling = false;
    cancel();
    post('connecting');
  }
  async function control(action, requestId, sessionID, prior) {
    if (pending || ended || !session?.id || !frame || !reliable ||
        sessionID !== session.id || !requestId || prior !== epoch ||
        action !== (controlling ? 'control.release' : 'control.acquire')) {
      failed(); return;
    }
    pending = requestId;
    controlling = false;
    try {
      cancel();
      const response = await request(path('/api/codux/control'), {
        method: 'POST', cache: 'no-store', redirect: 'error',
        headers: { 'Content-Type': 'application/json' },
        signal: AbortSignal.timeout(20000),
        body: JSON.stringify({ type: action, launchId, sessionID, epoch: String(prior), requestId }),
      });
      if (ended) return;
      if (!response.ok) return failed();
      const reply = await response.json();
      if (ended) return;
      if (!valid(reply, sessionID, requestId) || pending !== requestId ||
          session?.id !== sessionID || reply.epoch !== prior + 1 ||
          reply.controlling !== (action === 'control.acquire')) return failed();
      cancel();
      pending = null;
      epoch = reply.epoch;
      controlling = reply.controlling;
      publish(requestId);
    } catch { failed(); }
  }
  function channel(dc) {
    // Preserve RTCDataChannel's native receiver for its accessors and methods.
    return new Proxy(dc, {
      get(target, key) {
        if (key === 'send') return (value) => {
          if (!enabled()) return;
          const bytes = ArrayBuffer.isView(value)
            ? new Uint8Array(value.buffer, value.byteOffset, value.byteLength) : new Uint8Array(value);
          const data = new Uint8Array(bytes.byteLength + 8);
          data.set([67, 68, 88, 1]);
          new DataView(data.buffer).setUint32(4, epoch);
          data.set(bytes, 8);
          target.send(data);
        };
        const value = Reflect.get(target, key, target);
        return typeof value === 'function' ? value.bind(target) : value;
      },
      set(target, key, value) { return Reflect.set(target, key, value, target); },
    });
  }
  function received(data) {
    const b = new Uint8Array(data);
    if (b[0] !== 67) return data;
    if (b.length <= 8 || b[1] !== 68 || b[2] !== 88 || b[3] !== 1 ||
        !guard(new DataView(b.buffer).getUint32(4))) return null;
    return b.slice(8).buffer;
  }
  async function fetchApi(url, options = {}) {
    const address = path(url);
    const transfer = /^\/api\/(?:files\/|clipboard|drop-target)/.test(url);
    if (ended && options.method !== 'DELETE') throw invalid();
    if (!transfer) return request(address, { ...options, redirect: 'error' });
    if (!enabled()) throw invalid();
    const stamp = epoch;
    const controller = new AbortController();
    const abort = () => controller.abort();
    if (options.signal?.aborted) throw invalid();
    options.signal?.addEventListener('abort', abort);
    work.add(controller);
    try {
      const headers = new Headers(options.headers);
      headers.set('X-Codux-Epoch', String(stamp));
      const response = await request(address, { ...options, headers, redirect: 'error', signal: controller.signal });
      if (!guard(stamp)) throw invalid();
      return response;
    } finally {
      options.signal?.removeEventListener('abort', abort);
      work.delete(controller);
    }
  }
  function openUpload(xhr) {
    if (!enabled()) throw invalid();
    xhr.open('POST', path('/api/files/upload'));
    xhr.setRequestHeader('X-Codux-Epoch', String(epoch));
    work.add(xhr);
    xhr.addEventListener('loadend', () => work.delete(xhr), { once: true });
  }
  return Object.freeze({
    root: root.pathname.slice(0, -1), attach(value) { driver = value; },
    connect, disconnect, control, stop, enabled, guard, channel, received,
    stamp: () => enabled() ? epoch : 0, fetch: fetchApi, openUpload,
    frame(current) {
      if (current === session && !ended) { frame = true; post('frame'); publish(); }
    },
    blur() { driver?.blur(); },
    capture(id, el) { if (el) captures.set(id, el); else captures.delete(id); },
    download(token) {
      if (!enabled()) throw invalid();
      const url = new URL(path('/api/files/download'));
      url.searchParams.set('token', token);
      url.searchParams.set('epoch', String(epoch));
      return url.href;
    },
  });
}

if (typeof window !== 'undefined') {
  const viewer = managedViewer({
    base: new URL('.', import.meta.url),
    request: window.fetch.bind(window),
    notify: message => window.ipc?.postMessage(JSON.stringify(message)),
  });
  window.coduxViewer = viewer;
  window.__TAILREMOTE_I18N_BASE__ = viewer.root + '/i18n';
  window.addEventListener('gotpointercapture', e => viewer.capture(e.pointerId, e.target), true);
  window.addEventListener('lostpointercapture', e => viewer.capture(e.pointerId, null), true);
  window.addEventListener('pagehide', viewer.stop, { once: true });
}
