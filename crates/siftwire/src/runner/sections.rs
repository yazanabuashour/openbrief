use crate::domain::SOURCE_KIND_GITHUB_RELEASE;
use crate::storage::RunItemRow;

#[derive(Clone, Copy, Eq, PartialEq)]
pub(super) enum ItemSection {
    Releases,
    Blogs,
    News,
    HealthCommunity,
    Forums,
}

impl ItemSection {
    const ALL: [Self; 5] = [
        Self::Releases,
        Self::Blogs,
        Self::News,
        Self::HealthCommunity,
        Self::Forums,
    ];

    fn of(item: &RunItemRow) -> Self {
        match (item.kind.as_str(), item.section.as_str()) {
            (SOURCE_KIND_GITHUB_RELEASE, _) | (_, "releases") => Self::Releases,
            (_, "blogs") => Self::Blogs,
            (_, "forums") => Self::Forums,
            (_, section) if health_topic(section).is_some() => Self::HealthCommunity,
            _ => Self::News,
        }
    }

    pub(super) const fn heading(self) -> &'static str {
        match self {
            Self::Releases => "Releases",
            Self::Blogs => "Blogs",
            Self::News => "News",
            Self::HealthCommunity => "Health & Community",
            Self::Forums => "Forums",
        }
    }

    pub(super) fn topic(self, item: &RunItemRow) -> Option<&'static str> {
        if self == Self::HealthCommunity {
            health_topic(&item.section)
        } else {
            None
        }
    }

    pub(super) fn count_label(self, count: usize) -> String {
        let (singular, plural) = match self {
            Self::Releases => ("release", "releases"),
            Self::Blogs => ("blog post", "blog posts"),
            Self::News => ("news story", "news stories"),
            Self::HealthCommunity => ("health update", "health updates"),
            Self::Forums => ("forum discussion", "forum discussions"),
        };
        format!("{count} {}", if count == 1 { singular } else { plural })
    }
}

fn health_topic(section: &str) -> Option<&'static str> {
    match section {
        "health_safety" => Some("Safety & enforcement"),
        "health_research" => Some("Research & treatments"),
        "health_community" => Some("Discussion"),
        _ => None,
    }
}

pub(super) fn group_items<'a>(
    selected: &[&'a RunItemRow],
) -> Vec<(ItemSection, Vec<&'a RunItemRow>)> {
    ItemSection::ALL
        .into_iter()
        .filter_map(|section| {
            let items: Vec<_> = selected
                .iter()
                .copied()
                .filter(|item| ItemSection::of(item) == section)
                .collect();
            (!items.is_empty()).then_some((section, items))
        })
        .collect()
}
