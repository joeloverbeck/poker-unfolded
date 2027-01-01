// Draws one chip as it is seen from the owner's side of the table, and its shadow under it. Lengths are half a
// chip's width, counted from its middle, x to the right and y down. Colours are mixed as they are stored, as
// the boards were.

struct Look {
    // The ways on the chip's face to its right and to its foot, and the way out of that face.
    right: vec3<f32>,
    down: vec3<f32>,
    up: vec3<f32>,
    // The opening of the pot, in which its shadow falls: its middle, and its half width and height.
    opening: vec4<f32>,
    // How much of the light what lies over it takes away.
    buried: f32,
    // So dark is its shadow where that is drawn without the chip, and 0 where the chip is drawn.
    shadow_alone: f32,
    // How much can be seen of it, from 0 to 1.
    there: f32,
}

@group(1) @binding(0)
var<uniform> look: Look;
@group(1) @binding(1)
var face: texture_2d<f32>;
@group(1) @binding(2)
var face_sampler: sampler;

struct Pixel {
    @location(0) uv: vec2<f32>,
}

const PI = 3.14159265;
// How far the area reaches from the middle.
const DRAWN = 1.3;
const HALF_THICK = 0.16;
// How wide the ink around it is.
const INK = 0.038;

const DOWN = vec3(0.0, -0.854, 0.52);
const TO_THE_EYE = vec3(0.0, 0.52, 0.854);
const LIGHT = vec3(-0.4196, 0.7992, 0.4296);

const INKED = vec3(0.114, 0.051, 0.090);
const SHADOW = vec3(0.078, 0.024, 0.063);

// Each pixel is looked at in so many places across and down.
const LOOKS = 4;

fn light(stored: vec3<f32>) -> vec3<f32> {
    let low = stored / 12.92;
    let high = pow((stored + 0.055) / 1.055, vec3(2.4));
    return select(high, low, stored <= vec3(0.04045));
}

fn stored(light: vec3<f32>) -> vec3<f32> {
    let low = light * 12.92;
    let high = 1.055 * pow(max(light, vec3(0.0)), vec3(1.0 / 2.4)) - 0.055;
    return select(high, low, light <= vec3(0.0031308));
}

// The place in the chip's own directions: to the right, to its foot and out of its face.
fn on_it(it: vec3<f32>) -> vec3<f32> {
    return vec3(dot(it, look.right), dot(it, look.down), dot(it, look.up));
}

struct Seen {
    // Where the chip is met, in its own directions.
    at: vec3<f32>,
    // 0 for nothing, 1 for the face, 2 for the edge.
    part: i32,
}

// What a look from the eye through this place on the still meets of a chip that is so much larger.
fn seen(place: vec2<f32>, larger: f32) -> Seen {
    let radius = 1.0 + larger;
    let half = HALF_THICK + larger;
    let start = on_it(place.x * vec3(1.0, 0.0, 0.0) + place.y * DOWN);
    let way = -on_it(TO_THE_EYE);
    // The face looks to the eye. If it is seen from its side, the edge hides it.
    if (way.z < -0.001) {
        let at = start + way * ((half - start.z) / way.z);
        if (dot(at.xy, at.xy) <= radius * radius) {
            return Seen(at, 1);
        }
    }
    let a = dot(way.xy, way.xy);
    let b = dot(start.xy, way.xy);
    let c = dot(start.xy, start.xy) - radius * radius;
    let root = b * b - a * c;
    if (a > 0.000001 && root >= 0.0) {
        let at = start + way * ((-b - sqrt(root)) / a);
        if (abs(at.z) <= half) {
            return Seen(at, 2);
        }
    }
    return Seen(vec3(0.0), 0);
}

// Where on the face a look through this place comes, as far as its plane goes.
fn on_the_face(place: vec2<f32>) -> vec2<f32> {
    let start = on_it(place.x * vec3(1.0, 0.0, 0.0) + place.y * DOWN);
    let way = -on_it(TO_THE_EYE);
    return (start + way * ((HALF_THICK - start.z) / min(way.z, -0.05))).xy;
}

// How much this part of the edge turns to the eye, and to the light.
fn turned(at: vec2<f32>) -> vec2<f32> {
    let out = normalize(at.x * look.right + at.y * look.down);
    return vec2(dot(out, TO_THE_EYE), dot(out, LIGHT));
}

// From dark over the colour itself to bright.
fn lit(dark: vec3<f32>, plain: vec3<f32>, bright: vec3<f32>, by: f32) -> vec3<f32> {
    return select(mix(plain, bright, by * 2.0 - 1.0), mix(dark, plain, by * 2.0), by < 0.5);
}

