#version 100
precision highp float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform float time;
uniform vec2 screenSize;
uniform float speedx;
uniform float speedy;
uniform float snowCount;
uniform float size;
uniform vec4 color;

float random(vec2 st) {
    return fract(sin(dot(st.xy, vec2(12.9898, 78.233))) * 43758.5453123);
}

void main() {

    vec4 bgColor = texture2D(screenTexture, uv);


    vec4 snowColor = color;
    bool cover = false;


    for (float i = 0.0; i < snowCount; i++) {

        float xRandom = random(vec2(i, i)) * screenSize.x;
        float yRandom = random(vec2(i, i)) * screenSize.y;


        vec2 snowPos = vec2(
            mod(xRandom + sin(time + i) * speedx * (1.0 + random(vec2(i, i)) / 5.0), screenSize.x),
            mod(screenSize.y - mod(time * speedy + yRandom + i * 30.0, screenSize.y), screenSize.y) * (1.0 + random(vec2(i + 1.0, i + 1.0)) / 5.0)
        );

        float baseSize = size;
        float sizeVariation = 0.004;
        float size = baseSize + sizeVariation * sin(time + i);


        float dist = distance(uv * screenSize, snowPos);


        if (dist < size * screenSize.x) {
            float alpha = smoothstep(size * screenSize.x, 0.0, dist);
            snowColor = mix(snowColor, vec4(1.0, 1.0, 1.0, alpha), alpha);
            cover = true;
        }
    }

    if (cover == true) {

        gl_FragColor = mix(bgColor, snowColor, snowColor.a);
        gl_FragColor.a = 1.0;
    } else {
        gl_FragColor = bgColor;
        gl_FragColor.a = 1.0;
    }
}
