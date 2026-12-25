// Run on macOS without desktop permissions. Exercise the same encoder and
// Annex B conversion as a real viewer using synthetic NV12 pixel buffers.
#import "../../apps/desktop/runtime/src/remote/mac_desktop/capture.m"
#include <assert.h>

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
            NSData *data = [capture encode:buffer time:CMTimeMake(frame, 30)];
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
        CFRelease(buffer);
        [capture stop];
        puts("Mac desktop encoder H.264 SPS PPS IDR OK");
    }
    return 0;
}
