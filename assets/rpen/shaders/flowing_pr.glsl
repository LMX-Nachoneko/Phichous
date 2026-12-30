#version 100
precision mediump float;

uniform sampler2D screenTexture;
uniform float time;
uniform vec2 screenSize;

varying vec2 uv;

uniform float speed;
uniform float power;
uniform float width;
uniform vec4 color;
uniform vec2 direction;

void main() {
    vec3 lightColor = color.rgb;
    float lightPos = mod(time * speed, 1.0);
    float halfWidth = width / 2.0;

    float dist = abs(dot(uv - vec2(lightPos, lightPos), direction));

    float intensity = smoothstep(halfWidth, 0.0, dist) * power;

    vec4 texColor = texture2D(screenTexture, uv);

    vec3 resultColor = texColor.rgb + lightColor * intensity;

    gl_FragColor = vec4(clamp(resultColor, 0.0, 1.0), 1.0);
}
