//! The views module contains the page-level components.

mod home;
pub use home::Home;

mod work;
pub use work::WorkIndex;

mod project;
pub use project::ProjectPage;

mod devwp;
pub use devwp::DevWpPage;

mod ventures;
pub use ventures::VenturesPage;

mod toolbox;
pub use toolbox::ToolboxPage;

mod note;
pub use note::NotePage;

mod technology;
pub use technology::TechnologyPage;

mod about;
pub use about::AboutPage;

mod contact;
pub use contact::ContactPage;

mod not_found;
pub use not_found::NotFound;
