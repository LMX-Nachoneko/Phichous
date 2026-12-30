#version 100
precision mediump float;

varying vec2 uv;
uniform float time;
uniform vec2 screenSize;
uniform sampler2D screenTexture;

void main() {
    vec2 uvCoord = uv;
    vec4 color = texture2D(screenTexture, uvCoord);


    float wave = sin(uvCoord.y * 10.0 + time * 5.0) * 0.01;
    uvCoord.x += wave;


    vec3 underwaterColor = vec3(0.0, 0.4, 0.6);
    color.rgb = mix(color.rgb, underwaterColor, 0.4);


    float blur = sin(time * 1.5) * 0.005;
    uvCoord += vec2(blur, blur);

    vec4 blurColor = texture2D(screenTexture, uvCoord) * 0.9;
    color = mix(color, blurColor, 0.5);


    gl_FragColor = color;
    gl_FragColor.a = 1.0;
}
