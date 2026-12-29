use crate::state::AppState;
use adw::prelude::*;
use adw::subclass::prelude::*;
use gtk::{glib, graphene, gsk};
use std::cell::{Cell, OnceCell, RefCell};

const DURATION_IN_MILLISECONDS: u32 = 450;
const SHUTTER_IN_MILLISECONDS: f64 = 8.0;
const SPEED_AT_THE_START: f64 = 5.0;
const SLOWDOWN_OF_EASE_OUT_QUINT: f64 = 0.8;
const SMALLEST_VISIBLE_SMEAR: f64 = 2.0;
const LARGEST_GAP_BETWEEN_COPIES: f64 = 6.0;
const MOST_COPIES: usize = 8;
const SOFTENING: f64 = 0.6;

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct WorkspaceSlide {
        pub(super) pages: OnceCell<adw::ViewStack>,
        pub(super) animation: OnceCell<adw::TimedAnimation>,
        pub(super) progress: Cell<f64>,
        pub(super) direction: Cell<f64>,
        pub(super) position: Cell<u32>,
        pub(super) drift: Cell<(f64, f64)>,
        pub(super) state: OnceCell<AppState>,
        pub(super) waiting: RefCell<Option<gtk::TickCallbackId>>,
        pub(super) leaving: RefCell<Option<gsk::RenderNode>>,
        pub(super) page: RefCell<Option<gsk::RenderNode>>,
        pub(super) pictures: RefCell<Option<(gsk::RenderNode, gsk::RenderNode)>>,
        pub(super) last_drawn: RefCell<Option<gsk::RenderNode>>,
    }

    #[glib::object_subclass]
    impl ObjectSubclass for WorkspaceSlide {
        const NAME: &'static str = "XylarBloxWorkspaceSlide";
        type Type = super::WorkspaceSlide;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for WorkspaceSlide {
        fn dispose(&self) {
            if let Some(pages) = self.pages.get() {
                pages.unparent();
            }
        }
    }

    impl WidgetImpl for WorkspaceSlide {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let Some(pages) = self.pages.get() else {
                return;
            };
            let slide = self.obj();
            if cfg!(windows) {
                let offset = self.direction.get() * (1.0 - self.progress.get()) * 24.;
                snapshot.save();
                snapshot.translate(&graphene::Point::new(offset.round() as f32, 0.));
                slide.snapshot_child(pages, snapshot);
                snapshot.restore();
                return;
            }
            let page = gtk::Snapshot::new();
            slide.snapshot_child(pages, &page);
            let page = page.to_node();
            let width = f64::from(slide.width());
            let travelled = self.progress.get();
            let smear = smear_length(travelled, width);
            let frame = gtk::Snapshot::new();
            let leaving = self.leaving.borrow();
            if let Some(leaving) = &*leaving {
                let pictures = self.pictures.borrow();
                let (leaving, arriving) = match &*pictures {
                    Some((leaving, arriving)) if smear >= SMALLEST_VISIBLE_SMEAR => {
                        (Some(leaving), Some(arriving))
                    }
                    _ => (Some(leaving), page.as_ref()),
                };
                let direction = self.direction.get();
                append_moved(&frame, leaving, -direction * travelled * width);
                append_moved(&frame, arriving, direction * (1.0 - travelled) * width);
            } else {
                append_moved(&frame, page.as_ref(), 0.0);
            }
            let drawn = frame.to_node();
            if let Some(drawn) = &drawn {
                if leaving.is_some() && self.pictures.borrow().is_some() {
                    append_smeared(snapshot, drawn, smear);
                } else {
                    snapshot.append_node(drawn);
                }
            }
            self.page.replace(page);
            self.last_drawn.replace(drawn);
        }
    }
}

