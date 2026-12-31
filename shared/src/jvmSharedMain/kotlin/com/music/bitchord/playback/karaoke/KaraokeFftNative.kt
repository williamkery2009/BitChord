package com.music.bitchord.playback.karaoke

/** Implemented in native/karaoke-fft. Both arrays hold [KaraokeFft.SIZE] values. */
internal object KaraokeFftNative {
    external fun transform(re: FloatArray, im: FloatArray, inverse: Boolean)
}
