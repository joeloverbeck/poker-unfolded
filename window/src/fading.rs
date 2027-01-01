//! What can be seen only in part, as it comes or goes. The engine has nothing for a box with all that is drawn in
//! it, so every picture, word, fill, line, outline, shadow and chip at rest there gets as faint. Chips that move are
//! made faint by [`tossed`](crate::tossed).

use bevy::prelude::*;

use crate::chip;
use crate::outlined::{self, Outlined};

/// How much can be seen of this and of everything drawn in it, from 0 to 1. Of something in it that has its own,
/// both count.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct There(pub f32);

/// How opaque what is drawn here is when all of it can be seen.
#[derive(Component, Clone)]
pub struct AtFull {
    picture: f32,
    words: f32,
    under_words: f32,
    line: f32,
    fill: f32,
    border: Option<BorderColor>,
    shadows: Vec<f32>,
}

type Drawn<'a> = (
    Option<&'a AtFull>,
    Option<&'a mut ImageNode>,
    Option<&'a mut TextColor>,
    Option<&'a mut TextShadow>,
    Option<&'a mut Outline>,
    Option<&'a mut BackgroundColor>,
    Option<&'a mut BorderColor>,
    Option<&'a mut BoxShadow>,
);

/// Makes everything as faint as it shall be by now.
pub fn fade(
    mut commands: Commands,
    faint: Query<(Entity, &There)>,
    (lies_in, holds): (Query<&ChildOf>, Query<&Children>),
    mut drawn: Query<Drawn>,
    outlined: Query<(&outlined::Outline, &MaterialNode<Outlined>)>,
    chips: Query<&MaterialNode<chip::Paint>, With<chip::AtRest>>,
    (mut shapes, mut paints): (ResMut<Assets<Outlined>>, ResMut<Assets<chip::Paint>>),
) {
    for (thing, _) in &faint {
        let around = std::iter::once(thing).chain(lies_in.iter_ancestors(thing));
        let there = around.filter_map(|it| faint.get(it).ok());
        let there: f32 = there.map(|(_, it)| it.0).product();
        let mut left = vec![thing];
        while let Some(part) = left.pop() {
            let inside = holds.get(part).into_iter().flatten();
            left.extend(inside.filter(|it| !faint.contains(**it)));
            if let Ok((outline, shape)) = outlined.get(part) {
                outlined::fade(&mut shapes, shape, there * outline.1.alpha);
            }
            if let Ok(chip) = chips.get(part) {
                chip::fade(&mut paints, chip, there);
            }
            let Ok((full, picture, words, under_words, line, fill, border, shadows)) =
                drawn.get_mut(part)
            else {
                continue;
            };
            let full = match full {
                Some(full) => full.clone(),
                None if there == 1.0 => continue,
                None => {
                    let full = AtFull {
                        picture: picture.as_ref().map_or(0.0, |it| it.color.alpha()),
                        words: words.as_ref().map_or(0.0, |it| it.alpha()),
                        under_words: under_words.as_ref().map_or(0.0, |it| it.color.alpha()),
                        line: line.as_ref().map_or(0.0, |it| it.color.alpha()),
                        fill: fill.as_ref().map_or(0.0, |it| it.0.alpha()),
                        border: border.as_ref().map(|it| **it),
                        shadows: shadows
                            .iter()
                            .flat_map(|it| it.iter().map(|it| it.color.alpha()))
                            .collect(),
                    };
                    commands.entity(part).insert(full.clone());
                    full
                }
            };
            if let Some(mut it) = picture {
                it.color.set_alpha(there * full.picture);
            }
            if let Some(mut it) = words {
                it.set_alpha(there * full.words);
            }
            if let Some(mut it) = under_words {
                it.color.set_alpha(there * full.under_words);
            }
            if let Some(mut it) = line {
                it.color.set_alpha(there * full.line);
            }
            if let Some(mut it) = fill {
                it.0.set_alpha(there * full.fill);
            }
            if let Some((mut it, full)) = border.zip(full.border) {
                let faint = |side: Color| side.with_alpha(there * side.alpha());
                *it = BorderColor {
                    top: faint(full.top),
                    right: faint(full.right),
                    bottom: faint(full.bottom),
                    left: faint(full.left),
                };
            }
            if let Some(mut it) = shadows {
                for (shadow, full) in it.iter_mut().zip(full.shadows) {
                    shadow.color.set_alpha(there * full);
                }
            }
        }
    }
}
