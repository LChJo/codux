// ScreenCaptureKit and low-latency VideoToolbox pipeline, following the
// capture/encoder design in TailRemote f35f2523 (see tools/tailremote/README.md).
#import <Foundation/Foundation.h>
#import <ApplicationServices/ApplicationServices.h>
#import <ScreenCaptureKit/ScreenCaptureKit.h>
#import <VideoToolbox/VideoToolbox.h>

bool codux_mac_allowed(bool input, bool prompt) {
    @autoreleasepool {
        bool granted = input ? AXIsProcessTrusted() : CGPreflightScreenCaptureAccess();
        if (granted || !prompt) return granted;
        // Match TailRemote v2.5.1 PlatformPermissions.request. Only a local
        // click registers with ScreenCaptureKit. Never enumerate content on
        // a remote permission check, and never use a cached authorization.
        if (!input) {
            [SCShareableContent getShareableContentExcludingDesktopWindows:NO onScreenWindowsOnly:YES
                completionHandler:^(SCShareableContent *content, NSError *error) {
                    (void)content;
                    (void)error;
                }];
        }
        NSUserDefaults *prefs = NSUserDefaults.standardUserDefaults;
        NSString *key = input ? @"Codux.controlPermissionPrompted" : @"Codux.screenPermissionPrompted";
        // Returning false sends the user directly to the relevant privacy pane.
        if ([prefs boolForKey:key]) return false;
        [prefs setBool:YES forKey:key];
        if (!input) return CGRequestScreenCaptureAccess();
        return AXIsProcessTrustedWithOptions((__bridge CFDictionaryRef)@{
            (__bridge NSString *)kAXTrustedCheckOptionPrompt: @YES
        });
    }
}

// Convert the sample's length-prefixed NAL units to Annex B for WebCodecs.
// A sync sample carries its own SPS and PPS so the viewer can configure itself.
static NSData *accessUnit(CMSampleBufferRef sample) {
    static const uint8_t prefix[] = {0, 0, 0, 1};
    CMFormatDescriptionRef format = CMSampleBufferGetFormatDescription(sample);
    CMBlockBufferRef block = CMSampleBufferGetDataBuffer(sample);
    if (!block || !format) return nil;
    size_t count = 0;
    int header = 0;
    if (CMVideoFormatDescriptionGetH264ParameterSetAtIndex(format, 0, NULL, NULL, &count, &header)
        || header < 1 || header > 4) return nil;
    NSMutableData *out = [NSMutableData data];
    NSArray *attachments = (__bridge NSArray *)CMSampleBufferGetSampleAttachmentsArray(sample, false);
    if (![attachments.firstObject[(__bridge NSString *)kCMSampleAttachmentKey_NotSync] boolValue]) {
        for (size_t i = 0; i < count; ++i) {
            const uint8_t *data = NULL;
            size_t size = 0;
            if (CMVideoFormatDescriptionGetH264ParameterSetAtIndex(format, i, &data, &size, NULL, NULL))
                return nil;
            [out appendBytes:prefix length:sizeof(prefix)];
            [out appendBytes:data length:size];
        }
    }
    size_t total = CMBlockBufferGetDataLength(block);
    for (size_t offset = 0; offset < total;) {
        uint32_t be = 0;
        if (CMBlockBufferCopyDataBytes(block, offset, header, (uint8_t *)&be + 4 - header)) return nil;
        offset += header;
        size_t size = CFSwapInt32BigToHost(be);
        if (!size || size > total - offset) return nil;
        [out appendBytes:prefix length:sizeof(prefix)];
        NSUInteger start = out.length;
        [out increaseLengthBy:size];
        if (CMBlockBufferCopyDataBytes(block, offset, size, (uint8_t *)out.mutableBytes + start)) return nil;
        offset += size;
    }
    return out;
}

typedef void (^FrameReply)(NSData *);
static const int kCaptureFPS = 30;
static const unsigned kMaxConsecutiveDrops = 2 * kCaptureFPS;

