#version 100
precision highp float;

varying vec2 uv;
uniform sampler2D screenTexture;
uniform float time;
uniform float strength;
uniform float frequency;

float rand(vec2 co)
{
    return fract(sin(dot(co.xy ,vec2(12.9898, 78.233))) * 43758.5453);
}

float noise(vec2 pos)
{
    vec2 i = floor(pos);
    vec2 f = fract(pos);


    float a = rand(i);
    float b = rand(i + vec2(1.0, 0.0));
    float c = rand(i + vec2(0.0, 1.0));
    float d = rand(i + vec2(1.0, 1.0));


    vec2 u = f*f*(3.0-2.0*f);

    return (mix(a, b, u.x) + (c - a)* u.y * (1.0 - u.x) + (d - b) * u.x * u.y) * 2.0 - 1.0;
}

const vec2 rectMin = vec2(0.0, 0.0);
const vec2 rectMax = vec2(1.0, 1.0);

void main()
{
	vec4 oriColor = texture2D(screenTexture, uv);



    vec2 noiseCoord = uv * 5.0 + vec2(time * frequency, time * frequency);
    float noiseValue = noise(noiseCoord);


    vec2 newuv = uv + vec2(noiseValue) * strength;

	if (newuv.x >= rectMin.x && newuv.x <= rectMax.x && newuv.y >= rectMin.y && newuv.y <= rectMax.y)
	{
		gl_FragColor = texture2D(screenTexture, newuv);
	}
	else
	{
		gl_FragColor = vec4(0, 0, 0, 1);
	}
	gl_FragColor.a = 1.0;
}
