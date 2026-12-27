// Run on macOS without desktop permissions. Exercise the same encoder and
// Annex B conversion as a real viewer using synthetic NV12 pixel buffers.
#import "../../apps/desktop/runtime/src/remote/mac_desktop/capture.m"
#include <assert.h>

// Force drops independently of the hardware's rate-control decisions. Feed one
// static image so recovery cannot depend on the screen changing again.
@interface DropTestCapture : CoduxCapture
@property(nonatomic) unsigned attempts;
@property(nonatomic) unsigned drops;
- (void)prime:(CMSampleBufferRef)sample;
@end

@implementation DropTestCapture
- (void)prime:(CMSampleBufferRef)sample {
    _started = YES;
    _latest = (CMSampleBufferRef)CFRetain(sample);
}
- (NSData *)encode:(CVPixelBufferRef)image time:(CMTime)time dropped:(BOOL *)dropped {
    *dropped = ++_attempts <= _drops;
    return *dropped ? nil : [NSData dataWithBytes:"ok" length:2];
}
@end

static void testDroppedFrames(CVPixelBufferRef buffer, unsigned drops, BOOL cancel) {
    CMVideoFormatDescriptionRef format = NULL;
    CMSampleBufferRef sample = NULL;
    CMSampleTimingInfo timing = { CMTimeMake(1, 30), kCMTimeZero, kCMTimeInvalid };
    assert(!CMVideoFormatDescriptionCreateForImageBuffer(NULL, buffer, &format));
    assert(!CMSampleBufferCreateReadyWithImageBuffer(NULL, buffer, format, &timing, &sample));
    DropTestCapture *capture = [DropTestCapture new];
    capture.drops = drops;
    dispatch_semaphore_t done = dispatch_semaphore_create(0);
    __block unsigned replies = 0;
    dispatch_sync(capture.queue, ^{
        [capture prime:sample];
        [capture next:^(NSData *frame) {
            assert(++replies == 1);
            if (cancel || drops >= kMaxConsecutiveDrops) assert(!frame);
            else assert(frame.length == 2);
            dispatch_semaphore_signal(done);
        } width:320 height:180];
        assert(replies == 0);
        if (cancel) [capture stop];
    });
    CFRelease(sample);
    CFRelease(format);
    assert(!dispatch_semaphore_wait(done, dispatch_time(DISPATCH_TIME_NOW, 10 * NSEC_PER_SEC)));
    dispatch_sync(capture.queue, ^{
        [capture stop];
        assert(replies == 1);
        assert(capture.attempts == (cancel ? 1 : MIN(drops + 1, kMaxConsecutiveDrops)));
    });
}

int main(void) {
    @autoreleasepool {
        CoduxCapture *capture = [CoduxCapture new];
        assert([capture encoderForWidth:320 height:180]);
        CVPixelBufferRef buffer = NULL;
        NSDictionary *options = @{(__bridge NSString *)kCVPixelBufferIOSurfacePropertiesKey: @{}};
        assert(CVPixelBufferCreate(NULL, 320, 180, kCVPixelFormatType_420YpCbCr8BiPlanarVideoRange,
            (__bridge CFDictionaryRef)options, &buffer) == kCVReturnSuccess);
        for (int frame = 0; frame < 2; frame++) {
            assert(CVPixelBufferLockBaseAddress(buffer, 0) == kCVReturnSuccess);
            for (int plane = 0; plane < 2; plane++) {
                memset(CVPixelBufferGetBaseAddressOfPlane(buffer, plane), plane ? 128 : 32 + frame * 64,
                    CVPixelBufferGetBytesPerRowOfPlane(buffer, plane) * CVPixelBufferGetHeightOfPlane(buffer, plane));
            }
            CVPixelBufferUnlockBaseAddress(buffer, 0);
            BOOL dropped = NO;
            NSData *data = [capture encode:buffer time:CMTimeMake(frame, 30) dropped:&dropped];
            assert(!dropped);
            const uint8_t *bytes = data.bytes;
            unsigned types = 0;
            for (NSUInteger i = 0; i + 4 < data.length; i++) {
                if (!bytes[i] && !bytes[i+1] && !bytes[i+2] && bytes[i+3] == 1)
                    types |= 1u << (bytes[i+4] & 31);
            }
            assert(types & ((1u << 5) | (1u << 1)));
            if (!frame) {
                assert(types & (1u << 7));
                assert(types & (1u << 8));
                assert(types & (1u << 5));
            }
        }
        [capture stop];
        testDroppedFrames(buffer, 2, NO);
        testDroppedFrames(buffer, 1, YES);
        testDroppedFrames(buffer, kMaxConsecutiveDrops, NO);
        CFRelease(buffer);
        puts("Mac desktop encoder H.264 SPS PPS IDR, drop recovery, cancellation and retry limit OK");
    }
    return 0;
}
