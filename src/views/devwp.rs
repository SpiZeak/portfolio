//! DevWP work item page.

use dioxus::prelude::*;

use crate::components::{Crumb, DevWpCaseStudy, LanguageCoverage, PageHeader, PageMeta};
use crate::data::Locale;
use crate::{logos, screenshots, seo, site_urls};

#[component]
pub fn DevWpPage() -> Element {
    let locale = use_context::<Locale>();
    let site = locale.site;
    let ui = locale.ui;
    let shot = screenshots::for_slug("devwp").first();
    let origin = site_urls::resolve_for_lang("/work/devwp", locale.lang).origin;
    let json_ld = seo::creative_work_json(&locale, locale.devwp_project, &origin);
    let image_alt =
        shot.map(|_| format!("{}: {}", ui.screenshot_label, locale.devwp_section.title));
    let image_width = shot.map(|shot| shot.width);
    let image_height = shot.map(|shot| shot.height);
    let image = shot.map(|shot| shot.src.to_string());

    rsx! {
        PageMeta {
            title: format!(
                "{} | Rust & Dioxus WordPress manager | {}",
                locale.devwp_section.title, site.name
            ),
            description: locale.devwp_section.intro.to_string(),
            path: "/work/devwp".to_string(),
            image,
            image_alt,
            image_width,
            image_height,
            extra_json_ld: Some(json_ld),
        }
        section {
            class: "page-in pb-20 pt-28 sm:pb-28 sm:pt-36",
            "aria-labelledby": "devwp-title",
            div { class: "mx-auto max-w-[1200px] px-6 sm:px-8 lg:px-12",
                PageHeader {
                    id: Some("devwp-title".to_string()),
                    title: locale.devwp_section.title.to_string(),
                    intro: locale.devwp_section.intro.to_string(),
                    breadcrumbs: vec![
                        Crumb::link(ui.home, "/"),
                        Crumb::link(locale.projects_section.title, "/work"),
                        Crumb::current(locale.devwp_section.title),
                    ],
                    logo: Some(logos::DEVWP),
                }
                LanguageCoverage {
                    slug: "devwp".to_string(),
                    with_label: true,
                }
                DevWpCaseStudy {}
            }
        }
    }
}
