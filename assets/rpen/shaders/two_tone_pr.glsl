#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;

uniform vec4 color1;
uniform vec4 color2;
uniform float threshold;

void main() {
    vec4 texColor = texture2D(screenTexture, uv);
    float brightness = dot(texColor.rgb, vec3(0.299, 0.587, 0.114));

    vec4 finalColor = brightness < threshold ? color1 : color2;

    gl_FragColor = vec4(finalColor.rgb, 1.0);
}
