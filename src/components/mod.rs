//! Shared components: layout chrome, section views, icons, and primitives.

mod icons;
pub use icons::{Icon, IconName};

mod tech_icons;

mod primitives;
pub use primitives::{ActionLink, ActionVariant, PageHeader, SectionHeader};

mod breadcrumbs;
pub use breadcrumbs::{Breadcrumbs, Crumb};

mod page_meta;
pub use page_meta::PageMeta;

mod json_ld;
pub use json_ld::JsonLd;

mod seo_head;
pub use seo_head::SeoHead;

mod navbar;
pub use navbar::Navbar;

mod lang_switch;
pub use lang_switch::LanguageLink;

mod hero;
pub use hero::Hero;

mod devwp;
pub use devwp::DevWpCaseStudy;

mod elezta_architecture;
pub use elezta_architecture::EleztaArchitecture;

mod sketch_mcp;
pub use sketch_mcp::SketchMcpCaseStudy;

mod groups;
pub use groups::GroupsList;

mod technologies;
pub use technologies::TechnologyCards;

mod languages;
pub use languages::LanguageCoverage;

mod projects;
pub use projects::ProjectList;

mod template;
pub use template::TemplateSection;

mod gallery;
pub use gallery::DeviceGallery;

mod notes;
pub use notes::NotesList;

mod related_notes;
pub use related_notes::RelatedNotes;

mod stack;
pub use stack::StackSection;

mod experience;
pub use experience::ExperienceSection;

mod footer;
pub use footer::Footer;

mod matrix;
pub use matrix::MatrixEasterEgg;
