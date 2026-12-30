// Draws one shape from its outline: a gradient, a stroke along its inside and a line after that, or the
// picture of a painted piece whose frame goes along the outline. The corners are worked out in `panels.rs`
// and `climb.rs`. Without any, it draws the dashes along a rounded box instead. Lengths are in the pixels of
// the still, and colours are mixed as they are stored, as the boards were.

struct Shape {
    // Two corners in each.
    corners: array<vec4<f32>, 64>,
    // The colours at the top left and at the bottom right of the gradient, the stroke's, and that of the
    // line that follows on it.
    from_colour: vec4<f32>,
    to_colour: vec4<f32>,
    stroke_colour: vec4<f32>,
    line_colour: vec4<f32>,
    // The two corners that the gradient goes between.
    gradient: vec4<f32>,
    // A bit for each corner from which a torn edge goes on to the next.
    torn: vec4<u32>,
    size: vec2<f32>,
    // How far the frame of the painted piece reaches in, in its own pixels.
    frame: vec2<f32>,
    // How wide the stroke and the line are.
    stroke: f32,
    line: f32,
    count: u32,
    // How large the painted piece is drawn. 0 if there is none.
    scale: f32,
    alpha: f32,
    // How round the corners of the box are that dashes go along.
    round: f32,
}

@group(1) @binding(0)
var<uniform> shape: Shape;
@group(1) @binding(1)
var picture: texture_2d<f32>;
@group(1) @binding(2)
var picture_sampler: sampler;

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

fn is_torn(index: u32) -> bool {
    return ((shape.torn[index / 32u] >> (index % 32u)) & 1u) == 1u;
}

// Whether two places lie on the same side of the line through two corners.
fn are_on_one_side(place: vec2<f32>, other: vec2<f32>, one: vec2<f32>, two: vec2<f32>) -> bool {
    let across = vec2(one.y - two.y, two.x - one.x);
    return dot(place - one, across) * dot(other - one, across) > 0.0;
}

struct Within {
    // How far inside the outline this place lies, or less than nothing outside it.
    outline: f32,
    // The way to the nearest edge that is not torn. A torn edge beside that one cuts straight through what
    // goes along it.
    to_the_frame: vec2<f32>,
}

fn within_the_outline(place: vec2<f32>) -> Within {
    var nearest = 1.0e6;
    var to_the_frame = vec2(1.0e6, 0.0);
    var is_inside = false;
    var before = shape.count - 1u;
    var from_corner = corner(before);
    for (var index = 0u; index < shape.count; index++) {
        let to_corner = corner(index);
        let edge = to_corner - from_corner;
        let there = place - from_corner;
        let along = clamp(dot(there, edge) / max(dot(edge, edge), 1.0e-6), 0.0, 1.0);
        let way = along * edge - there;
        nearest = min(nearest, length(way));
        if (!is_torn(before)) {
            let one_before = select(before, shape.count, before == 0u) - 1u;
            var from_here = 0.0;
            var to_here = 1.0;
            var is_cut_off = false;
            if (is_torn(one_before)) {
                from_here = -1.0e6;
                is_cut_off = !are_on_one_side(place, to_corner, corner(one_before), from_corner);
            }
            if (is_torn(index)) {
                to_here = 1.0e6;
                let after = corner((index + 1u) % shape.count);
                is_cut_off = is_cut_off || !are_on_one_side(place, from_corner, to_corner, after);
            }
            let along = clamp(dot(there, edge) / max(dot(edge, edge), 1.0e-6), from_here, to_here);
            let way = along * edge - there;
            if (!is_cut_off && length(way) < length(to_the_frame)) {
                to_the_frame = way;
            }
        }
        if ((from_corner.y > place.y) != (to_corner.y > place.y)) {
            let crosses = from_corner.x + edge.x * (place.y - from_corner.y) / edge.y;
            is_inside = is_inside != (place.x < crosses);
        }
        from_corner = to_corner;
        before = index;
    }
    return Within(select(-nearest, nearest, is_inside), to_the_frame);
}

// The light of the painted piece here. Its middle is stretched over the whole shape, and along each edge
// goes the frame of the side that this edge faces.
fn painted(place: vec2<f32>, to_the_frame: vec2<f32>, pixel: f32) -> vec3<f32> {
    let whole = vec2<f32>(textureDimensions(picture));
    let middle = mix(shape.frame, whole - shape.frame, clamp(place / shape.size, vec2(0.0), vec2(1.0)));
    // Its outermost pixels are half clear.
    let deep = length(to_the_frame) / shape.scale + 1.5;
    let beside = select(vec2(deep), whole - deep, to_the_frame > vec2(0.0));
    // Around a curve the frame of one side goes over into that of the next.
    let ways = to_the_frame * to_the_frame + 1.0e-6;
    let turned = ways.y / (ways.x + ways.y);
    let copy = max(log2(pixel / shape.scale), 0.0);
    let of_the_middle = textureSampleLevel(picture, picture_sampler, middle / whole, copy).rgb;
    let of_a_side = textureSampleLevel(picture, picture_sampler, vec2(beside.x, middle.y) / whole, copy).rgb;
    let of_a_level = textureSampleLevel(picture, picture_sampler, vec2(middle.x, beside.y) / whole, copy).rgb;
    let of_the_frame = mix(of_a_side, of_a_level, turned);
    let frame = min(shape.frame.x, shape.frame.y);
    return mix(of_the_frame, of_the_middle, smoothstep(0.55 * frame, frame, deep));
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
    let within = within_the_outline(place);
    let covered = part_covered(within.outline, pixel);
    if (shape.scale > 0.0) {
        return vec4(painted(place, within.to_the_frame, pixel), shape.alpha * covered);
    }

    let slope = shape.gradient.zw - shape.gradient.xy;
    let along = dot(place - shape.gradient.xy, slope) / dot(slope, slope);
    var colour = mix(shape.from_colour.rgb, shape.to_colour.rgb, clamp(along, 0.0, 1.0));

    let from_the_edge = length(within.to_the_frame);
    if (shape.line > 0.0) {
        let beyond = from_the_edge - shape.stroke - shape.line;
        colour = mix(shape.line_colour.rgb, colour, part_covered(beyond, pixel));
    }
    if (shape.stroke > 0.0) {
        let beyond = from_the_edge - shape.stroke;
        colour = mix(shape.stroke_colour.rgb, colour, part_covered(beyond, pixel));
    }
    return vec4(light(colour), shape.alpha * covered);
}
