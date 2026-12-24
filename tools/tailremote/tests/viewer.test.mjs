// SPDX-License-Identifier: AGPL-3.0-only
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { managedViewer } from '../web/codux.js';

const base = 'https://desktop.invalid:8443/codux/launch/';
function fixture() {
  const events = [], packets = [], requests = [];
  const state = { type: 'control.state', launchId: 'launch', sessionID: 'rtc', epoch: 1, controlling: true, requestId: '' };
  const respond = payload => ({ ok: true, json: async () => ({ ...payload }) });
  let delayed, stopped = false, reset = 0;
  const viewer = managedViewer({
    base, notify: message => events.push(message),
    request: async (url, options) => {
      requests.push({ url, options });
      if (options.method !== 'POST') return respond(state);
      return new Promise(resolve => { delayed = extra => {
        const req = JSON.parse(options.body);
        resolve(respond({ ...state, epoch: Number(req.epoch) + 1,
          requestId: req.requestId, controlling: req.type === 'control.acquire', ...extra }));
      }; });
    },
  });
  viewer.attach({ clear() { reset++; }, blur() {}, stop() { stopped = true; } });
  const session = { id: 'rtc' };
  const channel = new EventTarget();
  channel.readyState = 'open';
  channel.send = packet => packets.push(packet);
  const wire = viewer.channel(channel);
  return { viewer, session, channel, wire, events, packets, requests, state, delayed: x => delayed(x),
    get stopped() {return stopped;}, get resets() {return reset;} };
}

test('only a decoded frame and reliable channel both enable input', async () => {
  const f = fixture();
  f.channel.readyState = 'connecting';
  await f.viewer.connect(f.session, f.channel);
  f.viewer.frame(f.session);
  f.wire.send(Uint8Array.of(2));
  assert.equal(f.packets.length, 0);
  f.channel.dispatchEvent(new Event('open'));
  const bytes = new Uint8Array([9, 2, 5, 7]);
  f.wire.send(bytes.subarray(1,3));
  assert.deepEqual([...f.packets[0]], [67,68,88,1,0,0,0,1,2,5]);
  assert.equal(f.events.at(-1).kind, 'ready');
  assert.equal(f.requests[0].url, base + 'api/codux/control');
  assert.ok(!JSON.stringify(f.events).includes('ticket'));
});

test('release aborts uploads and pointer capture before confirmation and blocks delayed packets', async () => {
  const f=fixture();
  await f.viewer.connect(f.session, f.channel);
  f.viewer.frame(f.session);
  const before=f.viewer.stamp();
  const xhr = new EventTarget();
  let released, aborted, header;
  Object.assign(xhr,{ abort(){aborted=true;},open(method,url){assert.equal(url,base+'api/files/upload');},
    setRequestHeader(k,v){header=v;} });
  f.viewer.openUpload(xhr);
  f.viewer.capture(9,{ releasePointerCapture(id){released=id;} });
  f.wire.send([4]);
  const done=f.viewer.control('control.release','one','rtc',before);
  assert.equal(header,'1');
  assert.ok(aborted);
  assert.equal(released,9);
  assert.equal(f.events.at(-1).requestId,'');
  f.wire.send([4]);
  assert.throws(()=>f.viewer.download('demo'));
  await assert.rejects(f.viewer.fetch('/api/clipboard'));
  f.delayed();
  await done;
  assert.equal(f.events.at(-1).controlling,false);
  assert.equal(f.events.at(-1).requestId,'one');
  f.viewer.blur();
  f.viewer.frame(f.session);
  assert.equal(f.viewer.enabled(),false);
  const next=f.viewer.control('control.acquire','two','rtc',2);
  f.wire.send([5]);
  f.delayed();
  await next;
  assert.equal(f.packets.length,1);
  assert.equal(f.viewer.received(f.packets[0]),null);
  assert.ok(!f.viewer.guard(before));
  f.wire.send([6]);
  assert.equal(f.packets[1][7],3);
  assert.deepEqual([...new Uint8Array(f.viewer.received(f.packets[1]))],[6]);
  assert.equal(f.viewer.download('demo'),base+'api/files/download?token=demo&epoch=3');
});

test('re-negotiation cannot implicitly reacquire control',async()=>{
  const f=fixture();
  await f.viewer.connect(f.session,f.channel);
  f.viewer.frame(f.session);
  const done=f.viewer.control('control.release','x','rtc',1);
  f.delayed();
  await done;
  f.viewer.disconnect(f.session);
  const other={id:'second'};
  Object.assign(f.state,{controlling:false,epoch:2,sessionID:other.id});
  await f.viewer.connect(other,f.channel);
  f.viewer.frame(other);
  assert.equal(f.viewer.enabled(),false);
  assert.equal(f.events.at(-1).controlling,false);
});

for (const extra of [{epoch:1},{launchId:'other'},{sessionID:'other'},{requestId:'old'},{controlling:true}]) {
  test('a mismatched acknowledgement exits the viewer '+Object.keys(extra)[0],async()=>{
    const f=fixture();
    await f.viewer.connect(f.session,f.channel);
    f.viewer.frame(f.session);
    const done=f.viewer.control('control.release','x','rtc',1);
    f.delayed(extra);
    await done;
    assert.ok(f.stopped);
    assert.equal(f.events.at(-1).kind,'unconfirmed');
    assert.ok(!f.viewer.enabled());
  });
}

test('only same-origin provider routes can receive requests',async()=>{
  const f=fixture();
  for(const url of ['https://other.invalid/','//other.invalid','/api/../escape','/outside'])
    await assert.rejects(f.viewer.fetch(url));
  assert.equal(f.requests.length,0);
  assert.ok(managedViewer({base:'http://192.168.1.20:17583/codux/launch/'}));
  assert.throws(()=>managedViewer({base:'http://desktop.invalid/not-codux/launch/'}));
});
