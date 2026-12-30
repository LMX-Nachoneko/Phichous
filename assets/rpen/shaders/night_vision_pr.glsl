#version 100
precision highp float;

varying vec2 uv;

uniform sampler2D screenTexture;
uniform vec2 screenSize;
uniform float time;
uniform float power;

float random(vec2 uv) {
    return fract(sin(dot(uv.xy, vec2(12.9898, 78.233))) * 43758.5453123);
}

void main() {
    vec2 uv = uv;
    vec4 color = texture2D(screenTexture, uv);


    float gray = dot(color.rgb, vec3(0.299, 0.587, 0.114));


    vec3 nightVisionColor = vec3(0.1, 1.0, 0.1) * gray;


    float noise = random(uv + time * 0.1);
    nightVisionColor += noise * 0.1;


    nightVisionColor = clamp(nightVisionColor * power, 0.0, 1.0);


    vec2 center = vec2(0.5, 0.5);
    float dist = distance(uv, center);


    float vignette = smoothstep(0.4, 0.8, dist);


    nightVisionColor *= (1.0 - vignette * 0.8);


    gl_FragColor = vec4(nightVisionColor, 1.0);
}
