use jni::objects::{JObject, JFloatArray, ReleaseMode};
use jni::sys::jboolean;
use jni::JNIEnv;
use std::f64::consts::PI;
use std::sync::OnceLock;

const SIZE: usize = 4096;

struct Tables {
    // twiddles stored stage by stage, so the inner loop reads them in order
    cos: Vec<f32>,
    sin: Vec<f32>,
    reversed: Vec<u16>,
}

fn tables() -> &'static Tables {
    static T: OnceLock<Tables> = OnceLock::new();
    T.get_or_init(|| {
        let (mut cos, mut sin) = (Vec::with_capacity(SIZE), Vec::with_capacity(SIZE));
        let mut len = 2;
        while len <= SIZE {
            for k in 0..len / 2 {
                let a = 2.0 * PI * (k * (SIZE / len)) as f64 / SIZE as f64;
                cos.push(a.cos() as f32);
                sin.push(a.sin() as f32);
            }
            len <<= 1;
        }
        let reversed = (0..SIZE as u16).map(|i| i.reverse_bits() >> 4).collect();
        Tables { cos, sin, reversed }
    })
}

fn transform(re: &mut [f32], im: &mut [f32], inverse: bool) {
    let t = tables();
    for i in 0..SIZE {
        let j = t.reversed[i] as usize;
        if i < j {
            re.swap(i, j);
            im.swap(i, j);
        }
    }
    let sign = if inverse { 1.0 } else { -1.0 };
    let (mut half, mut at) = (1, 0);
    while half < SIZE {
        let (wr, ws) = (&t.cos[at..at + half], &t.sin[at..at + half]);
        for (r, i) in re.chunks_exact_mut(half * 2).zip(im.chunks_exact_mut(half * 2)) {
            let (ra, rb) = r.split_at_mut(half);
            let (ia, ib) = i.split_at_mut(half);
            for k in 0..half {
                let wi = sign * ws[k];
                let tr = rb[k] * wr[k] - ib[k] * wi;
                let ti = rb[k] * wi + ib[k] * wr[k];
                rb[k] = ra[k] - tr;
                ib[k] = ia[k] - ti;
                ra[k] += tr;
                ia[k] += ti;
            }
        }
        at += half;
        half <<= 1;
    }
    if inverse {
        let scale = 1.0 / SIZE as f32;
        re.iter_mut().chain(im.iter_mut()).for_each(|v| *v *= scale);
    }
}

#[no_mangle]
pub extern "system" fn Java_com_music_bitchord_playback_karaoke_KaraokeFftNative_transform(
    mut env: JNIEnv,
    _class: JObject,
    re: JFloatArray,
    im: JFloatArray,
    inverse: jboolean,
) {
    let size = SIZE as i32;
    if env.get_array_length(&re).ok() != Some(size) || env.get_array_length(&im).ok() != Some(size) {
        let _ = env.throw_new("java/lang/IllegalArgumentException", "FFT arrays must hold 4096 values");
        return;
    }
    if env.is_same_object(&re, &im).unwrap_or(true) {
        let _ = env.throw_new("java/lang/IllegalArgumentException", "FFT arrays must be different");
        return;
    }
    // SAFETY: two different arrays, used only here until the guards drop
    unsafe {
        let Ok(mut r) = env.get_array_elements(&re, ReleaseMode::CopyBack) else { return };
        let Ok(mut i) = env.get_array_elements(&im, ReleaseMode::CopyBack) else { return };
        transform(&mut r, &mut i, inverse != 0);
    }
}
