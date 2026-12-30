use gtk::prelude::*;
use gtk::subclass::prelude::*;
use gtk::{cairo, glib, graphene};

mod imp {
    use super::*;

    #[derive(Default)]
    pub struct CatalogLayer;

    #[glib::object_subclass]
    impl ObjectSubclass for CatalogLayer {
        const NAME: &'static str = "ProBloxCatalogLayer";
        type Type = super::CatalogLayer;
        type ParentType = gtk::Widget;

        fn class_init(class: &mut Self::Class) {
            class.set_layout_manager_type::<gtk::BinLayout>();
        }
    }

    impl ObjectImpl for CatalogLayer {
        fn dispose(&self) {
            if let Some(child) = self.obj().first_child() {
                child.unparent();
            }
        }
    }

    impl WidgetImpl for CatalogLayer {
        fn snapshot(&self, snapshot: &gtk::Snapshot) {
            let widget = self.obj();
            let Some(child) = widget.first_child() else {
                return;
            };
            let scene = gtk::Snapshot::new();
            widget.snapshot_child(&child, &scene);
            let Some(node) = scene.to_node() else { return };
            let (width, height) = (widget.width(), widget.height());
            let scale = widget.scale_factor();
            if width <= 0
                || height <= 0
                || i64::from(width) * i64::from(height) * i64::from(scale).pow(2) > 10_000_000
            {
                snapshot.append_node(&node);
                return;
            }
            let Ok(surface) =
                cairo::ImageSurface::create(cairo::Format::ARgb32, width * scale, height * scale)
            else {
                snapshot.append_node(&node);
                return;
            };
            surface.set_device_scale(scale.into(), scale.into());
            let Ok(context) = cairo::Context::new(&surface) else {
                snapshot.append_node(&node);
                return;
            };
            node.draw(&context);
            drop(context);
            let output =
                snapshot.append_cairo(&graphene::Rect::new(0., 0., width as f32, height as f32));
            let _ = output.set_source_surface(&surface, 0., 0.);
            let _ = output.paint();
        }
    }
}

glib::wrapper! {
    pub struct CatalogLayer(ObjectSubclass<imp::CatalogLayer>)
        @extends gtk::Widget,
        @implements gtk::Accessible, gtk::Buildable, gtk::ConstraintTarget;
}

pub fn wrap(child: &impl IsA<gtk::Widget>) -> CatalogLayer {
    let layer: CatalogLayer = glib::Object::new();
    child.set_parent(&layer);
    layer
}
