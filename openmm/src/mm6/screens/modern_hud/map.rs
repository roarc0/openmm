//! Sample a square from the live map instead of translating a large child
//! under a rectangular clip. The radius now applies to the actual image.
use bevy::prelude::*;

#[derive(Component, Default)]
pub(crate) struct RoundMap {
    view: Rect,
}

impl RoundMap {
    pub(crate) fn update(
        &mut self,
        node: &mut Node,
        image: &mut ImageNode,
        size: Vec2,
        center: Vec2,
        span: f32,
        texture: Vec2,
    ) {
        self.view = Rect::from_center_size(center, Vec2::splat(span));
        let diameter = (size.min_element() - 4.).max(1.);
        let offset = (size - diameter) * 0.5;
        node.width = Val::Px(diameter);
        node.height = Val::Px(diameter);
        node.left = Val::Px(offset.x);
        node.top = Val::Px(offset.y);
        node.border_radius = BorderRadius::MAX;
        image.rect = Some(Rect::from_corners(self.view.min * texture, self.view.max * texture));
    }

    pub(crate) fn marker(&self, location: Vec2) -> Option<Vec2> {
        let local = (location - self.view.min) / self.view.size();
        (local.distance_squared(Vec2::splat(0.5)) < 0.25).then_some(local)
    }
}

pub(crate) fn decoration() -> impl Bundle {
    (
        RoundMap::default(),
        BackgroundColor(Color::srgb(0.09, 0.07, 0.055)),
        Outline::new(Val::Px(2.), Val::ZERO, Color::srgb(0.58, 0.44, 0.24)),
    )
}
