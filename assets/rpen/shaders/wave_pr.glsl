#version 100
precision mediump float;

varying vec2 uv;
uniform sampler2D screenTexture;

uniform float time;
uniform float speed;
uniform vec2 direction;
uniform float frequency;
uniform float amplitude;

const vec2 rectMin = vec2(0.0, 0.0);
const vec2 rectMax = vec2(1.0, 1.0);
vec4 getcolor(vec2 uv)
{
	if (uv.x >= rectMin.x && uv.x <= rectMax.x && uv.y >= rectMin.y && uv.y <= rectMax.y)
		return texture2D(screenTexture, uv);
	else
		return vec4(0, 0, 0, 1);
}

void main() {


    float wave = sin(dot(uv, direction * frequency) + time * speed) * amplitude;


    vec2 distortedTexCoord = vec2(uv.x + wave, uv.y + wave);

    gl_FragColor = getcolor(distortedTexCoord);
	gl_FragColor.a = 1.0;
}
