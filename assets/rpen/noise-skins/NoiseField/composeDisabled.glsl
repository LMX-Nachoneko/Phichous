#version 100
precision highp float;
varying highp vec2 uv;

uniform sampler2D blockMask;
uniform vec2 screenSize;
const float maskPixelScale = 8.0;

float nfBit(float value, float position) {
    return mod(floor(value / exp2(position)), 2.0);
}

float nfMaskBit(vec2 p, float bit) {


    vec2 msz = max(floor(screenSize / max(maskPixelScale, 1.0)), vec2(1.0));
    vec2 q = (floor(p * msz) + 0.5) / msz;
    float maskWord = floor(texture2D(blockMask, q).r * 255.0 + 0.5);
    return nfBit(maskWord, bit);
}

void main() {
    float dn = nfMaskBit(uv, 2.0);
    vec2 ds = vec2(nfMaskBit(uv, 3.0));
    gl_FragColor = vec4(abs(ds.r * ds.g - dn), ds.g, 0.0, 1.0);
}