@interface CoduxCapture : NSObject <SCStreamDelegate, SCStreamOutput> {
    SCStream *_stream;
    VTCompressionSessionRef _encoder;
    CMSampleBufferRef _latest;
    FrameReply _pending;
    BOOL _started, _stopped, _retryScheduled;
    unsigned _consecutiveDrops, _totalDrops;
}
@property(nonatomic, strong, readonly) dispatch_queue_t queue;
- (void)next:(FrameReply)reply width:(uint32_t)width height:(uint32_t)height;
- (void)stop;
@end

@implementation CoduxCapture
- (instancetype)init {
    if ((self = [super init])) _queue = dispatch_queue_create("codux.screen", DISPATCH_QUEUE_SERIAL);
    return self;
}

- (void)stop {
    if (_stopped) return;
    _stopped = YES;
    if (_totalDrops) NSLog(@"[mac-desktop] capture stopped dropped=%u", _totalDrops);
    if (_pending) _pending(nil);
    _pending = nil;
    if (_latest) { CFRelease(_latest); _latest = NULL; }
    [_stream removeStreamOutput:self type:SCStreamOutputTypeScreen error:NULL];
    [_stream stopCaptureWithCompletionHandler:nil];
    _stream = nil;
    if (_encoder) {
        VTCompressionSessionInvalidate(_encoder);
        CFRelease(_encoder);
        _encoder = NULL;
    }
}

- (BOOL)encoderForWidth:(int32_t)width height:(int32_t)height {
    NSDictionary *spec = @{
        (__bridge NSString *)kVTVideoEncoderSpecification_EnableHardwareAcceleratedVideoEncoder: @YES,
        (__bridge NSString *)kVTVideoEncoderSpecification_EnableLowLatencyRateControl: @YES
    };
    NSDictionary *attrs = @{
        (__bridge NSString *)kCVPixelBufferPixelFormatTypeKey: @(kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange),
        (__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{}
    };
    if (VTCompressionSessionCreate(NULL, width, height, kCMVideoCodecType_H264,
        (__bridge CFDictionaryRef)spec, (__bridge CFDictionaryRef)attrs, NULL, NULL, NULL, &_encoder)) {
        if (VTCompressionSessionCreate(NULL, width, height, kCMVideoCodecType_H264, NULL,
            (__bridge CFDictionaryRef)attrs, NULL, NULL, NULL, &_encoder)) return NO;
    }
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_RealTime, kCFBooleanTrue);
    // Keep the existing 4 Mbps floor and scale with the captured pixel count
    // up to 16 Mbps for high-density displays.
    NSNumber *bitrate = @(MIN(16000000LL, MAX(4000000LL, 2LL * width * height)));
    OSStatus status = VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_AverageBitRate,
                                          (__bridge CFNumberRef)bitrate);
    if (status) {
        NSLog(@"[mac-desktop] bitrate setup failed status=%d", (int)status);
        return NO;
    }
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_ExpectedFrameRate, (__bridge CFNumberRef)@(kCaptureFPS));
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_AllowFrameReordering, kCFBooleanFalse);
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_ProfileLevel, kVTProfileLevel_H264_High_AutoLevel);
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_MaxFrameDelayCount, (__bridge CFNumberRef)@0);
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_YCbCrMatrix, kCVImageBufferYCbCrMatrix_ITU_R_709_2);
    VTSessionSetProperty(_encoder, kVTCompressionPropertyKey_ColorPrimaries, kCVImageBufferColorPrimaries_ITU_R_709_2);
    return VTCompressionSessionPrepareToEncodeFrames(_encoder) == noErr;
}

