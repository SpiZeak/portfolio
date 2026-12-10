//! Shared components: layout chrome, section views, icons, and primitives.

mod icons;
pub use icons::{Icon, IconName};

mod primitives;
pub use primitives::{ActionLink, ActionVariant, SectionHeader};

mod page_meta;
pub use page_meta::PageMeta;

mod navbar;
pub use navbar::Navbar;

mod hero;
pub use hero::Hero;

mod devwp;
pub use devwp::DevWpSpotlight;

mod groups;
pub use groups::GroupsSection;

mod projects;
pub use projects::ProjectList;

mod gallery;
pub use gallery::DeviceGallery;

mod notes;
pub use notes::NotesSection;

mod stack;
pub use stack::StackSection;

mod footer;
pub use footer::Footer;
