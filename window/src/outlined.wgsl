// Draws one shape from its outline: a gradient, the rays in it, and a stroke along its inside. The
// corners are worked out in `panels.rs` and `climb.rs`. Without any, it draws the dashes along a
// rounded box instead. Lengths are in the pixels of the still, and colours are mixed as they are stored, as
// the boards were.

struct Shape {
    // Two corners in each.
    corners: array<vec4<f32>, 32>,
    // The colours at the top left and at the bottom right of the gradient, and the stroke's.
    from_colour: vec4<f32>,
    to_colour: vec4<f32>,
    stroke_colour: vec4<f32>,
    // Its alpha is how strongly the rays show.
    ray_colour: vec4<f32>,
    // The two corners that the gradient goes between.
    gradient: vec4<f32>,
    size: vec2<f32>,
    rays_from: vec2<f32>,
    stroke: f32,
    count: u32,
    // 0 for no rays, 1 for spikes that close in, 2 for rays that rise.
    rays: u32,
    alpha: f32,
    // How round the corners of the box are that dashes go along.
    round: f32,
}

@group(1) @binding(0)
var<uniform> shape: Shape;

struct Pixel {
    @location(0) uv: vec2<f32>,
    // The size of the node in pixels of the display.
    @location(4) @interpolate(flat) size: vec2<f32>,
}

const PI = 3.14159265;

fn corner(index: u32) -> vec2<f32> {
    let two = shape.corners[index / 2u];
    return select(two.zw, two.xy, index % 2u == 0u);
}

// How far inside the outline this place lies, or less than nothing outside it.
fn inside(place: vec2<f32>) -> f32 {
    var nearest = 1.0e6;
    var is_inside = false;
    var from_corner = corner(shape.count - 1u);
    for (var index = 0u; index < shape.count; index++) {
        let to_corner = corner(index);
        let edge = to_corner - from_corner;
        let there = place - from_corner;
        let along = clamp(dot(there, edge) / max(dot(edge, edge), 1.0e-6), 0.0, 1.0);
        nearest = min(nearest, length(there - along * edge));
        if ((from_corner.y > place.y) != (to_corner.y > place.y)) {
            let crosses = from_corner.x + edge.x * (place.y - from_corner.y) / edge.y;
            is_inside = is_inside != (place.x < crosses);
        }
        from_corner = to_corner;
    }
    return select(-nearest, nearest, is_inside);
}

// How far inside a ray this place lies, where rays stand all `apart` from one another.
fn in_a_ray(from_the_middle: vec2<f32>, apart: f32, last: f32, begins: f32, widens: f32) -> f32 {
    let angle = atan2(from_the_middle.x, -from_the_middle.y);
    let nearest = clamp(round(angle / apart), -last, last) * apart;
    let far = length(from_the_middle);
    return widens * (far * cos(angle - nearest) - begins) - abs(far * sin(angle - nearest));
}

fn part_covered(inside_by: f32, pixel: f32) -> f32 {
    return clamp(inside_by / pixel + 0.5, 0.0, 1.0);
}

// The part of this place that a dash covers. They begin at the left end of the upper side and go around
// clockwise.
fn dashed(place: vec2<f32>, pixel: f32) -> f32 {
    let radius = shape.round;
    let long = 14.0;
    let each = long + 10.0;
    let half = 0.5 * shape.size - 0.5 * shape.stroke;
    let straight = half - radius;
    let there = place - 0.5 * shape.size;
    let quarter = 0.5 * PI * radius;
    let beyond = abs(there) - straight;
    let off = length(max(beyond, vec2(0.0))) + min(max(beyond.x, beyond.y), 0.0) - radius;
    var along = 0.0;
    if (beyond.x > 0.0 && beyond.y > 0.0) {
        // From the end of the side before this corner.
        let turned = atan2(abs(there.x) - straight.x, abs(there.y) - straight.y) * radius;
        let sides = 2.0 * straight;
        if (there.x > 0.0 && there.y < 0.0) {
            along = sides.x + turned;
        } else if (there.x > 0.0) {
            along = sides.x + quarter + sides.y + (quarter - turned);
        } else if (there.y > 0.0) {
            along = 2.0 * sides.x + 2.0 * quarter + sides.y + turned;
        } else {
            along = 2.0 * sides.x + 3.0 * quarter + 2.0 * sides.y + (quarter - turned);
        }
    } else if (beyond.y > beyond.x) {
        let sides = 2.0 * straight;
        if (there.y < 0.0) {
            along = there.x + straight.x;
        } else {
            along = sides.x + 2.0 * quarter + sides.y + (straight.x - there.x);
        }
    } else {
        let sides = 2.0 * straight;
        if (there.x > 0.0) {
            along = sides.x + quarter + there.y + straight.y;
        } else {
            along = 2.0 * sides.x + 3.0 * quarter + sides.y + (straight.y - there.y);
        }
    }
    let from_its_start = along % each;
    let within = min(from_its_start, long - from_its_start);
    return part_covered(min(0.5 * shape.stroke - abs(off), within), pixel);
}

fn light(stored: vec3<f32>) -> vec3<f32> {
    let low = stored / 12.92;
    let high = pow((stored + 0.055) / 1.055, vec3(2.4));
    return select(high, low, stored <= vec3(0.04045));
}

@fragment
fn fragment(in: Pixel) -> @location(0) vec4<f32> {
    let place = in.uv * shape.size;
    let pixel = shape.size.x / in.size.x;
    if (shape.count == 0u) {
        let covered = dashed(place, pixel);
        return vec4(light(shape.stroke_colour.rgb), shape.alpha * covered);
    }
    let within = inside(place);

    let slope = shape.gradient.zw - shape.gradient.xy;
    let along = dot(place - shape.gradient.xy, slope) / dot(slope, slope);
    var colour = mix(shape.from_colour.rgb, shape.to_colour.rgb, clamp(along, 0.0, 1.0));

    let from_the_middle = place - shape.rays_from;
    var ray = -1.0;
    if (shape.rays == 1u) {
        // Sixteen, drawn in a round picture that is then pressed flat.
        let flat_by = vec2(1.0, 1.0 / 0.52);
        ray = in_a_ray(from_the_middle * flat_by, PI / 8.0, 8.0, 250.0, 54.0 / 950.0);
    } else {
        ray = in_a_ray(from_the_middle, 17.0 * PI / 180.0, 5.0, 0.0, 0.09);
    }
    let lit = clamp(ray / max(fwidth(ray), 1.0e-4) + 0.5, 0.0, 1.0);
    if (shape.rays != 0u) {
        colour = mix(colour, shape.ray_colour.rgb, shape.ray_colour.a * lit);
    }
    if (shape.stroke > 0.0) {
        colour = mix(shape.stroke_colour.rgb, colour, part_covered(within - shape.stroke, pixel));
    }
    return vec4(light(colour), shape.alpha * part_covered(within, pixel));
}