- (void)prepare:(SCShareableContent *)content width:(uint32_t)width height:(uint32_t)height {
    if (_stopped) return;
    SCDisplay *display = nil;
    for (SCDisplay *d in content.displays) {
        if (d.displayID == CGMainDisplayID()) { display = d; break; }
    }
    if (!display) { [self stop]; return; }
    SCContentFilter *filter = [[SCContentFilter alloc] initWithDisplay:display excludingWindows:@[]];
    CGFloat w = filter.contentRect.size.width * filter.pointPixelScale;
    CGFloat h = filter.contentRect.size.height * filter.pointPixelScale;
    if (w <= 0 || h <= 0) { [self stop]; return; }
    CGFloat scale = width && height ? MIN(1., MIN(width / w, height / h)) : 1.;
    SCStreamConfiguration *config = [SCStreamConfiguration new];
    config.width = MAX(2, (int)(w * scale) & ~1);
    config.height = MAX(2, (int)(h * scale) & ~1);
    config.minimumFrameInterval = CMTimeMake(1, kCaptureFPS);
    config.pixelFormat = kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange;
    config.colorSpaceName = kCGColorSpaceSRGB;
    config.colorMatrix = kCGDisplayStreamYCbCrMatrix_ITU_R_709_2;
    config.showsCursor = YES;
    config.capturesAudio = NO;
    if (![self encoderForWidth:(int32_t)config.width height:(int32_t)config.height]) {
        [self stop]; return;
    }
    _stream = [[SCStream alloc] initWithFilter:filter configuration:config delegate:self];
    NSError *error = nil;
    if (![_stream addStreamOutput:self type:SCStreamOutputTypeScreen sampleHandlerQueue:_queue error:&error]) {
        [self stop]; return;
    }
    [_stream startCaptureWithCompletionHandler:^(NSError *err) {
        if (err) dispatch_async(self.queue, ^{ [self stop]; });
    }];
}

- (NSData *)encode:(CVPixelBufferRef)image time:(CMTime)time dropped:(BOOL *)dropped {
    __block NSData *unit = nil;
    __block OSStatus outputStatus = noErr;
    __block VTEncodeInfoFlags outputFlags = 0;
    VTEncodeInfoFlags syncFlags = 0;
    OSStatus status = VTCompressionSessionEncodeFrameWithOutputHandler(_encoder,
        image, time, kCMTimeInvalid, NULL, &syncFlags,
        ^(OSStatus result, VTEncodeInfoFlags flags, CMSampleBufferRef compressed) {
            @autoreleasepool {
                outputStatus = result;
                outputFlags = flags;
                if (result == noErr && compressed) unit = accessUnit(compressed);
            }
        });
    if (!status) status = VTCompressionSessionCompleteFrames(_encoder, kCMTimeInvalid);
    *dropped = !status && !outputStatus && !unit && ((syncFlags | outputFlags) & kVTEncodeInfo_FrameDropped);
    if (status || outputStatus || (!unit.length && !*dropped)) {
        NSLog(@"[mac-desktop] encode failed status=%d output=%d flags=%u",
              (int)status, (int)outputStatus, (unsigned)(syncFlags | outputFlags));
        return nil;
    }
    return unit;
}

// Keep only the most recent raw sample. Never discard an encoded reference
// frame while the viewer waits for the previous access unit to arrive.
- (void)encodeIfNeeded {
    if (!_latest || !_pending || _retryScheduled) return;
    BOOL dropped = NO;
    // Timestamp each attempt independently. An idle desktop may have no new
    // sample after a drop, so a retry can use the same raw image again.
    NSData *unit = [self encode:CMSampleBufferGetImageBuffer(_latest)
                          time:CMClockGetTime(CMClockGetHostTimeClock()) dropped:&dropped];
    if (dropped) {
        if (++_totalDrops == 1) NSLog(@"[mac-desktop] encoder dropped frame, retrying");
        if (++_consecutiveDrops < kMaxConsecutiveDrops) {
            // Keep the one outstanding reply. New samples can replace _latest
            // during backoff, and stop still cancels the reply exactly once.
            _retryScheduled = YES;
            dispatch_after(dispatch_time(DISPATCH_TIME_NOW, NSEC_PER_SEC / kCaptureFPS), _queue, ^{
                self->_retryScheduled = NO;
                [self encodeIfNeeded];
            });
            return;
        }
        NSLog(@"[mac-desktop] consecutive drop limit reached");
    }
    _consecutiveDrops = 0;
    CFRelease(_latest);
    _latest = NULL;
    FrameReply reply = _pending;
    _pending = nil;
    // Exactly one completion owns the Rust context, even on encoder failure.
    reply(unit);
}

- (void)next:(FrameReply)reply width:(uint32_t)width height:(uint32_t)height {
    if (_stopped || _pending) { reply(nil); return; }
    _pending = reply;
    if (_started) { [self encodeIfNeeded]; return; }
    _started = YES;
    [SCShareableContent getShareableContentExcludingDesktopWindows:NO onScreenWindowsOnly:YES
        completionHandler:^(SCShareableContent *content, NSError *error) {
            if (error) NSLog(@"[mac-desktop] display enumeration failed code=%ld", (long)error.code);
            dispatch_async(self.queue, ^{ [self prepare:content width:width height:height]; });
        }];
}

