#version 100
precision mediump float;

varying vec2 uv;

uniform sampler2D screenTexture;

uniform vec2 lightpos;
uniform float exposure;
uniform float decay;
uniform float density;
uniform float weight;

const vec2 rectMin = vec2(0.0, 0.0);
const vec2 rectMax = vec2(1.0, 1.0);
vec4 getcolor(vec2 uv)
{
	if (uv.x >= rectMin.x && uv.x <= rectMax.x && uv.y >= rectMin.y && uv.y <= rectMax.y)
		return texture2D(screenTexture, uv);
	else
		return vec4(0.0, 0.0, 0.0, 1.0);
}

void main()
{

    vec4 color = texture2D(screenTexture, uv);


    vec2 deltaTexCoord = uv - lightpos;


    float illuminationDecay = 1.0;
    vec4 godRays = vec4(0.0);


    const int samples = 100;

	vec2 _uv = uv;

    for (int i = 0; i < samples; i++)
    {

        _uv -= deltaTexCoord * density;
        vec4 sampleColor = getcolor(_uv);


        sampleColor *= illuminationDecay * weight;


        godRays += sampleColor;


        illuminationDecay *= decay;
    }


    color += godRays * exposure;

    gl_FragColor = color;
	gl_FragColor.a = 1.0;
}