glib::wrapper! {
    pub struct WorkspaceSlide(ObjectSubclass<imp::WorkspaceSlide>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

fn smear_length(progress: f64, width: f64) -> f64 {
    let speed = SPEED_AT_THE_START * (1.0 - progress).max(0.0).powf(SLOWDOWN_OF_EASE_OUT_QUINT);
    speed * width * SHUTTER_IN_MILLISECONDS / f64::from(DURATION_IN_MILLISECONDS)
}

fn append_moved(snapshot: &gtk::Snapshot, node: Option<&gsk::RenderNode>, distance: f64) {
    if let Some(node) = node {
        snapshot.save();
        snapshot.translate(&graphene::Point::new(distance as f32, 0.0));
        snapshot.append_node(node);
        snapshot.restore();
    }
}

fn copies_for(smear: f64) -> usize {
    ((smear / LARGEST_GAP_BETWEEN_COPIES).ceil() as usize)
        .next_power_of_two()
        .clamp(2, MOST_COPIES)
}

fn append_smeared(snapshot: &gtk::Snapshot, drawn: &gsk::RenderNode, smear: f64) {
    if smear < SMALLEST_VISIBLE_SMEAR {
        snapshot.append_node(drawn);
        return;
    }
    let copies = copies_for(smear);
    let gap = smear / (copies - 1) as f64;
    let needs_softening = gap > LARGEST_GAP_BETWEEN_COPIES;
    if needs_softening {
        snapshot.push_blur(gap * SOFTENING);
    }
    append_average_of_copies(snapshot, drawn, -smear / 2.0, gap, copies);
    if needs_softening {
        snapshot.pop();
    }
}

fn append_average_of_copies(
    snapshot: &gtk::Snapshot,
    drawn: &gsk::RenderNode,
    offset: f64,
    gap: f64,
    copies: usize,
) {
    if copies == 1 {
        snapshot.save();
        snapshot.translate(&graphene::Point::new(offset as f32, 0.0));
        snapshot.append_node(drawn);
        snapshot.restore();
        return;
    }
    let half = copies / 2;
    snapshot.push_cross_fade(0.5);
    append_average_of_copies(snapshot, drawn, offset, gap, half);
    snapshot.pop();
    append_average_of_copies(snapshot, drawn, offset + gap * half as f64, gap, half);
    snapshot.pop();
}

pub fn workspace_slide(pages: &adw::ViewStack, state: &AppState) -> WorkspaceSlide {
    let slide: WorkspaceSlide = glib::Object::builder()
        .property("overflow", gtk::Overflow::Hidden)
        .build();
    pages.set_parent(&slide);
    let inner = slide.imp();
    inner.position.set(position_of_visible_page(pages));
    inner
        .state
        .set(state.clone())
        .expect("the state is set only here");
    inner
        .pages
        .set(pages.clone())
        .expect("the pages are set only here");
    inner
        .animation
        .set(slide_animation(&slide))
        .expect("the animation is set only here");
    pages.connect_visible_child_notify(glib::clone!(
        #[weak]
        slide,
        move |pages| slide.move_to(position_of_visible_page(pages))
    ));
    slide
}

impl WorkspaceSlide {
    fn move_to(&self, position: u32) {
        let inner = self.imp();
        let earlier = inner.position.replace(position);
        if earlier == position {
            return;
        }
        inner
            .direction
            .set(if position > earlier { 1.0 } else { -1.0 });
        if cfg!(windows) {
            if let Some(animation) = inner.animation.get() {
                animation.reset();
                animation.play();
            }
            return;
        }
        if let Some(state) = inner.state.get() {
            let last = inner.pages.get().map_or(0, |pages| pages.pages().n_items());
            let destination = f64::from(position) / f64::from(last.saturating_sub(1).max(1));
            inner.drift.set((state.page_position(), destination));
        }
        inner.pictures.take();
        inner.leaving.replace(inner.last_drawn.take());
        if let Some(animation) = inner.animation.get() {
            animation.reset();
            self.play_once_the_page_is_drawn(animation);
        }
    }

    fn take_pictures(&self) {
        let inner = self.imp();
        let leaving = inner
            .leaving
            .borrow()
            .as_ref()
            .and_then(|node| self.picture_of(node));
        let arriving = inner
            .page
            .borrow()
            .as_ref()
            .and_then(|node| self.picture_of(node));
        inner.pictures.replace(leaving.zip(arriving));
    }

    fn picture_of(&self, node: &gsk::RenderNode) -> Option<gsk::RenderNode> {
        let renderer = self.native()?.renderer()?;
        let area = graphene::Rect::new(0.0, 0.0, self.width() as f32, self.height() as f32);
        let picture = renderer.render_texture(node, Some(&area));
        Some(gsk::TextureNode::new(&picture, &area).upcast())
    }

    fn play_once_the_page_is_drawn(&self, animation: &adw::TimedAnimation) {
        self.queue_draw();
        let is_drawn = Cell::new(false);
        let waiting = self.add_tick_callback(glib::clone!(
            #[weak]
            animation,
            #[upgrade_or]
            glib::ControlFlow::Break,
            move |slide, _| {
                if is_drawn.replace(true) {
                    slide.take_pictures();
                    animation.play();
                    return glib::ControlFlow::Break;
                }
                glib::ControlFlow::Continue
            }
        ));
        if let Some(earlier) = self.imp().waiting.replace(Some(waiting)) {
            earlier.remove();
        }
    }
}

fn slide_animation(slide: &WorkspaceSlide) -> adw::TimedAnimation {
    let target = adw::CallbackAnimationTarget::new(glib::clone!(
        #[weak]
        slide,
        move |progress| {
            let inner = slide.imp();
            inner.progress.set(progress);
            if let Some(state) = inner.state.get() {
                let (from, to) = inner.drift.get();
                state.set_page_position(from + (to - from) * progress);
            }
            slide.queue_draw();
        }
    ));
    let animation = adw::TimedAnimation::builder()
        .widget(slide)
        .value_from(0.0)
        .value_to(1.0)
        .duration(if cfg!(windows) {
            135
        } else {
            DURATION_IN_MILLISECONDS
        })
        .easing(if cfg!(windows) {
            adw::Easing::EaseOutCubic
        } else {
            adw::Easing::EaseOutQuint
        })
        .target(&target)
        .build();
    animation.connect_done(glib::clone!(
        #[weak]
        slide,
        move |_| {
            slide.imp().leaving.take();
            slide.imp().pictures.take();
            slide.queue_draw();
        }
    ));
    animation
}

fn position_of_visible_page(pages: &adw::ViewStack) -> u32 {
    let visible = pages.visible_child();
    pages
        .pages()
        .iter::<adw::ViewStackPage>()
        .flatten()
        .position(|page| Some(page.child()) == visible)
        .unwrap_or_default() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_smear_is_strongest_at_the_start_and_gone_at_the_end() {
        let lengths = [0.0, 0.5, 0.9, 1.0].map(|progress| smear_length(progress, 1200.0));
        assert!(lengths.is_sorted_by(|earlier, later| earlier > later));
        assert!(lengths[0] > SMALLEST_VISIBLE_SMEAR);
        assert_eq!(lengths[3], 0.0);
    }

    #[test]
    fn longer_smears_use_more_copies_up_to_a_limit() {
        assert_eq!(
            [3.0, 20.0, 40.0, 900.0].map(copies_for),
            [2, 4, 8, MOST_COPIES]
        );
    }
}