- (void)stream:(SCStream *)stream didStopWithError:(NSError *)error {
    dispatch_async(_queue, ^{ [self stop]; });
}

- (void)stream:(SCStream *)stream didOutputSampleBuffer:(CMSampleBufferRef)sample ofType:(SCStreamOutputType)type {
    if (_stopped || type != SCStreamOutputTypeScreen || !CMSampleBufferIsValid(sample)) return;
    NSArray *items = (__bridge NSArray *)CMSampleBufferGetSampleAttachmentsArray(sample, false);
    NSNumber *status = items.firstObject[SCStreamFrameInfoStatus];
    if (!status || status.integerValue != SCFrameStatusComplete || !CMSampleBufferGetImageBuffer(sample)) return;
    if (_latest) CFRelease(_latest);
    _latest = (CMSampleBufferRef)CFRetain(sample);
    [self encodeIfNeeded];
}
@end

void *codux_mac_capture(void) {
    return (__bridge_retained void *)[CoduxCapture new];
}

void codux_mac_next(void *handle, uint32_t width, uint32_t height, void *context,
                    void (*callback)(void *, const uint8_t *, size_t)) {
    CoduxCapture *capture = (__bridge CoduxCapture *)handle;
    dispatch_async(capture.queue, ^{
        [capture next:^(NSData *frame) {
            callback(context, frame.bytes, frame.length);
        } width:width height:height];
    });
}

void codux_mac_stop(void *handle) {
    CoduxCapture *capture = (__bridge_transfer CoduxCapture *)handle;
    dispatch_async(capture.queue, ^{ [capture stop]; });
}

void codux_mac_event(uint8_t kind, double x, double y, uint8_t code, uint8_t mods,
                     bool down, uint8_t clicks, int32_t dx, int32_t dy) {
    CGRect bounds = CGDisplayBounds(CGMainDisplayID());
    CGPoint p = CGPointMake(bounds.origin.x + x * (bounds.size.width - 1),
                            bounds.origin.y + y * (bounds.size.height - 1));
    CGEventRef event = NULL;
    if (kind == 0) {
        event = CGEventCreateKeyboardEvent(NULL, code, down);
        if (event && code >= 54 && code <= 62) CGEventSetType(event, kCGEventFlagsChanged);
    } else if (kind == 1) {
        CGEventType type = code & 1 ? kCGEventLeftMouseDragged : code & 2 ? kCGEventRightMouseDragged :
            code & 4 ? kCGEventOtherMouseDragged : kCGEventMouseMoved;
        event = CGEventCreateMouseEvent(NULL, type, p, code & 1 ? 0 : code & 2 ? 1 : 2);
    } else if (kind == 2) {
        CGEventType type = code == 0 ? (down ? kCGEventLeftMouseDown : kCGEventLeftMouseUp) :
            code == 2 ? (down ? kCGEventRightMouseDown : kCGEventRightMouseUp) :
                        (down ? kCGEventOtherMouseDown : kCGEventOtherMouseUp);
        event = CGEventCreateMouseEvent(NULL, type, p, code == 2 ? 1 : code == 1 ? 2 : code);
        if (event) CGEventSetIntegerValueField(event, kCGMouseEventClickState, clicks);
    } else if (kind == 3) {
        event = CGEventCreateScrollWheelEvent(NULL, kCGScrollEventUnitPixel, 2,
                                              (int32_t)-(int64_t)dy, (int32_t)-(int64_t)dx);
        if (event) CGEventSetLocation(event, p);
    }
    if (!event) return;
    CGEventFlags flags = (mods & 1 ? kCGEventFlagMaskShift : 0) | (mods & 2 ? kCGEventFlagMaskControl : 0)
        | (mods & 4 ? kCGEventFlagMaskAlternate : 0) | (mods & 8 ? kCGEventFlagMaskCommand : 0);
    CGEventSetFlags(event, flags);
    CGEventPost(kCGHIDEventTap, event);
    CFRelease(event);
}
