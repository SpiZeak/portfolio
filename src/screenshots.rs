//! Device screenshot sets for website projects.
//!
//! Screenshots are language-independent: the same image is used for both the
//! English and Swedish editions. Alt text is generated in the gallery from the
//! project title and the localized device label.

use dioxus::prelude::*;

use crate::data::Lang;

/// Viewport a screenshot was captured at.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Device {
    Desktop,
    Tablet,
    Mobile,
}

impl Device {
    /// Stable fragment used in DOM ids and focus targets.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Desktop => "desktop",
            Self::Tablet => "tablet",
            Self::Mobile => "mobile",
        }
    }

    /// Localized device name.
    pub const fn label(self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                Self::Desktop => "Desktop",
                Self::Tablet => "Tablet",
                Self::Mobile => "Mobile",
            },
            Lang::Sv => match self {
                Self::Desktop => "Dator",
                Self::Tablet => "Surfplatta",
                Self::Mobile => "Mobil",
            },
        }
    }

    /// Capture dimensions shown in the figure caption.
    pub const fn viewport(self) -> &'static str {
        match self {
            Self::Desktop => "1440 × 900",
            Self::Tablet => "834 × 1112",
            Self::Mobile => "390 × 844",
        }
    }
}

/// One screenshot and the viewport it represents.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DeviceShot {
    pub device: Device,
    pub src: Asset,
    pub width: u32,
    pub height: u32,
}

const fn shot(device: Device, src: Asset, width: u32, height: u32) -> DeviceShot {
    DeviceShot {
        device,
        src,
        width,
        height,
    }
}

const ELEZTA: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/elezta/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/elezta/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/elezta/mobile.webp"),
        390,
        844,
    ),
];

const DEVWP: &[DeviceShot] = &[shot(
    Device::Desktop,
    asset!("/assets/images/devwp-sites.webp"),
    1200,
    800,
)];

const SKETCH_MCP_SERVER_COVER: DeviceShot = shot(
    Device::Desktop,
    asset!("/assets/images/work/sketch-mcp-server/cover.webp"),
    1440,
    900,
);

const SPIRA_BOTANIK: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/spira-botanik/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/spira-botanik/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/spira-botanik/mobile.webp"),
        390,
        844,
    ),
];

const VAXTQUIZET: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/vaxtquizet/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/vaxtquizet/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/vaxtquizet/mobile.webp"),
        390,
        844,
    ),
];

const GASJAKTEN: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/gasjakten/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/gasjakten/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/gasjakten/mobile.webp"),
        390,
        844,
    ),
];

const MAXADE_PRINTS: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/maxade-prints/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/maxade-prints/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/maxade-prints/mobile.webp"),
        390,
        844,
    ),
];

const GYLLENE_KOPPEN: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/gyllene-koppen/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/gyllene-koppen/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/gyllene-koppen/mobile.webp"),
        390,
        844,
    ),
];

const FAGELSKYDDSGRUPPEN: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/fagelskyddsgruppen/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/fagelskyddsgruppen/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/fagelskyddsgruppen/mobile.webp"),
        390,
        844,
    ),
];

const SVERIGES_TAMFAGELFORENING: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/sveriges-tamfagelforening/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/sveriges-tamfagelforening/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/sveriges-tamfagelforening/mobile.webp"),
        390,
        844,
    ),
];

const NINJATAY: &[DeviceShot] = &[
    shot(
        Device::Desktop,
        asset!("/assets/images/work/ninjatay/desktop.webp"),
        1440,
        900,
    ),
    shot(
        Device::Tablet,
        asset!("/assets/images/work/ninjatay/tablet.webp"),
        834,
        1112,
    ),
    shot(
        Device::Mobile,
        asset!("/assets/images/work/ninjatay/mobile.webp"),
        390,
        844,
    ),
];

/// Wide cover image for project cards and social metadata. Website projects
/// use their desktop screenshot; projects without a gallery can define a cover
/// without adding it to the device gallery.
pub fn cover(slug: &str) -> Option<&'static DeviceShot> {
    match slug {
        "sketch-mcp-server" => Some(&SKETCH_MCP_SERVER_COVER),
        _ => for_slug(slug).first(),
    }
}

/// Screenshot set for a project slug. Projects without a public website return
/// an empty slice and render without the gallery.
pub fn for_slug(slug: &str) -> &'static [DeviceShot] {
    match slug {
        "devwp" => DEVWP,
        "elezta" => ELEZTA,
        "spira-botanik" => SPIRA_BOTANIK,
        "vaxtquizet" => VAXTQUIZET,
        "gasjakten" => GASJAKTEN,
        "maxade-prints" => MAXADE_PRINTS,
        "gyllene-koppen" => GYLLENE_KOPPEN,
        "fagelskyddsgruppen" => FAGELSKYDDSGRUPPEN,
        "sveriges-tamfagelforening" => SVERIGES_TAMFAGELFORENING,
        "ninjatay" => NINJATAY,
        _ => &[],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WEBSITE_SLUGS: [&str; 9] = [
        "elezta",
        "spira-botanik",
        "vaxtquizet",
        "gasjakten",
        "maxade-prints",
        "gyllene-koppen",
        "fagelskyddsgruppen",
        "sveriges-tamfagelforening",
        "ninjatay",
    ];

    #[test]
    fn every_website_has_desktop_tablet_and_mobile() {
        for slug in WEBSITE_SLUGS {
            let shots = for_slug(slug);
            assert_eq!(shots.len(), 3, "{slug}");
            assert_eq!(shots[0].device, Device::Desktop);
            assert_eq!(shots[1].device, Device::Tablet);
            assert_eq!(shots[2].device, Device::Mobile);
            assert_eq!((shots[0].width, shots[0].height), (1440, 900));
            assert_eq!((shots[1].width, shots[1].height), (834, 1112));
            assert_eq!((shots[2].width, shots[2].height), (390, 844));
        }
    }

    #[test]
    fn projects_without_a_website_have_no_gallery() {
        assert!(for_slug("sketch-mcp-server").is_empty());
        assert!(for_slug("upstream-rust").is_empty());
        assert!(for_slug("embedded-rust").is_empty());
        assert!(for_slug("enterprise-wordpress").is_empty());
        assert!(for_slug("missing").is_empty());
    }

    #[test]
    fn projects_without_a_gallery_still_have_a_cover() {
        let shot = cover("sketch-mcp-server").expect("cover");
        assert_eq!((shot.width, shot.height), (1440, 900));
        assert!(for_slug("sketch-mcp-server").is_empty());
        assert_eq!(cover("devwp").map(|shot| (shot.width, shot.height)), Some((1200, 800)));
        assert!(cover("missing").is_none());
    }

    #[test]
    fn devwp_has_a_product_screenshot() {
        let shots = for_slug("devwp");
        assert_eq!(shots.len(), 1);
        assert_eq!((shots[0].width, shots[0].height), (1200, 800));
    }

    #[test]
    fn device_labels_follow_the_locale() {
        assert_eq!(Device::Desktop.label(Lang::En), "Desktop");
        assert_eq!(Device::Desktop.label(Lang::Sv), "Dator");
        assert_eq!(Device::Tablet.label(Lang::Sv), "Surfplatta");
        assert_eq!(Device::Mobile.label(Lang::Sv), "Mobil");
    }

    #[test]
    fn device_keys_are_stable() {
        assert_eq!(Device::Desktop.key(), "desktop");
        assert_eq!(Device::Tablet.key(), "tablet");
        assert_eq!(Device::Mobile.key(), "mobile");
    }
}
