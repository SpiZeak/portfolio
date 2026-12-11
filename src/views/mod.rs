//! The views module contains the page-level components.

mod home;
pub use home::Home;

mod work;
pub use work::WorkIndex;

mod project;
pub use project::ProjectPage;

mod about;
pub use about::AboutPage;

mod not_found;
pub use not_found::NotFound;
