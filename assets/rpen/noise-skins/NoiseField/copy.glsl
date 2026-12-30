#version 100
precision highp float;
varying highp vec2 uv;

uniform sampler2D mainTex;

void main() {
    vec2 p = uv;

    gl_FragColor = texture2D(mainTex, p);
}
