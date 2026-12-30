use gtk::{gdk, glib, prelude::*};
use std::cell::Cell;
use std::rc::Rc;
use std::time::Instant;

#[derive(Clone, Copy)]
struct Glide {
    start: Instant,
    from: f64,
    to: f64,
    last: f64,
}

fn destination(value: f64, pending: f64, delta: f64, max: f64) -> f64 {
    let base = if (pending - value) * delta > 0. {
        pending
    } else {
        value
    };
    (base + 92. * delta).clamp(0., max.max(0.))
}

pub fn install(scroll: &gtk::ScrolledWindow) {
    let wheel = gtk::EventControllerScroll::new(gtk::EventControllerScrollFlags::VERTICAL);
    wheel.set_propagation_phase(gtk::PropagationPhase::Capture);
    let motion = Rc::new(Cell::new(None::<Glide>));
    scroll.connect_unmap(glib::clone!(
        #[strong]
        motion,
        move |_| motion.set(None)
    ));
    wheel.connect_scroll(glib::clone!(
        #[weak]
        scroll,
        #[upgrade_or]
        glib::Propagation::Proceed,
        move |controller, _, dy| {
            if controller.unit() != gdk::ScrollUnit::Wheel
                || !scroll.settings().is_gtk_enable_animations()
            {
                motion.set(None);
                return glib::Propagation::Proceed;
            }
            if dy == 0. {
                return glib::Propagation::Proceed;
            }
            let adj = scroll.vadjustment();
            let from = adj.value();
            let previous = motion.get();
            let pending = previous
                .filter(|g| (g.last - from).abs() < 0.5)
                .map_or(from, |g| g.to);
            let to = destination(from, pending, dy, adj.upper() - adj.page_size());
            motion.set(Some(Glide {
                start: Instant::now(),
                from,
                to,
                last: from,
            }));
            if previous.is_none() {
                scroll.add_tick_callback(glib::clone!(
                    #[strong]
                    motion,
                    move |scroll, _| {
                        let Some(mut glide) = motion.get() else {
                            return glib::ControlFlow::Break;
                        };
                        let adj = scroll.vadjustment();
                        if (glide.last - adj.value()).abs() > 0.5 {
                            motion.set(None);
                            return glib::ControlFlow::Break;
                        }
                        let t = (glide.start.elapsed().as_secs_f64() / 0.175).min(1.);
                        let position = glide.to + (glide.from - glide.to) * (1. - t).powi(3);
                        adj.set_value(position);
                        glide.last = adj.value();
                        if t >= 1. || (glide.last - position).abs() > 0.5 {
                            motion.set(None);
                            glib::ControlFlow::Break
                        } else {
                            motion.set(Some(glide));
                            glib::ControlFlow::Continue
                        }
                    }
                ));
            }
            glib::Propagation::Stop
        }
    ));
    scroll.add_controller(wheel);
}

#[cfg(test)]
mod tests {
    use super::destination;
    #[test]
    fn wheel_steps_accumulate_reverse_and_stop_at_edges() {
        assert_eq!(destination(40., 92., 1., 400.), 184.);
        assert_eq!(destination(120., 184., -1., 400.), 28.);
        assert_eq!(destination(0., 0., -1., 400.), 0.);
        assert_eq!(destination(300., 370., 1., 400.), 400.);
        assert_eq!(destination(0., 0., 1., -100.), 0.);
    }
}
