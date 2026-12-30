#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;

uniform vec4 fogColor;
uniform float fogStart;
uniform float fogEnd;
uniform float time;

void main() {

    vec4 color = texture2D(screenTexture, uv);


    float fogFactor = clamp((fogEnd - uv.y) / (fogEnd - fogStart), 0.0, 1.0);


    vec4 finalColor = mix(fogColor, color, fogFactor);

    gl_FragColor = vec4(finalColor.rgb, 1.0);
}