fn the_edge(at: vec3<f32>) -> vec3<f32> {
    // Six light blocks, each over so much on either side of its middle.
    const WIDE = 0.2;
    let sixth = PI / 3.0;
    let angle = atan2(at.y, at.x) + 0.5 * PI + 2.0 * PI;
    let past = angle - sixth * floor(angle / sixth);
    let off = min(past, sixth - past);
    let by = clamp(0.30 + 0.55 * turned(at.xy).y, 0.0, 1.0);
    let plum = lit(vec3(0.180, 0.078, 0.141), vec3(0.424, 0.227, 0.345), vec3(0.588, 0.392, 0.502), by);
    let cream = lit(vec3(0.471, 0.384, 0.306), vec3(0.871, 0.796, 0.667), vec3(0.980, 0.933, 0.831), by);
    var colour = select(plum, cream, off < WIDE);
    if (at.z < -0.25 * HALF_THICK) {
        colour = mix(colour, vec3(0.110, 0.039, 0.094), 0.24);
    }
    if (abs(off - WIDE) < 0.011) {
        colour = mix(colour, vec3(0.157, 0.071, 0.125), 0.55);
    }
    return colour;
}

fn the_face(place: vec2<f32>, at: vec3<f32>, right: vec2<f32>, down: vec2<f32>) -> vec3<f32> {
    // The painting reaches a little over the rim.
    const REACH = 1.02;
    let uv = 0.5 + at.xy / (2.0 * REACH);
    let painted = textureSampleGrad(face, face_sampler, uv, right / (2.0 * REACH), down / (2.0 * REACH));
    var colour = stored(painted.rgb);
    let by = dot(look.up, LIGHT);
    // A sheen at the upper left, and less light at the lower right.
    let start = vec2(-0.7, -0.6);
    let across = vec2(1.3, 1.2);
    let along = clamp(dot(place - start, across) / dot(across, across), 0.0, 1.0);
    if (along < 0.5) {
        colour = mix(colour, vec3(1.0, 0.957, 0.863), 0.13 * max(by, 0.0) * (1.0 - 2.0 * along));
    } else {
        colour = mix(colour, vec3(0.157, 0.055, 0.133), 0.16 * (2.0 * along - 1.0));
    }
    let dim = min(0.5, max(0.0, (0.72 - by) * 0.42) + look.buried);
    colour = mix(colour, vec3(0.157, 0.063, 0.141), dim);
    // A bright line where the face meets the edge that is seen.
    if (length(at.xy) > 0.98 && turned(at.xy).x > 0.02) {
        colour = mix(colour, vec3(0.925, 0.808, 0.871), 0.62 - dim);
    }
    return colour;
}

// How dark the shadow under the chip is here.
fn shadow(place: vec2<f32>) -> f32 {
    let to = (place - look.opening.xy) / look.opening.zw;
    if (dot(to, to) > 1.0) {
        return 0.0;
    }
    let away = length((place - vec2(0.0, 0.18)) / vec2(1.24, 0.84));
    let past = clamp((away - 0.47) / 0.515, 0.0, 1.0);
    let dark = select(mix(0.40, 0.0, (past - 0.55) / 0.45), mix(0.62, 0.40, past / 0.55), past < 0.55);
    // The graphics card mixes light, where it takes more to darken as much.
    return 1.0 - pow(1.0 - dark, 2.2);
}

@fragment
fn fragment(in: Pixel) -> @location(0) vec4<f32> {
    let place = (in.uv - 0.5) * 2.0 * DRAWN;
    let right = dpdx(place);
    let down = dpdy(place);
    // How far the looks lie apart on the face. A little more than that keeps it smooth.
    let middle = on_the_face(place);
    let share = 1.4 / f32(LOOKS);
    let face_right = (on_the_face(place + right) - middle) * share;
    let face_down = (on_the_face(place + down) - middle) * share;
    if (look.shadow_alone > 0.0) {
        return vec4(light(SHADOW), look.there * look.shadow_alone * shadow(place));
    }
    var sum = vec3(0.0);
    var met = 0.0;
    for (var i = 0; i < LOOKS * LOOKS; i++) {
        let step = (vec2(f32(i % LOOKS), f32(i / LOOKS)) + 0.5) / f32(LOOKS) - 0.5;
        let here = place + step.x * right + step.y * down;
        let it = seen(here, 0.0);
        if (it.part == 1) {
            sum += the_face(here, it.at, face_right, face_down);
        } else if (it.part == 2) {
            sum += the_edge(it.at);
        } else if (seen(here, INK).part != 0) {
            sum += INKED;
        } else {
            continue;
        }
        met += 1.0;
    }
    let chip = met / f32(LOOKS * LOOKS);
    let under = shadow(place) * (1.0 - chip);
    let alpha = chip + under;
    if (alpha < 0.001) {
        return vec4(0.0);
    }
    let colour = light(sum / max(met, 1.0)) * chip + light(SHADOW) * under;
    return vec4(colour / alpha, look.there * alpha);
}
