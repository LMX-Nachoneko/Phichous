#version 100
precision mediump float;

uniform float direction;

uniform float progress;

uniform sampler2D screenTexture;

varying vec2 uv;

void main() {
    vec2 uvCoord = uv;

	if (direction == 0.0) {


		float adjusted_x;

		if (progress < 0.5) {
			adjusted_x = 0.5 + (uvCoord.x - 0.5) / (0.5 - progress);
		} else if (progress == 0.5) {
			adjusted_x = (uvCoord.x < 0.5) ? -1.0 / 0.0 : 1.0 / 0.0;
		} else {
			adjusted_x = mix(0.5 + (uvCoord.x - 0.5) / (0.5 - progress), 1.0 - uvCoord.x, (progress - 0.5) * 2.0);
		}

		uvCoord.x = mix(uvCoord.x, adjusted_x, progress);
    } else {


		float adjusted_y;

		if (progress < 0.5) {
			adjusted_y = 0.5 + (uvCoord.y - 0.5) / (0.5 - progress);
		} else if (progress == 0.5) {
			adjusted_y = (uvCoord.y < 0.5) ? -1.0 / 0.0 : 1.0 / 0.0;
		} else {
			adjusted_y = mix(0.5 + (uvCoord.y - 0.5) / (0.5 - progress), 1.0 - uvCoord.y, (progress - 0.5) * 2.0);
		}

		uvCoord.y = mix(uvCoord.y, adjusted_y, progress);
    }

	vec4 color = texture2D(screenTexture, uvCoord);
	gl_FragColor = color;
	gl_FragColor.a = 1.0;
}
