use crate::state::AppState;
use gtk::{
    gdk,
    gdk_pixbuf::{Colorspace, InterpType, Pixbuf},
    glib, graphene, gsk,
    prelude::*,
};
use std::cell::RefCell;
use std::collections::VecDeque;

fn soften(texture: &gdk::Texture) -> Option<gdk::Texture> {
    let (width, height) = (texture.width(), texture.height());
    if !(1..=4096).contains(&width) || !(1..=4096).contains(&height) {
        return None;
    }
    let stride = width * 4;
    let mut pixels = vec![0; (height * stride) as usize];
    texture.download(&mut pixels, stride as usize);
    let source = Pixbuf::from_bytes(
        &glib::Bytes::from_owned(pixels),
        Colorspace::Rgb,
        true,
        8,
        width,
        height,
        stride,
    );
    let small = source.scale_simple(42, 24, InterpType::Bilinear)?;
    let smooth = small.scale_simple(168, 96, InterpType::Bilinear)?;
    Some(
        gdk::MemoryTexture::new(
            smooth.width(),
            smooth.height(),
            gdk::MemoryFormat::B8g8r8a8Premultiplied,
            &smooth.read_pixel_bytes(),
            smooth.rowstride() as usize,
        )
        .upcast(),
    )
}

pub fn follow_artwork(hero: &gtk::Picture, state: &AppState) {
    let cache = RefCell::new(VecDeque::<(glib::WeakRef<gdk::Texture>, gdk::Texture)>::new());
    hero.connect_paintable_notify(glib::clone!(
        #[weak]
        state,
        move |hero| {
            let glass = hero
                .paintable()
                .and_downcast::<gdk::Texture>()
                .and_then(|texture| {
                    let mut cache = cache.borrow_mut();
                    if let Some((_, soft)) = cache
                        .iter()
                        .find(|(key, _)| key.upgrade().as_ref() == Some(&texture))
                    {
                        return Some(soft.clone());
                    }
                    let soft = soften(&texture)?;
                    if cache.len() >= 24 {
                        cache.pop_front();
                    }
                    cache.push_back((texture.downgrade(), soft.clone()));
                    Some(soft)
                });
            state.set_property("home-frost", glass);
        }
    ));
}

pub fn draw(widget: &gtk::Widget, snapshot: &gtk::Snapshot, texture: &gdk::Texture) {
    let mut parent = widget.parent();
    while let Some(scene) = parent {
        if scene.has_css_class("problox-frame") {
            let Some(bounds) = widget.compute_bounds(&scene) else {
                return;
            };
            let (w, h) = (scene.width() as f32, scene.height() as f32);
            let (tw, th) = (texture.width() as f32, texture.height() as f32);
            let scale = (w / tw).max(h / th);
            let area = graphene::Rect::new(
                (w - tw * scale) * 0.5 - bounds.x(),
                (h - th * scale) * 0.5 - bounds.y(),
                tw * scale,
                th * scale,
            );
            let local = graphene::Rect::new(0., 0., widget.width() as f32, widget.height() as f32);
            snapshot.push_rounded_clip(&gsk::RoundedRect::from_rect(
                local,
                local.height().min(local.width()) / 2.,
            ));
            snapshot.append_texture(texture, &area);
            snapshot.pop();
            break;
        }
        parent = scene.parent();
    }
}
